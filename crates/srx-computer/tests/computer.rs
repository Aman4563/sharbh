//! Integration tests for `srx-computer` (`FF-108`, `FF-109`, `INV-GUI-10`, `VER-SURF-54`).

use ed25519_dalek::SigningKey;
use sha2::{Digest, Sha256};
use srx_computer::{
    AccessibilityBackend, ChordGuard, ComputerControl, ComputerError, ComputerSessionGate,
    DEFAULT_ALLOWLISTED_ORIGINS, DryRunAccessibilityBackend, DryRunEmulatorRunner, EmulatorKind,
    GuardedComputerController, InputEvent, KEY_A, KEY_DELETE, KEY_ESC, KEY_F4, KEY_L, KEY_Q, KEY_R,
    KEY_SPACE, KEY_TAB, MAX_CAPTURE_FRAME_BYTES, MAX_POINTER_COORD, MOD_ALT, MOD_CTRL, MOD_META,
    MOD_SHIFT, NativeBridgeCommand, NativeBridgeExecutor, NativeBridgeOutput,
    NativeOsAccessibilityBackend, OsPlatform, WindowInfo, sign_helper_manifest,
    verify_helper_binary_under, verify_helper_manifest,
};
use srx_policy::{CedarPolicyEngine, PolicyContext};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SessionId, Sha256Digest,
    SurfaceKind, TrustRank,
};
use srx_sys::ConfinedDir;
use std::future::Future;
use std::pin::pin;
use std::process::Command;
use std::task::{Context, Poll, Waker};
use std::time::{SystemTime, UNIX_EPOCH};

fn poll_ready<F: Future>(fut: F) -> F::Output {
    let mut cx = Context::from_waker(Waker::noop());
    match pin!(fut).poll(&mut cx) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("expected synchronous completion"),
    }
}

fn policy_ctx(tainted: bool, human_approved: bool) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([7u8; 16]),
        autonomy_mode: AutonomyMode::SupervisedWave,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: tainted,
        action_consumes_tainted_input: tainted,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::VerifiedArtifact,
        action_risk: ActionRisk::LocalReversible,
        human_approved,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::DesktopGui,
        peer_role: "Operator".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn window(id: u64, owner: &str, bundle: &str, title: &str) -> WindowInfo {
    WindowInfo {
        window_id: id,
        owner_app: owner.to_owned(),
        bundle_or_class_id: bundle.to_owned(),
        title: title.to_owned(),
        is_sharbh_window: false,
        is_os_security_or_tcc_dialog: false,
        is_cedar_approval_modal: false,
    }
}

#[test]
fn default_off_allowlist_sharbh_tcc_and_modal_pause() {
    let mut gate = ComputerSessionGate::new();
    let app = window(1, "Notes", "com.apple.Notes", "Todo");
    let sharbh_by_name = window(2, "srx-ui", "dev.example.workbench", "Main");
    let tcc_macos = window(
        3,
        "UserNotificationCenter",
        "com.apple.UserNotificationCenter",
        "Prompt",
    );
    let tcc_windows = window(4, "Consent.exe", "windows.uac", "Allow app?");
    let tcc_linux = window(5, "polkit-gnome", "org.freedesktop.PolicyKit", "Auth");
    let mut modal = window(6, "Dialog", "com.example.modal", "Confirm");
    modal.is_cedar_approval_modal = true;

    assert_eq!(
        gate.check_active_and_window(&app),
        Err(ComputerError::DisabledByDefault)
    );
    gate.enable_with_operator_opt_in("grant-1".to_owned())
        .unwrap_or_else(|e| panic!("enable: {e}"));
    assert_eq!(
        gate.check_active_and_window(&app),
        Err(ComputerError::WindowNotAllowlisted(1))
    );
    assert!(matches!(
        gate.allow_window(&sharbh_by_name),
        Err(ComputerError::SharbhWindowBlocked(2))
    ));
    assert!(matches!(
        gate.allow_window(&tcc_macos),
        Err(ComputerError::OsSecurityDialogBlocked(3))
    ));
    assert!(matches!(
        gate.allow_window(&tcc_windows),
        Err(ComputerError::OsSecurityDialogBlocked(4))
    ));
    assert!(matches!(
        gate.allow_window(&tcc_linux),
        Err(ComputerError::OsSecurityDialogBlocked(5))
    ));
    assert_eq!(
        gate.allow_window(&modal),
        Err(ComputerError::CedarModalPaused)
    );

    gate.allow_window(&app)
        .unwrap_or_else(|e| panic!("allow app: {e}"));
    assert_eq!(gate.check_active_and_window(&app), Ok(()));
    gate.notify_cedar_modal_open();
    assert_eq!(
        gate.check_active_and_window(&app),
        Err(ComputerError::CedarModalPaused)
    );
    gate.notify_cedar_modal_closed();
    assert_eq!(gate.check_active_and_window(&app), Ok(()));

    gate.trigger_emergency_stop();
    assert_eq!(
        gate.check_active_and_window(&app),
        Err(ComputerError::EmergencyStopped)
    );
    gate.reset_emergency_stop_by_human();
    assert_eq!(
        gate.check_active_and_window(&app),
        Err(ComputerError::DisabledByDefault)
    );
}

#[test]
fn stateful_chord_guard_blocks_all_destructive_os_chords_and_estop() {
    let mut guard = ChordGuard::new();
    let cases = [
        (KEY_Q, MOD_META, "Cmd+Q"),
        (KEY_F4, MOD_ALT, "Alt+F4"),
        (KEY_L, MOD_META, "Win+L"),
        (KEY_SPACE, MOD_META, "Cmd+Space"),
        (KEY_R, MOD_META, "Win+R"),
        (KEY_TAB, MOD_ALT, "Alt+Tab"),
        (KEY_ESC, MOD_META | MOD_ALT, "Cmd+Option+Esc"),
        (KEY_DELETE, MOD_CTRL | MOD_ALT, "Ctrl+Alt+Delete"),
    ];
    for (key_code, mods, label) in cases {
        assert_eq!(
            guard.check_event(&InputEvent::KeyPress { key_code, mods }),
            Err(ComputerError::DestructiveChordBlocked(label))
        );
    }

    // Stateful held modifier catches split presses.
    guard.set_held_mods(MOD_META);
    assert_eq!(
        guard.check_event(&InputEvent::KeyPress {
            key_code: KEY_Q,
            mods: 0
        }),
        Err(ComputerError::DestructiveChordBlocked("Cmd+Q"))
    );
    guard.release_all_mods();
    assert_eq!(
        guard.check_event(&InputEvent::KeyPress {
            key_code: KEY_Q,
            mods: 0
        }),
        Ok(())
    );
    assert_eq!(
        guard.check_event(&InputEvent::KeyPress {
            key_code: KEY_ESC,
            mods: MOD_CTRL | MOD_ALT | MOD_SHIFT
        }),
        Err(ComputerError::EmergencyStopped)
    );
}

#[test]
fn cedar_policy_gating_and_native_backend_fail_closed() {
    let key = SigningKey::from_bytes(&[0x11u8; 32])
        .verifying_key()
        .to_bytes();
    let backend = DryRunAccessibilityBackend::new(OsPlatform::LinuxAtSpi);
    let app = window(42, "Editor", "org.example.Editor", "Draft");
    backend
        .register_window(app.clone())
        .unwrap_or_else(|e| panic!("register: {e}"));
    let engine = CedarPolicyEngine::new(key).unwrap_or_else(|e| panic!("cedar: {e}"));
    let ctrl = GuardedComputerController::new(
        backend,
        DryRunEmulatorRunner::new(),
        engine,
        policy_ctx(true, false),
        100,
        key,
    );
    ctrl.enable_with_operator_opt_in("grant-cedar".to_owned())
        .unwrap_or_else(|e| panic!("enable: {e}"));
    ctrl.allow_window(&app)
        .unwrap_or_else(|e| panic!("allow: {e}"));

    // Tainted action without human approval must be denied by Cedar.
    assert!(matches!(
        ctrl.send_input_sync(
            42,
            InputEvent::KeyPress {
                key_code: KEY_A,
                mods: 0
            }
        ),
        Err(ComputerError::PolicyDenied(_))
    ));
    assert!(matches!(
        ctrl.capture_frame_sync(128),
        Err(ComputerError::PolicyDenied(_))
    ));

    // Clean context permits safe input and bounded frame capture.
    ctrl.update_policy_context(policy_ctx(false, false), 101)
        .unwrap_or_else(|e| panic!("update ctx: {e}"));
    assert!(
        ctrl.send_input_sync(
            42,
            InputEvent::KeyPress {
                key_code: KEY_A,
                mods: 0
            }
        )
        .is_ok()
    );
    assert!(matches!(
        ctrl.capture_frame_sync(MAX_CAPTURE_FRAME_BYTES + 1),
        Err(ComputerError::CaptureBudgetExceeded { .. })
    ));
    let png = ctrl
        .capture_frame_sync(32)
        .unwrap_or_else(|e| panic!("capture: {e}"));
    assert!(png.starts_with(b"\x89PNG"));

    let native = NativeOsAccessibilityBackend::new(false);
    assert!(matches!(
        native.lookup_window(1),
        Err(ComputerError::PlatformUnavailable(_))
    ));
}

#[test]
fn emulator_manifest_signature_origin_and_confined_binary_digest() {
    let signing_key = SigningKey::from_bytes(&[0x77u8; 32]);
    let verifying_key = signing_key.verifying_key().to_bytes();

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("srx-computer-test-{nanos}"));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let binary_path = dir.join("scrcpy");
    let binary_bytes = b"verified-scrcpy-stub-binary-v3";
    std::fs::write(&binary_path, binary_bytes).unwrap_or_else(|e| panic!("write bin: {e}"));
    let mut hasher = Sha256::new();
    hasher.update(binary_bytes);
    let mut digest = [0u8; 32];
    digest.copy_from_slice(&hasher.finalize());

    let manifest = sign_helper_manifest(
        &signing_key,
        "scrcpy".to_owned(),
        "3.1.0".to_owned(),
        Sha256Digest(digest),
        "https://github.com/Genymobile/scrcpy/releases/tag/v3.1.0".to_owned(),
    );
    assert_eq!(
        verify_helper_manifest(
            EmulatorKind::AndroidScrcpy,
            &manifest,
            &verifying_key,
            DEFAULT_ALLOWLISTED_ORIGINS
        ),
        Ok(())
    );
    assert!(matches!(
        verify_helper_manifest(
            EmulatorKind::IosSimulator,
            &manifest,
            &verifying_key,
            DEFAULT_ALLOWLISTED_ORIGINS
        ),
        Err(ComputerError::InvalidHelperManifest(_))
    ));
    let mut bad_origin = manifest.clone();
    bad_origin.allowlisted_origin = "https://evil.example/scrcpy".to_owned();
    assert!(matches!(
        verify_helper_manifest(
            EmulatorKind::AndroidScrcpy,
            &bad_origin,
            &verifying_key,
            DEFAULT_ALLOWLISTED_ORIGINS
        ),
        Err(ComputerError::UntrustedHelperOrigin(_))
    ));
    let mut bad_sig = manifest.clone();
    bad_sig.ed25519_sig[3] ^= 0x55;
    assert_eq!(
        verify_helper_manifest(
            EmulatorKind::AndroidScrcpy,
            &bad_sig,
            &verifying_key,
            DEFAULT_ALLOWLISTED_ORIGINS
        ),
        Err(ComputerError::HelperSignatureInvalid)
    );

    let root = ConfinedDir::open(&dir).unwrap_or_else(|e| panic!("open confined dir: {e}"));
    assert_eq!(
        verify_helper_binary_under(&root, "scrcpy", &manifest.sha256, 1024),
        Ok(binary_bytes.len())
    );
    assert!(matches!(
        verify_helper_binary_under(&root, "../scrcpy", &manifest.sha256, 1024),
        Err(ComputerError::HelperBinaryTampered(_))
    ));

    // Tamper the binary and confirm GuardedComputerController rejects launch.
    std::fs::write(&binary_path, b"tampered-scrcpy-bytes")
        .unwrap_or_else(|e| panic!("tamper: {e}"));
    let backend = DryRunAccessibilityBackend::new(OsPlatform::MacOsAx);
    let engine = CedarPolicyEngine::new(verifying_key).unwrap_or_else(|e| panic!("cedar: {e}"));
    let ctrl = GuardedComputerController::new(
        backend,
        DryRunEmulatorRunner::new(),
        engine,
        policy_ctx(false, false),
        200,
        verifying_key,
    )
    .with_helper_binary(root, "scrcpy".to_owned());
    ctrl.enable_with_operator_opt_in("grant-emu".to_owned())
        .unwrap_or_else(|e| panic!("enable: {e}"));
    assert!(poll_ready(ctrl.launch_emulator(EmulatorKind::AndroidScrcpy, &manifest)).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn srx_computer_cli_self_test_passes() {
    let out = Command::new(env!("CARGO_BIN_EXE_srx-computer"))
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-computer: {e}"));
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("srx-computer self-test OK"),
        "stdout: {stdout}"
    );
}

#[test]
fn computer_hardening_blocks_prefixed_srx_bidi_caps_bad_mods_and_origins() {
    let mut gate = ComputerSessionGate::new();
    gate.enable_with_operator_opt_in("grant-harden".to_owned())
        .unwrap_or_else(|e| panic!("enable: {e}"));

    let unix_srx = window(10, "/usr/local/bin/srx", "com.example.shell", "Main");
    let win_srx = window(11, r"C:\bin\srx.exe", "com.example.shell", "Main");
    let bidi_title = window(12, "Notes", "com.apple.Notes", "ok\u{202e}evil");
    let ctrl_bundle = window(13, "Notes", "com.apple\x07Notes", "Todo");

    assert_eq!(
        gate.allow_window(&unix_srx),
        Err(ComputerError::SharbhWindowBlocked(10))
    );
    assert_eq!(
        gate.allow_window(&win_srx),
        Err(ComputerError::SharbhWindowBlocked(11))
    );
    assert_eq!(
        gate.allow_window(&bidi_title),
        Err(ComputerError::OsSecurityDialogBlocked(12))
    );
    assert_eq!(
        gate.allow_window(&ctrl_bundle),
        Err(ComputerError::OsSecurityDialogBlocked(13))
    );

    // Display and VM allowlists enforce MAX_ALLOWLIST_ENTRIES and reject control chars.
    for id in 0..300u32 {
        gate.allow_display(id);
    }
    assert!(gate.is_display_allowed(0));
    assert!(!gate.is_display_allowed(299));

    gate.allow_vm("bad\x07vm".to_owned());
    assert!(!gate.is_vm_allowed("bad\x07vm"));
    gate.allow_vm("x".repeat(200));
    assert!(!gate.is_vm_allowed(&"x".repeat(200)));
    for id in 0..300u32 {
        gate.allow_vm(format!("vm-{id}"));
    }
    assert!(gate.is_vm_allowed("vm-0"));
    assert!(!gate.is_vm_allowed("vm-299"));

    // Invalid modifier mask and Cmd+Delete fail closed.
    let mut chord = ChordGuard::new();
    assert_eq!(
        chord.check_event(&InputEvent::KeyPress {
            key_code: KEY_A,
            mods: 0x80
        }),
        Err(ComputerError::DestructiveChordBlocked(
            "InvalidModifierMask"
        ))
    );
    assert_eq!(
        chord.check_event(&InputEvent::KeyPress {
            key_code: KEY_DELETE,
            mods: MOD_META
        }),
        Err(ComputerError::DestructiveChordBlocked("Cmd+Delete"))
    );

    // Non-ASCII, double-slash, %20 origins and all-zero Ed25519 signatures fail closed.
    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let vk = sk.verifying_key().to_bytes();
    for bad_url in [
        "https://github.com/Genymobile/scrcpy/releases//tag/v1",
        "https://github.com/Genymobile/scrcpy/releases/tag/v1%20x",
        "https://github.com/Genymobile/scrcpy/releases/tag/v1%0a",
        "https://github.com/Genymobile/scrcpy/releases/tag/v1\u{00e9}",
    ] {
        let m = sign_helper_manifest(
            &sk,
            "scrcpy".to_owned(),
            "3.1.0".to_owned(),
            Sha256Digest([9u8; 32]),
            bad_url.to_owned(),
        );
        assert!(matches!(
            verify_helper_manifest(
                EmulatorKind::AndroidScrcpy,
                &m,
                &vk,
                DEFAULT_ALLOWLISTED_ORIGINS
            ),
            Err(ComputerError::UntrustedHelperOrigin(_))
        ));
    }
    let mut zero_sig = sign_helper_manifest(
        &sk,
        "scrcpy".to_owned(),
        "3.1.0".to_owned(),
        Sha256Digest([9u8; 32]),
        "https://github.com/Genymobile/scrcpy/releases/tag/v3.1.0".to_owned(),
    );
    zero_sig.ed25519_sig = [0u8; 64];
    assert_eq!(
        verify_helper_manifest(
            EmulatorKind::AndroidScrcpy,
            &zero_sig,
            &vk,
            DEFAULT_ALLOWLISTED_ORIGINS
        ),
        Err(ComputerError::HelperSignatureInvalid)
    );
}

#[derive(Default)]
struct ScriptedExecutor {
    calls: std::sync::Mutex<Vec<NativeBridgeCommand>>,
    handler: std::sync::Mutex<Vec<NativeBridgeOutput>>,
    write_png_len: std::sync::Mutex<Option<usize>>,
}

impl ScriptedExecutor {
    fn new(outputs: Vec<NativeBridgeOutput>, write_png_len: Option<usize>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            calls: std::sync::Mutex::new(Vec::new()),
            handler: std::sync::Mutex::new(outputs),
            write_png_len: std::sync::Mutex::new(write_png_len),
        })
    }

    fn calls(&self) -> Vec<NativeBridgeCommand> {
        self.calls.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

impl NativeBridgeExecutor for ScriptedExecutor {
    fn run(
        &self,
        cmd: &NativeBridgeCommand,
        _max_stdout: usize,
        _timeout: std::time::Duration,
    ) -> Result<NativeBridgeOutput, ComputerError> {
        if let Ok(mut c) = self.calls.lock() {
            c.push(cmd.clone());
        }
        if let Some(ref path) = cmd.capture_file
            && let Ok(Some(len)) = self.write_png_len.lock().map(|g| *g)
        {
            let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
            if len > png.len() {
                png.resize(len, 0xAA);
            } else {
                png.truncate(len);
            }
            std::fs::write(path, png).map_err(|e| {
                ComputerError::PlatformUnavailable(format!("mock write capture failed: {e}"))
            })?;
        }
        let next = self
            .handler
            .lock()
            .ok()
            .and_then(|mut q| {
                if q.is_empty() {
                    None
                } else {
                    Some(q.remove(0))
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
fn native_bridge_supports_all_three_os_lookup_classify_dispatch_and_capture() {
    let ok_out = |s: &str| NativeBridgeOutput {
        exit_code: 0,
        stdout: s.as_bytes().to_vec(),
        stderr: Vec::new(),
    };
    let platforms = [
        (
            OsPlatform::MacOsAx,
            "/usr/bin/osascript",
            "/usr/bin/osascript",
            "UserNotificationCenter\tcom.apple.UserNotificationCenter\tAccessibility Permission",
        ),
        (
            OsPlatform::LinuxAtSpi,
            "/usr/bin/xprop",
            "/usr/bin/xdotool",
            "polkit\torg.freedesktop.impl.portal\tAuthentication Required",
        ),
        (
            OsPlatform::WindowsUiAutomation,
            r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
            r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
            "consent.exe\tCredential Dialog\tUser Account Control",
        ),
    ];

    for (plat, expected_lookup, expected_dispatch, tcc_line) in platforms {
        // 1. Safe lookup + full classification matrix.
        let exec = ScriptedExecutor::new(
            vec![
                ok_out("Notes\tcom.example.Notes\tDraft"),
                ok_out("Sharbh\tdev.sharbh.srx-ui\tWorkspace"),
                ok_out(tcc_line),
                ok_out("PolicyUI\tcom.example.Modal\tCedar Approval"),
                // dispatch_input performs lookup before sending move, click, key
                ok_out("Notes\tcom.example.Notes\tDraft"),
                ok_out("ok"),
                ok_out("Notes\tcom.example.Notes\tDraft"),
                ok_out("ok"),
                ok_out("Notes\tcom.example.Notes\tDraft"),
                ok_out("ok"),
                // direct dispatch refusal on Sharbh window
                ok_out("Sharbh\tdev.sharbh.srx-ui\tWorkspace"),
            ],
            None,
        );
        let backend = NativeOsAccessibilityBackend::with_executor(
            plat,
            true,
            std::sync::Arc::clone(&exec) as std::sync::Arc<dyn NativeBridgeExecutor>,
        );
        let safe = backend
            .lookup_window(10)
            .unwrap_or_else(|e| panic!("{plat:?} lookup safe: {e}"));
        assert!(!safe.is_sharbh_window);
        assert!(!safe.is_os_security_or_tcc_dialog);
        assert!(!safe.is_cedar_approval_modal);

        let sharbh = backend
            .lookup_window(11)
            .unwrap_or_else(|e| panic!("{plat:?} lookup sharbh: {e}"));
        assert!(sharbh.is_sharbh_window);

        let tcc = backend
            .lookup_window(12)
            .unwrap_or_else(|e| panic!("{plat:?} lookup tcc: {e}"));
        assert!(tcc.is_os_security_or_tcc_dialog);

        let modal = backend
            .lookup_window(13)
            .unwrap_or_else(|e| panic!("{plat:?} lookup modal: {e}"));
        assert!(modal.is_cedar_approval_modal);

        assert!(
            backend
                .dispatch_input(10, &InputEvent::PointerMove { x: 12, y: 34 })
                .is_ok()
        );
        assert!(
            backend
                .dispatch_input(10, &InputEvent::PointerClick { button: 1 })
                .is_ok()
        );
        assert!(
            backend
                .dispatch_input(
                    10,
                    &InputEvent::KeyPress {
                        key_code: KEY_A,
                        mods: MOD_SHIFT
                    }
                )
                .is_ok()
        );
        assert!(matches!(
            backend.dispatch_input(11, &InputEvent::PointerClick { button: 1 }),
            Err(ComputerError::SharbhWindowBlocked(11))
        ));
        assert!(matches!(
            backend.dispatch_input(
                10,
                &InputEvent::PointerMove {
                    x: MAX_POINTER_COORD + 1,
                    y: 0
                }
            ),
            Err(ComputerError::DestructiveChordBlocked(
                "InvalidPointerCoords"
            ))
        ));
        assert!(matches!(
            backend.dispatch_input(
                10,
                &InputEvent::KeyPress {
                    key_code: KEY_A,
                    mods: 0x10
                }
            ),
            Err(ComputerError::DestructiveChordBlocked(
                "InvalidModifierMask"
            ))
        ));

        let calls = exec.calls();
        assert_eq!(calls[0].program, expected_lookup);
        assert_eq!(calls[5].program, expected_dispatch);
        assert_eq!(calls[7].program, expected_dispatch);
        assert_eq!(calls[9].program, expected_dispatch);
    }

    // 2. Capture budget + temp file cleanup via GuardedComputerController.
    let cap_exec = ScriptedExecutor::new(vec![ok_out("")], Some(32));
    let cap_backend = NativeOsAccessibilityBackend::with_executor(
        OsPlatform::MacOsAx,
        true,
        std::sync::Arc::clone(&cap_exec) as std::sync::Arc<dyn NativeBridgeExecutor>,
    );
    let key = SigningKey::from_bytes(&[0x55u8; 32])
        .verifying_key()
        .to_bytes();
    let engine = CedarPolicyEngine::new(key).unwrap_or_else(|e| panic!("cedar: {e}"));
    let ctrl = GuardedComputerController::new(
        cap_backend,
        DryRunEmulatorRunner::new(),
        engine,
        policy_ctx(false, false),
        200,
        key,
    );
    ctrl.enable_with_operator_opt_in("grant-native".to_owned())
        .unwrap_or_else(|e| panic!("enable: {e}"));
    let png = ctrl
        .capture_frame_sync(64)
        .unwrap_or_else(|e| panic!("capture_frame_sync: {e}"));
    assert_eq!(png.len(), 32);
    assert!(png.starts_with(b"\x89PNG"));
    if let Some(ref p) = cap_exec.calls()[0].capture_file {
        assert!(!p.exists(), "capture temp file leaked");
    }

    let over_exec = ScriptedExecutor::new(vec![ok_out("")], Some(128));
    let over_backend = NativeOsAccessibilityBackend::with_executor(
        OsPlatform::MacOsAx,
        true,
        std::sync::Arc::clone(&over_exec) as std::sync::Arc<dyn NativeBridgeExecutor>,
    );
    assert!(matches!(
        over_backend.capture_png(64),
        Err(ComputerError::CaptureBudgetExceeded {
            requested: 65,
            max: 64
        })
    ));
    if let Some(ref p) = over_exec.calls()[0].capture_file {
        assert!(!p.exists(), "oversized capture temp file leaked");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn native_macos_backend_with_permission_invokes_real_os_executor() {
    let backend = NativeOsAccessibilityBackend::new(true);
    let err = backend.lookup_window(u64::MAX);
    assert!(
        !matches!(
            &err,
            Err(ComputerError::PlatformUnavailable(msg))
                if msg.contains("live OS bridge requires desktop worker session")
        ),
        "expected real OsProcessExecutor invocation, got stub error: {err:?}"
    );
}
