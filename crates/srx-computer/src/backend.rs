//! Three-OS accessibility backend trait, dry-run harness, and fail-closed native adapter.

use crate::guard::{MAX_POINTER_COORD, classify_window_flags, is_blocked_window};
use crate::types::{
    ComputerError, InputEvent, MAX_CAPTURE_FRAME_BYTES, MOD_ALT, MOD_CTRL, MOD_META, MOD_SHIFT,
    OsPlatform, WindowInfo,
};
use std::collections::BTreeMap;
use std::fmt;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Maximum number of distinct windows stored in [`DryRunAccessibilityBackend`].
pub const MAX_DRY_RUN_WINDOWS: usize = 1_024;
/// Maximum number of synthetic events retained in [`DryRunAccessibilityBackend`].
pub const MAX_DRY_RUN_EVENTS: usize = 16_384;
/// Default timeout applied to each native OS bridge subprocess invocation.
pub const DEFAULT_NATIVE_TIMEOUT_MS: u64 = 5_000;

const MAX_LOOKUP_STDOUT_BYTES: usize = 16 * 1024;
const MAX_DISPATCH_STDOUT_BYTES: usize = 4 * 1024;
const MAX_STDERR_BYTES: usize = 8 * 1024;
const MAX_WINDOW_FIELD_BYTES: usize = 1024;
const VALID_MODS_MASK: u8 = MOD_SHIFT | MOD_CTRL | MOD_ALT | MOD_META;
const ALLOWED_ENV_VARS: &[&str] = &[
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "DBUS_SESSION_BUS_ADDRESS",
    "XDG_RUNTIME_DIR",
    "HOME",
    "TMPDIR",
    "SYSTEMROOT",
    "WINDIR",
];

const MACOS_LOOKUP_JXA: &str = r#"ObjC.import('AppKit');
function run(argv) {
  var target = Number(argv[0]);
  var se = Application('System Events');
  var procs = se.applicationProcesses.whose({backgroundOnly: false})();
  var idx = 0;
  for (var i = 0; i < procs.length; i++) {
    var p = procs[i];
    var owner = '';
    var bid = '';
    try { owner = p.name() || ''; } catch (e) {}
    try { bid = p.bundleIdentifier() || ''; } catch (e) {}
    var wins = [];
    try { wins = p.windows(); } catch (e) { continue; }
    for (var j = 0; j < wins.length; j++) {
      idx += 1;
      if (idx === target) {
        var title = '';
        try { title = wins[j].name() || ''; } catch (e) {}
        return owner + '\t' + bid + '\t' + title;
      }
    }
  }
  throw new Error('window not found: ' + target);
}"#;

const MACOS_DISPATCH_JXA: &str = r#"ObjC.import('CoreGraphics');
function run(argv) {
  var kind = argv[0];
  if (kind === 'move') {
    var x = Number(argv[1]);
    var y = Number(argv[2]);
    var ev = $.CGEventCreateMouseEvent(null, $.kCGEventMouseMoved, $.CGPointMake(x, y), $.kCGMouseButtonLeft);
    $.CGEventPost($.kCGHIDEventTap, ev);
    return 'ok';
  }
  if (kind === 'click') {
    var b = Number(argv[1]);
    var btn = (b === 2) ? $.kCGMouseButtonRight : ((b === 3) ? $.kCGMouseButtonCenter : $.kCGMouseButtonLeft);
    var dnType = (b === 2) ? $.kCGEventRightMouseDown : ((b === 3) ? $.kCGEventOtherMouseDown : $.kCGEventLeftMouseDown);
    var upType = (b === 2) ? $.kCGEventRightMouseUp : ((b === 3) ? $.kCGEventOtherMouseUp : $.kCGEventLeftMouseUp);
    var cur = $.CGEventGetLocation($.CGEventCreate(null));
    var dn = $.CGEventCreateMouseEvent(null, dnType, cur, btn);
    var up = $.CGEventCreateMouseEvent(null, upType, cur, btn);
    $.CGEventPost($.kCGHIDEventTap, dn);
    $.CGEventPost($.kCGHIDEventTap, up);
    return 'ok';
  }
  if (kind === 'key') {
    var code = Number(argv[1]);
    var mods = Number(argv[2]);
    var flags = 0;
    if ((mods & 1) !== 0) { flags |= $.kCGEventFlagMaskShift; }
    if ((mods & 2) !== 0) { flags |= $.kCGEventFlagMaskControl; }
    if ((mods & 4) !== 0) { flags |= $.kCGEventFlagMaskAlternate; }
    if ((mods & 8) !== 0) { flags |= $.kCGEventFlagMaskCommand; }
    var kd = $.CGEventCreateKeyboardEvent(null, code, true);
    var ku = $.CGEventCreateKeyboardEvent(null, code, false);
    $.CGEventSetFlags(kd, flags);
    $.CGEventSetFlags(ku, flags);
    $.CGEventPost($.kCGHIDEventTap, kd);
    $.CGEventPost($.kCGHIDEventTap, ku);
    return 'ok';
  }
  throw new Error('unsupported input event kind: ' + kind);
}"#;

const WINDOWS_LOOKUP_PS: &str = r#"$ErrorActionPreference='Stop'; Add-Type -AssemblyName UIAutomationClient; $id=[int64]$args[0]; $cond=New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NativeWindowHandleProperty,[int]$id); $el=[System.Windows.Automation.AutomationElement]::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children,$cond); if($null -eq $el){throw 'window not found'}; $p=Get-Process -Id $el.Current.ProcessId; Write-Output ($p.ProcessName + "`t" + $el.Current.ClassName + "`t" + $el.Current.Name)"#;

const WINDOWS_DISPATCH_PS: &str = r#"$ErrorActionPreference='Stop'; Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class SrxInput { [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y); [DllImport("user32.dll")] public static extern void mouse_event(uint f,uint dx,uint dy,uint d,UIntPtr e); [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte sc,uint f,UIntPtr e); }'; $k=$args[0]; if($k -eq 'move'){[void][SrxInput]::SetCursorPos([int]$args[1],[int]$args[2])} elseif($k -eq 'click'){$b=[int]$args[1]; if($b -eq 2){[SrxInput]::mouse_event(8,0,0,0,[UIntPtr]::Zero);[SrxInput]::mouse_event(16,0,0,0,[UIntPtr]::Zero)} else {[SrxInput]::mouse_event(2,0,0,0,[UIntPtr]::Zero);[SrxInput]::mouse_event(4,0,0,0,[UIntPtr]::Zero)}} elseif($k -eq 'key'){$vk=[byte]$args[1];[SrxInput]::keybd_event($vk,0,0,[UIntPtr]::Zero);[SrxInput]::keybd_event($vk,0,2,[UIntPtr]::Zero)} else {throw 'unsupported event'}"#;

const WINDOWS_CAPTURE_PS: &str = r#"$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $b=[System.Windows.Forms.SystemInformation]::VirtualScreen; $bmp=New-Object System.Drawing.Bitmap $b.Width,$b.Height; $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size); $bmp.Save($args[0],[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()"#;

const WINDOWS_POWERSHELL_PATH: &str = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";

/// Minimal PNG signature header emitted by [`DryRunAccessibilityBackend`].
const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

static CAPTURE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Structured subprocess invocation issued by [`NativeOsAccessibilityBackend`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeBridgeCommand {
    pub program: String,
    pub args: Vec<String>,
    pub capture_file: Option<PathBuf>,
}

/// Bounded output collected from one [`NativeBridgeCommand`] execution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeBridgeOutput {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Injectable executor trait isolating OS subprocess invocation for fail-closed tests.
pub trait NativeBridgeExecutor: Send + Sync {
    fn run(
        &self,
        cmd: &NativeBridgeCommand,
        max_stdout: usize,
        timeout: Duration,
    ) -> Result<NativeBridgeOutput, ComputerError>;
}

/// Default bounded, env-scrubbed OS subprocess executor with zero shell interpolation.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsProcessExecutor;

impl OsProcessExecutor {
    fn validate_program(program: &str) -> Result<(), ComputerError> {
        if program.is_empty()
            || program
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err(ComputerError::PlatformUnavailable(
                "native bridge program path contains invalid characters".to_owned(),
            ));
        }
        let path = Path::new(program);
        if !path.is_absolute() {
            return Err(ComputerError::PlatformUnavailable(format!(
                "native bridge program path must be absolute: {program}"
            )));
        }
        if path.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(ComputerError::PlatformUnavailable(format!(
                "native bridge program path must not contain '..': {program}"
            )));
        }
        if !path.is_file() {
            return Err(ComputerError::PlatformUnavailable(format!(
                "native bridge binary unavailable: {program}"
            )));
        }
        Ok(())
    }
}

fn read_capped<R: Read>(mut reader: R, cap: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = reader.by_ref().take(cap as u64).read_to_end(&mut out);
    // Continue draining to avoid blocking the child on a full pipe.
    let mut sink = [0u8; 1024];
    loop {
        match reader.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
    }
    out
}

impl NativeBridgeExecutor for OsProcessExecutor {
    fn run(
        &self,
        cmd: &NativeBridgeCommand,
        max_stdout: usize,
        timeout: Duration,
    ) -> Result<NativeBridgeOutput, ComputerError> {
        Self::validate_program(&cmd.program)?;
        for arg in &cmd.args {
            if arg.contains('\0') {
                return Err(ComputerError::PlatformUnavailable(
                    "native bridge argument contains NUL byte".to_owned(),
                ));
            }
        }
        let mut command = Command::new(&cmd.program);
        command
            .args(&cmd.args)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for key in ALLOWED_ENV_VARS {
            if let Some(val) = std::env::var_os(key) {
                command.env(key, val);
            }
        }
        let mut child = command.spawn().map_err(|e| {
            ComputerError::PlatformUnavailable(format!(
                "failed to spawn native bridge {}: {e}",
                cmd.program
            ))
        })?;
        let stdout_pipe = child.stdout.take();
        let stderr_pipe = child.stderr.take();
        let out_handle = thread::spawn(move || {
            stdout_pipe
                .map(|r| read_capped(r, max_stdout))
                .unwrap_or_default()
        });
        let err_handle = thread::spawn(move || {
            stderr_pipe
                .map(|r| read_capped(r, MAX_STDERR_BYTES))
                .unwrap_or_default()
        });

        let deadline = Instant::now() + timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(st)) => break Ok(st),
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        break Err(ComputerError::PlatformUnavailable(format!(
                            "native bridge timed out after {} ms: {}",
                            timeout.as_millis(),
                            cmd.program
                        )));
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(ComputerError::PlatformUnavailable(format!(
                        "native bridge wait failed: {e}"
                    )));
                }
            }
        };
        let stdout = out_handle.join().unwrap_or_default();
        let stderr = err_handle.join().unwrap_or_default();
        let status = status?;
        Ok(NativeBridgeOutput {
            exit_code: status.code().unwrap_or(-1),
            stdout,
            stderr,
        })
    }
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = srx_sys::remove_regular_file_nofollow(&self.0, "capture temp file");
    }
}

/// Platform-neutral adapter over macOS AX, Windows UIAutomation, and Linux AT-SPI.
pub trait AccessibilityBackend: Send + Sync {
    fn platform(&self) -> OsPlatform;
    fn lookup_window(&self, window_id: u64) -> Result<WindowInfo, ComputerError>;
    fn dispatch_input(&self, window_id: u64, event: &InputEvent) -> Result<(), ComputerError>;
    fn capture_png(&self, max_bytes: u32) -> Result<Vec<u8>, ComputerError>;
}

/// In-memory dry-run backend used for headless verification and policy testing.
pub struct DryRunAccessibilityBackend {
    platform: OsPlatform,
    windows: Mutex<BTreeMap<u64, WindowInfo>>,
    dispatched: Mutex<Vec<(u64, InputEvent)>>,
}

impl DryRunAccessibilityBackend {
    /// Creates an empty dry-run backend tagged with `platform`.
    pub fn new(platform: OsPlatform) -> Self {
        Self {
            platform,
            windows: Mutex::new(BTreeMap::new()),
            dispatched: Mutex::new(Vec::new()),
        }
    }

    /// Registers one synthetic window descriptor.
    pub fn register_window(&self, info: WindowInfo) -> Result<(), ComputerError> {
        let mut guard = self.windows.lock().map_err(|_| {
            ComputerError::PlatformUnavailable("window map lock poisoned".to_owned())
        })?;
        if !guard.contains_key(&info.window_id) && guard.len() >= MAX_DRY_RUN_WINDOWS {
            return Err(ComputerError::PlatformUnavailable(format!(
                "dry-run window registry full (max {MAX_DRY_RUN_WINDOWS})"
            )));
        }
        guard.insert(info.window_id, info);
        Ok(())
    }

    /// Returns a snapshot of every dispatched `(window_id, InputEvent)` pair.
    pub fn dispatched_events(&self) -> Result<Vec<(u64, InputEvent)>, ComputerError> {
        let guard = self.dispatched.lock().map_err(|_| {
            ComputerError::PlatformUnavailable("event log lock poisoned".to_owned())
        })?;
        Ok(guard.clone())
    }
}

impl AccessibilityBackend for DryRunAccessibilityBackend {
    fn platform(&self) -> OsPlatform {
        self.platform
    }

    fn lookup_window(&self, window_id: u64) -> Result<WindowInfo, ComputerError> {
        let guard = self.windows.lock().map_err(|_| {
            ComputerError::PlatformUnavailable("window map lock poisoned".to_owned())
        })?;
        guard
            .get(&window_id)
            .cloned()
            .ok_or(ComputerError::WindowNotAllowlisted(window_id))
    }

    fn dispatch_input(&self, window_id: u64, event: &InputEvent) -> Result<(), ComputerError> {
        {
            let windows = self.windows.lock().map_err(|_| {
                ComputerError::PlatformUnavailable("window map lock poisoned".to_owned())
            })?;
            if !windows.contains_key(&window_id) {
                return Err(ComputerError::WindowNotAllowlisted(window_id));
            }
        }
        let mut guard = self.dispatched.lock().map_err(|_| {
            ComputerError::PlatformUnavailable("event log lock poisoned".to_owned())
        })?;
        if guard.len() >= MAX_DRY_RUN_EVENTS {
            return Err(ComputerError::PlatformUnavailable(format!(
                "dry-run event log full (max {MAX_DRY_RUN_EVENTS})"
            )));
        }
        guard.push((window_id, event.clone()));
        Ok(())
    }

    fn capture_png(&self, max_bytes: u32) -> Result<Vec<u8>, ComputerError> {
        if max_bytes == 0 || max_bytes > MAX_CAPTURE_FRAME_BYTES {
            return Err(ComputerError::CaptureBudgetExceeded {
                requested: max_bytes,
                max: MAX_CAPTURE_FRAME_BYTES,
            });
        }
        let len = (max_bytes as usize).min(PNG_MAGIC.len());
        Ok(PNG_MAGIC[..len].to_vec())
    }
}

/// Fail-closed three-OS native accessibility adapter backed by a bounded subprocess bridge.
#[derive(Clone)]
pub struct NativeOsAccessibilityBackend {
    platform: OsPlatform,
    permission_granted: bool,
    executor: Arc<dyn NativeBridgeExecutor>,
}

impl fmt::Debug for NativeOsAccessibilityBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeOsAccessibilityBackend")
            .field("platform", &self.platform)
            .field("permission_granted", &self.permission_granted)
            .finish_non_exhaustive()
    }
}

impl NativeOsAccessibilityBackend {
    /// Creates a native adapter for the current host OS using [`OsProcessExecutor`].
    pub fn new(permission_granted: bool) -> Self {
        Self {
            platform: OsPlatform::current(),
            permission_granted,
            executor: Arc::new(OsProcessExecutor),
        }
    }

    /// Creates a native adapter targeting `platform` with an injected [`NativeBridgeExecutor`].
    pub fn with_executor(
        platform: OsPlatform,
        permission_granted: bool,
        executor: Arc<dyn NativeBridgeExecutor>,
    ) -> Self {
        Self {
            platform,
            permission_granted,
            executor,
        }
    }

    /// Returns whether OS accessibility permission is currently recorded as granted.
    pub fn permission_granted(&self) -> bool {
        self.permission_granted
    }

    fn platform_name(&self) -> &'static str {
        match self.platform {
            OsPlatform::MacOsAx => "macOS AX",
            OsPlatform::WindowsUiAutomation => "Windows UIAutomation",
            OsPlatform::LinuxAtSpi => "Linux AT-SPI",
        }
    }

    fn require_permission(&self) -> Result<(), ComputerError> {
        if !self.permission_granted {
            return Err(ComputerError::PlatformUnavailable(format!(
                "{} accessibility permission not granted",
                self.platform_name()
            )));
        }
        Ok(())
    }

    fn timeout() -> Duration {
        Duration::from_millis(DEFAULT_NATIVE_TIMEOUT_MS)
    }

    fn build_lookup_command(&self, window_id: u64) -> NativeBridgeCommand {
        let id = window_id.to_string();
        match self.platform {
            OsPlatform::MacOsAx => NativeBridgeCommand {
                program: "/usr/bin/osascript".to_owned(),
                args: vec![
                    "-l".to_owned(),
                    "JavaScript".to_owned(),
                    "-e".to_owned(),
                    MACOS_LOOKUP_JXA.to_owned(),
                    "--".to_owned(),
                    id,
                ],
                capture_file: None,
            },
            OsPlatform::LinuxAtSpi => NativeBridgeCommand {
                program: "/usr/bin/xprop".to_owned(),
                args: vec![
                    "-id".to_owned(),
                    id,
                    "WM_CLASS".to_owned(),
                    "_NET_WM_NAME".to_owned(),
                ],
                capture_file: None,
            },
            OsPlatform::WindowsUiAutomation => NativeBridgeCommand {
                program: WINDOWS_POWERSHELL_PATH.to_owned(),
                args: vec![
                    "-NoProfile".to_owned(),
                    "-NonInteractive".to_owned(),
                    "-Command".to_owned(),
                    WINDOWS_LOOKUP_PS.to_owned(),
                    id,
                ],
                capture_file: None,
            },
        }
    }

    fn build_dispatch_command(
        &self,
        window_id: u64,
        event: &InputEvent,
    ) -> Result<NativeBridgeCommand, ComputerError> {
        let wid = window_id.to_string();
        match self.platform {
            OsPlatform::MacOsAx => {
                let mut args = vec![
                    "-l".to_owned(),
                    "JavaScript".to_owned(),
                    "-e".to_owned(),
                    MACOS_DISPATCH_JXA.to_owned(),
                    "--".to_owned(),
                ];
                match *event {
                    InputEvent::PointerMove { x, y } => {
                        args.push("move".to_owned());
                        args.push(x.to_string());
                        args.push(y.to_string());
                    }
                    InputEvent::PointerClick { button } => {
                        args.push("click".to_owned());
                        args.push(button.to_string());
                    }
                    InputEvent::KeyPress { key_code, mods } => {
                        args.push("key".to_owned());
                        args.push(key_code.to_string());
                        args.push(mods.to_string());
                    }
                }
                Ok(NativeBridgeCommand {
                    program: "/usr/bin/osascript".to_owned(),
                    args,
                    capture_file: None,
                })
            }
            OsPlatform::LinuxAtSpi => {
                let args = match *event {
                    InputEvent::PointerMove { x, y } => vec![
                        "mousemove".to_owned(),
                        "--window".to_owned(),
                        wid,
                        "--".to_owned(),
                        x.to_string(),
                        y.to_string(),
                    ],
                    InputEvent::PointerClick { button } => vec![
                        "click".to_owned(),
                        "--window".to_owned(),
                        wid,
                        button.to_string(),
                    ],
                    InputEvent::KeyPress { key_code, mods } => vec![
                        "key".to_owned(),
                        "--window".to_owned(),
                        wid,
                        format_xdotool_chord(key_code, mods),
                    ],
                };
                Ok(NativeBridgeCommand {
                    program: "/usr/bin/xdotool".to_owned(),
                    args,
                    capture_file: None,
                })
            }
            OsPlatform::WindowsUiAutomation => {
                let mut args = vec![
                    "-NoProfile".to_owned(),
                    "-NonInteractive".to_owned(),
                    "-Command".to_owned(),
                    WINDOWS_DISPATCH_PS.to_owned(),
                ];
                match *event {
                    InputEvent::PointerMove { x, y } => {
                        args.push("move".to_owned());
                        args.push(x.to_string());
                        args.push(y.to_string());
                    }
                    InputEvent::PointerClick { button } => {
                        args.push("click".to_owned());
                        args.push(button.to_string());
                    }
                    InputEvent::KeyPress { key_code, mods } => {
                        args.push("key".to_owned());
                        args.push(key_code.to_string());
                        args.push(mods.to_string());
                    }
                }
                Ok(NativeBridgeCommand {
                    program: WINDOWS_POWERSHELL_PATH.to_owned(),
                    args,
                    capture_file: None,
                })
            }
        }
    }

    fn build_capture_command(&self, path: &Path) -> NativeBridgeCommand {
        let path_str = path.to_string_lossy().into_owned();
        match self.platform {
            OsPlatform::MacOsAx => NativeBridgeCommand {
                program: "/usr/sbin/screencapture".to_owned(),
                args: vec!["-x".to_owned(), "-t".to_owned(), "png".to_owned(), path_str],
                capture_file: Some(path.to_path_buf()),
            },
            OsPlatform::LinuxAtSpi => {
                let has_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
                let has_x11 = std::env::var_os("DISPLAY").is_some();
                if has_x11 && !has_wayland {
                    NativeBridgeCommand {
                        program: "/usr/bin/import".to_owned(),
                        args: vec![
                            "-window".to_owned(),
                            "root".to_owned(),
                            format!("png:{path_str}"),
                        ],
                        capture_file: Some(path.to_path_buf()),
                    }
                } else {
                    NativeBridgeCommand {
                        program: "/usr/bin/grim".to_owned(),
                        args: vec!["-t".to_owned(), "png".to_owned(), path_str],
                        capture_file: Some(path.to_path_buf()),
                    }
                }
            }
            OsPlatform::WindowsUiAutomation => NativeBridgeCommand {
                program: WINDOWS_POWERSHELL_PATH.to_owned(),
                args: vec![
                    "-NoProfile".to_owned(),
                    "-NonInteractive".to_owned(),
                    "-Command".to_owned(),
                    WINDOWS_CAPTURE_PS.to_owned(),
                    path_str,
                ],
                capture_file: Some(path.to_path_buf()),
            },
        }
    }
}

fn validate_event_bounds(event: &InputEvent) -> Result<(), ComputerError> {
    match *event {
        InputEvent::PointerMove { x, y } => {
            if !(-MAX_POINTER_COORD..=MAX_POINTER_COORD).contains(&x)
                || !(-MAX_POINTER_COORD..=MAX_POINTER_COORD).contains(&y)
            {
                return Err(ComputerError::DestructiveChordBlocked(
                    "InvalidPointerCoords",
                ));
            }
        }
        InputEvent::PointerClick { button } => {
            if button == 0 || button > 8 {
                return Err(ComputerError::DestructiveChordBlocked(
                    "InvalidPointerButton",
                ));
            }
        }
        InputEvent::KeyPress { key_code, mods } => {
            if key_code == 0 {
                return Err(ComputerError::DestructiveChordBlocked("InvalidKeyCode"));
            }
            if (mods & !VALID_MODS_MASK) != 0 {
                return Err(ComputerError::DestructiveChordBlocked(
                    "InvalidModifierMask",
                ));
            }
        }
    }
    Ok(())
}

fn format_xdotool_chord(key_code: u16, mods: u8) -> String {
    let mut parts = Vec::with_capacity(5);
    if (mods & MOD_CTRL) != 0 {
        parts.push("ctrl".to_owned());
    }
    if (mods & MOD_ALT) != 0 {
        parts.push("alt".to_owned());
    }
    if (mods & MOD_META) != 0 {
        parts.push("super".to_owned());
    }
    if (mods & MOD_SHIFT) != 0 {
        parts.push("shift".to_owned());
    }
    parts.push(format!("U{key_code:04X}"));
    parts.join("+")
}

fn validate_window_field(raw: &str) -> Result<String, ComputerError> {
    let trimmed = raw.trim();
    if trimmed.len() > MAX_WINDOW_FIELD_BYTES
        || trimmed
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(ComputerError::PlatformUnavailable(
            "native window metadata contains invalid characters".to_owned(),
        ));
    }
    Ok(trimmed.to_owned())
}

fn extract_quoted_fields(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        out.push(after[..end].to_owned());
        rest = &after[end + 1..];
    }
    out
}

fn parse_window_output(window_id: u64, stdout: &[u8]) -> Result<WindowInfo, ComputerError> {
    let text = std::str::from_utf8(stdout).map_err(|_| {
        ComputerError::PlatformUnavailable("native window metadata is not valid UTF-8".to_owned())
    })?;
    let trimmed = text.trim_matches(|c| c == '\r' || c == '\n');
    if trimmed.is_empty() {
        return Err(ComputerError::PlatformUnavailable(
            "native window lookup returned empty output".to_owned(),
        ));
    }

    let (owner_raw, bundle_raw, title_raw) = if let Some((o, rest)) = trimmed.split_once('\t') {
        let (b, t) = rest.split_once('\t').unwrap_or((rest, ""));
        (o.to_owned(), b.to_owned(), t.to_owned())
    } else if trimmed.contains("WM_CLASS") || trimmed.contains("_NET_WM_NAME") {
        let mut owner = String::new();
        let mut bundle = String::new();
        let mut title = String::new();
        for line in trimmed.lines() {
            if let Some((_, rhs)) = line.split_once('=') {
                if line.starts_with("WM_CLASS") {
                    let quoted = extract_quoted_fields(rhs);
                    if let Some(first) = quoted.first() {
                        owner.clone_from(first);
                    }
                    if let Some(second) = quoted.get(1) {
                        bundle.clone_from(second);
                    } else if !owner.is_empty() {
                        bundle.clone_from(&owner);
                    }
                } else if line.starts_with("_NET_WM_NAME") {
                    let quoted = extract_quoted_fields(rhs);
                    if let Some(t) = quoted.first() {
                        title.clone_from(t);
                    }
                }
            }
        }
        (owner, bundle, title)
    } else {
        return Err(ComputerError::PlatformUnavailable(
            "native window lookup returned unrecognized format".to_owned(),
        ));
    };

    let owner_app = validate_window_field(&owner_raw)?;
    let bundle_or_class_id = validate_window_field(&bundle_raw)?;
    let title = validate_window_field(&title_raw)?;
    if owner_app.is_empty() && bundle_or_class_id.is_empty() {
        return Err(ComputerError::PlatformUnavailable(
            "native window lookup returned empty owner metadata".to_owned(),
        ));
    }
    let (is_sharbh_window, is_os_security_or_tcc_dialog, is_cedar_approval_modal) =
        classify_window_flags(&owner_app, &bundle_or_class_id, &title);
    Ok(WindowInfo {
        window_id,
        owner_app,
        bundle_or_class_id,
        title,
        is_sharbh_window,
        is_os_security_or_tcc_dialog,
        is_cedar_approval_modal,
    })
}

fn summarize_stderr(stderr: &[u8]) -> String {
    let raw = String::from_utf8_lossy(stderr);
    let clean: String = raw
        .chars()
        .filter(|c| !c.is_control() && !crate::is_invisible_format(*c))
        .take(240)
        .collect();
    clean.trim().to_owned()
}

impl AccessibilityBackend for NativeOsAccessibilityBackend {
    fn platform(&self) -> OsPlatform {
        self.platform
    }

    fn lookup_window(&self, window_id: u64) -> Result<WindowInfo, ComputerError> {
        self.require_permission()?;
        let cmd = self.build_lookup_command(window_id);
        let output = self
            .executor
            .run(&cmd, MAX_LOOKUP_STDOUT_BYTES, Self::timeout())?;
        if output.exit_code != 0 {
            let detail = summarize_stderr(&output.stderr);
            return Err(ComputerError::PlatformUnavailable(format!(
                "{} window lookup failed (exit {}): {detail}",
                self.platform_name(),
                output.exit_code
            )));
        }
        parse_window_output(window_id, &output.stdout)
    }

    fn dispatch_input(&self, window_id: u64, event: &InputEvent) -> Result<(), ComputerError> {
        self.require_permission()?;
        validate_event_bounds(event)?;
        let info = self.lookup_window(window_id)?;
        if let Some(err) = is_blocked_window(&info) {
            return Err(err);
        }
        let cmd = self.build_dispatch_command(window_id, event)?;
        let output = self
            .executor
            .run(&cmd, MAX_DISPATCH_STDOUT_BYTES, Self::timeout())?;
        if output.exit_code != 0 {
            let detail = summarize_stderr(&output.stderr);
            return Err(ComputerError::PlatformUnavailable(format!(
                "{} input dispatch failed (exit {}): {detail}",
                self.platform_name(),
                output.exit_code
            )));
        }
        Ok(())
    }

    fn capture_png(&self, max_bytes: u32) -> Result<Vec<u8>, ComputerError> {
        if max_bytes == 0 || max_bytes > MAX_CAPTURE_FRAME_BYTES {
            return Err(ComputerError::CaptureBudgetExceeded {
                requested: max_bytes,
                max: MAX_CAPTURE_FRAME_BYTES,
            });
        }
        self.require_permission()?;
        let seq = CAPTURE_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("srx-comp-{}-{seq}.png", std::process::id()));
        let _guard = TempFileGuard(path.clone());
        let cmd = self.build_capture_command(&path);
        let output = self
            .executor
            .run(&cmd, max_bytes as usize + 1, Self::timeout())?;
        if output.exit_code != 0 {
            let detail = summarize_stderr(&output.stderr);
            return Err(ComputerError::PlatformUnavailable(format!(
                "{} frame capture failed (exit {}): {detail}",
                self.platform_name(),
                output.exit_code
            )));
        }
        let bytes = if path.is_file() {
            let file = srx_sys::open_regular_read_nofollow(&path).map_err(|e| {
                ComputerError::PlatformUnavailable(format!("failed to read capture file: {e}"))
            })?;
            let mut buf = Vec::new();
            file.take(max_bytes as u64 + 1)
                .read_to_end(&mut buf)
                .map_err(|e| {
                    ComputerError::PlatformUnavailable(format!("failed to read capture bytes: {e}"))
                })?;
            buf
        } else {
            output.stdout
        };
        if bytes.len() > max_bytes as usize {
            return Err(ComputerError::CaptureBudgetExceeded {
                requested: u32::try_from(bytes.len()).unwrap_or(u32::MAX),
                max: max_bytes,
            });
        }
        if bytes.len() < PNG_MAGIC.len() || bytes[..PNG_MAGIC.len()] != PNG_MAGIC {
            return Err(ComputerError::PlatformUnavailable(format!(
                "{} frame capture did not return valid PNG data",
                self.platform_name()
            )));
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AccessibilityBackend, DryRunAccessibilityBackend, MAX_DRY_RUN_EVENTS, MAX_DRY_RUN_WINDOWS,
        NativeBridgeCommand, NativeBridgeExecutor, NativeBridgeOutput,
        NativeOsAccessibilityBackend, OsProcessExecutor, PNG_MAGIC,
    };
    use crate::types::{ComputerError, InputEvent, OsPlatform, WindowInfo};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    fn make_window(id: u64, title: &str) -> WindowInfo {
        WindowInfo {
            window_id: id,
            owner_app: "App".to_owned(),
            bundle_or_class_id: "com.example.App".to_owned(),
            title: title.to_owned(),
            is_sharbh_window: false,
            is_os_security_or_tcc_dialog: false,
            is_cedar_approval_modal: false,
        }
    }

    #[derive(Default)]
    struct MockExecutor {
        calls: Mutex<Vec<NativeBridgeCommand>>,
        responses: Mutex<Vec<NativeBridgeOutput>>,
    }

    impl MockExecutor {
        fn with_responses(resps: Vec<NativeBridgeOutput>) -> Arc<Self> {
            Arc::new(Self {
                calls: Mutex::new(Vec::new()),
                responses: Mutex::new(resps),
            })
        }

        fn recorded(&self) -> Vec<NativeBridgeCommand> {
            self.calls.lock().map(|g| g.clone()).unwrap_or_default()
        }
    }

    impl NativeBridgeExecutor for MockExecutor {
        fn run(
            &self,
            cmd: &NativeBridgeCommand,
            _max_stdout: usize,
            _timeout: Duration,
        ) -> Result<NativeBridgeOutput, ComputerError> {
            if let Ok(mut g) = self.calls.lock() {
                g.push(cmd.clone());
            }
            let next = self
                .responses
                .lock()
                .ok()
                .and_then(|mut g| {
                    if g.is_empty() {
                        None
                    } else {
                        Some(g.remove(0))
                    }
                })
                .unwrap_or(NativeBridgeOutput {
                    exit_code: 0,
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                });
            Ok(next)
        }
    }

    #[test]
    fn dry_run_backend_requires_registered_window_and_enforces_caps() {
        let backend = DryRunAccessibilityBackend::new(OsPlatform::current());
        let ev = InputEvent::PointerMove { x: 1, y: 2 };
        assert_eq!(
            backend.dispatch_input(999, &ev),
            Err(ComputerError::WindowNotAllowlisted(999))
        );

        for id in 0..(MAX_DRY_RUN_WINDOWS as u64) {
            assert!(backend.register_window(make_window(id, "win")).is_ok());
        }
        // New window past cap fails; updating existing window succeeds.
        assert!(matches!(
            backend.register_window(make_window(MAX_DRY_RUN_WINDOWS as u64, "overflow")),
            Err(ComputerError::PlatformUnavailable(_))
        ));
        assert!(backend.register_window(make_window(0, "updated")).is_ok());
        assert_eq!(
            backend.lookup_window(0).map(|w| w.title),
            Ok("updated".to_owned())
        );

        for _ in 0..MAX_DRY_RUN_EVENTS {
            assert!(backend.dispatch_input(0, &ev).is_ok());
        }
        assert!(matches!(
            backend.dispatch_input(0, &ev),
            Err(ComputerError::PlatformUnavailable(_))
        ));
    }

    #[test]
    fn os_process_executor_rejects_relative_and_traversal_paths() {
        let exec = OsProcessExecutor;
        for bad in ["osascript", "/usr/bin/../bin/osascript", "", "bad\0path"] {
            let cmd = NativeBridgeCommand {
                program: bad.to_owned(),
                args: Vec::new(),
                capture_file: None,
            };
            assert!(
                matches!(
                    exec.run(&cmd, 128, Duration::from_millis(200)),
                    Err(ComputerError::PlatformUnavailable(_))
                ),
                "expected refusal for {bad:?}"
            );
        }
    }

    #[test]
    fn native_backend_without_permission_never_invokes_executor() {
        let exec = MockExecutor::with_responses(Vec::new());
        let backend = NativeOsAccessibilityBackend::with_executor(
            OsPlatform::MacOsAx,
            false,
            Arc::clone(&exec) as Arc<dyn NativeBridgeExecutor>,
        );
        assert!(matches!(
            backend.lookup_window(1),
            Err(ComputerError::PlatformUnavailable(msg)) if msg.contains("not granted")
        ));
        assert!(matches!(
            backend.dispatch_input(1, &InputEvent::PointerMove { x: 1, y: 1 }),
            Err(ComputerError::PlatformUnavailable(msg)) if msg.contains("not granted")
        ));
        assert!(matches!(
            backend.capture_png(64),
            Err(ComputerError::PlatformUnavailable(msg)) if msg.contains("not granted")
        ));
        assert!(exec.recorded().is_empty());
    }

    #[test]
    fn native_backend_parses_linux_xprop_and_enforces_capture_cleanup() {
        let exec = MockExecutor::with_responses(vec![
            NativeBridgeOutput {
                exit_code: 0,
                stdout: b"WM_CLASS(STRING) = \"firefox\", \"Firefox\"\n_NET_WM_NAME(UTF8_STRING) = \"Docs\"\n".to_vec(),
                stderr: Vec::new(),
            },
            NativeBridgeOutput {
                exit_code: 0,
                stdout: PNG_MAGIC.to_vec(),
                stderr: Vec::new(),
            },
            NativeBridgeOutput {
                exit_code: 0,
                stdout: b"not-a-png-payload".to_vec(),
                stderr: Vec::new(),
            },
        ]);
        let backend = NativeOsAccessibilityBackend::with_executor(
            OsPlatform::LinuxAtSpi,
            true,
            Arc::clone(&exec) as Arc<dyn NativeBridgeExecutor>,
        );
        let win = backend
            .lookup_window(42)
            .unwrap_or_else(|e| panic!("lookup: {e}"));
        assert_eq!(win.owner_app, "firefox");
        assert_eq!(win.bundle_or_class_id, "Firefox");
        assert_eq!(win.title, "Docs");
        assert!(!win.is_sharbh_window);

        let png = backend
            .capture_png(64)
            .unwrap_or_else(|e| panic!("capture: {e}"));
        assert_eq!(png, PNG_MAGIC);

        let calls = exec.recorded();
        if let Some(ref path) = calls[1].capture_file {
            assert!(!path.exists(), "temp capture file leaked");
        }
        assert!(matches!(
            backend.capture_png(64),
            Err(ComputerError::PlatformUnavailable(_))
        ));
    }
}
