//! Lean resident `srxd` DAP supervisor (`CMD_DAP_START..=CMD_DAP_STOP`, `0x0370..=0x0376`).
//!
//! Pure Rust, zero `srx-debug` dependency (`srxd` is `L0`; `srx-debug` is `L2`).
//! Lazily spawns confined `srx-debug-worker --stdio-ipc` over `WorkerPipe` and
//! validates paths and args before forwarding requests.

use crate::DaemonError;
use serde::Serialize;
use serde::de::DeserializeOwned;
use srx_policy::is_invisible_format;
use srx_proto::rpc_kind::{
    CMD_DAP_EVALUATE, CMD_DAP_SET_BREAKPOINTS, CMD_DAP_STACK_TRACE, CMD_DAP_START, CMD_DAP_STEP,
    CMD_DAP_STOP, CMD_DAP_VARIABLES, CMD_DAP_WORKER_ERROR,
};
use srx_proto::{
    DapEvaluateReq, DapEvaluateResp, DapSetBreakpointsReq, DapSetBreakpointsResp, DapStackTraceReq,
    DapStackTraceResp, DapStartReq, DapStartResp, DapStepReq, DapStepResp, DapStopReq, DapStopResp,
    DapVariablesReq, DapVariablesResp, DapWorkerError, FRAME_HEADER_LEN, FrameFlags, ProtoVersion,
    RpcEnvelope, StreamSeqTracker, decode_worker_frame, decode_worker_frame_header,
    encode_worker_frame,
};
use srx_sandbox_sys::{
    ChildProcessHandle, JailPlan, spawn_confined_process, terminate_process_group,
};
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{ChildStdin, ChildStdout};
use std::time::Duration;

const MAX_DAP_WORKER_FRAME_BYTES: usize = 1_048_576;

fn send_worker_frame<W: Write>(
    writer: &mut W,
    next_tx_seq: &mut u64,
    kind: u16,
    body: Vec<u8>,
) -> Result<(), String> {
    let seq = *next_tx_seq;
    *next_tx_seq = next_tx_seq.saturating_add(1);
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind,
        ext_bytes: Vec::new(),
        body_bytes: body,
    };
    let wire = encode_worker_frame(FrameFlags::empty(), seq, &env)
        .map_err(|e| format!("encode_worker_frame: {e}"))?;
    writer
        .write_all(&wire)
        .and_then(|()| writer.flush())
        .map_err(|e| format!("write WorkerPipe frame: {e}"))
}

fn recv_worker_frame<R: Read>(
    reader: &mut R,
    tracker: &mut StreamSeqTracker,
) -> Result<Option<RpcEnvelope>, String> {
    let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
    let mut filled = 0usize;
    while filled < FRAME_HEADER_LEN {
        match reader.read(&mut hdr_buf[filled..]) {
            Ok(0) if filled == 0 => return Ok(None),
            Ok(0) => return Err("truncated WorkerPipe frame header".to_owned()),
            Ok(n) => filled += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("read WorkerPipe frame header: {e}")),
        }
    }
    let hdr = decode_worker_frame_header(&hdr_buf)
        .map_err(|e| format!("decode_worker_frame_header: {e}"))?;
    let total_len = FRAME_HEADER_LEN
        .checked_add(hdr.payload_len as usize)
        .ok_or("WorkerPipe frame length overflow")?;
    if total_len > MAX_DAP_WORKER_FRAME_BYTES {
        return Err(format!(
            "WorkerPipe frame length {total_len} exceeds {MAX_DAP_WORKER_FRAME_BYTES}"
        ));
    }
    let mut frame_buf = vec![0u8; total_len];
    frame_buf[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
    if hdr.payload_len > 0 {
        reader
            .read_exact(&mut frame_buf[FRAME_HEADER_LEN..])
            .map_err(|e| format!("read WorkerPipe frame body: {e}"))?;
    }
    let (_hdr, env) = decode_worker_frame(&frame_buf, tracker)
        .map_err(|e| format!("decode_worker_frame: {e}"))?;
    Ok(Some(env))
}

fn validate_clean_field(name: &str, value: &str) -> Result<(), DaemonError> {
    if value.trim().is_empty()
        || value
            .chars()
            .any(|c| c == '\0' || c.is_control() || is_invisible_format(c))
    {
        return Err(DaemonError::BadRequest(format!(
            "invalid {name} (empty, control, or BiDi characters)"
        )));
    }
    Ok(())
}

fn validate_no_parent_traversal(name: &str, value: &str) -> Result<(), DaemonError> {
    validate_clean_field(name, value)?;
    if Path::new(value)
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(DaemonError::BadRequest(format!(
            "invalid {name} (parent traversal rejected)"
        )));
    }
    Ok(())
}

/// Resolves `srx-debug-worker` from validated `SRX_DEBUG_WORKER_BIN` override or `srx_sys::resolve_helper_bin`.
pub fn resolve_debug_worker_bin() -> Result<PathBuf, String> {
    if let Some(raw) = std::env::var_os("SRX_DEBUG_WORKER_BIN").filter(|v| !v.is_empty()) {
        let candidate = PathBuf::from(raw);
        if srx_sys::is_safe_helper_file(&candidate) {
            return Ok(candidate);
        }
        return Err(format!(
            "SRX_DEBUG_WORKER_BIN '{}' is missing, a symlink, or not a safe executable",
            candidate.display()
        ));
    }
    srx_sys::resolve_helper_bin("srx-debug-worker").ok_or_else(|| {
        "srx-debug-worker binary not found; build with `cargo build -p srx-debug --bin srx-debug-worker`"
            .to_owned()
    })
}

fn build_debug_worker_jail_plan(bin_path: &Path, workspace_dir: &Path) -> JailPlan {
    let mut read_only_mounts = Vec::new();
    if let Some(parent) = bin_path.parent()
        && !parent.as_os_str().is_empty()
    {
        read_only_mounts.push(parent.to_string_lossy().into_owned());
    }
    let ws_str = workspace_dir.to_string_lossy().into_owned();
    let mut clean_env = BTreeMap::new();
    for (k, v) in std::env::vars() {
        if matches!(k.as_str(), "PATH" | "LANG" | "LC_ALL" | "TMPDIR" | "TERM") {
            clean_env.insert(k, v);
        }
    }
    JailPlan {
        worktree_root: ws_str.clone(),
        read_only_mounts,
        writable_dirs: Vec::new(),
        command: vec![
            bin_path.to_string_lossy().into_owned(),
            "--stdio-ipc".to_owned(),
            "--workspace".to_owned(),
            ws_str,
        ],
        clean_env,
        deny_network: true,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: true,
        stdio_piped: true,
        // `srx-debug-worker` spawns its own Seatbelt-confined DAP adapter inside `srx-sandbox`;
        // nested Seatbelt sandboxes are rejected by macOS `sandbox_init`.
        use_seatbelt_if_available: false,
        inherit_handles: Vec::new(),
        allow_debugger: false,
    }
}

#[derive(Debug)]
struct ActiveDapWorker {
    handle: ChildProcessHandle,
    stdin: ChildStdin,
    stdout: ChildStdout,
    next_tx_seq: u64,
    rx_tracker: StreamSeqTracker,
}

/// Resident DAP worker supervisor owned by `DaemonRuntime`.
#[derive(Debug, Default)]
pub struct DapDaemonState {
    worker: Option<ActiveDapWorker>,
    active_session_id: Option<String>,
}

impl Drop for DapDaemonState {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

impl DapDaemonState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active_session_id(&self) -> Option<&str> {
        self.active_session_id.as_deref()
    }

    pub fn stop_worker(&mut self) {
        if let Some(mut w) = self.worker.take() {
            drop(w.stdin);
            drop(w.stdout);
            let _ = terminate_process_group(&mut w.handle, Duration::from_millis(250));
        }
        self.active_session_id = None;
    }

    fn ensure_spawned(&mut self, bin_path: &Path, workspace_dir: &Path) -> Result<(), DaemonError> {
        if let Some(ref mut existing) = self.worker {
            if matches!(existing.handle.try_wait(), Ok(None)) {
                return Ok(());
            }
            self.worker = None;
            self.active_session_id = None;
        }
        let plan = build_debug_worker_jail_plan(bin_path, workspace_dir);
        let mut handle =
            spawn_confined_process(&plan).map_err(|e| DaemonError::Io(e.to_string()))?;
        let (Some(stdin), Some(stdout)) = (handle.take_stdin(), handle.take_stdout()) else {
            let _ = terminate_process_group(&mut handle, Duration::from_millis(250));
            return Err(DaemonError::Io(
                "srx-debug-worker stdio pipe missing".to_owned(),
            ));
        };
        self.worker = Some(ActiveDapWorker {
            handle,
            stdin,
            stdout,
            next_tx_seq: 0,
            rx_tracker: StreamSeqTracker::new(),
        });
        Ok(())
    }

    fn call_worker<Req: Serialize, Resp: DeserializeOwned>(
        &mut self,
        kind: u16,
        req: &Req,
    ) -> Result<Resp, DaemonError> {
        let Some(ref mut w) = self.worker else {
            return Err(DaemonError::BadRequest("no active DAP worker".to_owned()));
        };
        let body = serde_json::to_vec(req)
            .map_err(|e| DaemonError::BadRequest(format!("encode dap worker req: {e}")))?;
        if let Err(err) = send_worker_frame(&mut w.stdin, &mut w.next_tx_seq, kind, body) {
            self.stop_worker();
            return Err(DaemonError::Io(err));
        }
        let env = match recv_worker_frame(&mut w.stdout, &mut w.rx_tracker) {
            Ok(Some(e)) => e,
            Ok(None) => {
                self.stop_worker();
                return Err(DaemonError::Io(
                    "srx-debug-worker closed WorkerPipe unexpectedly".to_owned(),
                ));
            }
            Err(err) => {
                self.stop_worker();
                return Err(DaemonError::Io(err));
            }
        };
        if env.kind == CMD_DAP_WORKER_ERROR {
            let msg = serde_json::from_slice::<DapWorkerError>(&env.body_bytes)
                .map(|e| format!("{}: {}", e.code, e.message))
                .unwrap_or_else(|_| "dap worker rejected request".to_owned());
            return Err(DaemonError::BadRequest(msg));
        }
        if env.kind != kind {
            self.stop_worker();
            return Err(DaemonError::Io(format!(
                "srx-debug-worker opcode mismatch: expected {kind:#x}, got {:#x}",
                env.kind
            )));
        }
        serde_json::from_slice::<Resp>(&env.body_bytes)
            .map_err(|e| DaemonError::Io(format!("decode dap worker resp: {e}")))
    }

    pub fn start(
        &mut self,
        state_dir: &Path,
        req: &DapStartReq,
    ) -> Result<DapStartResp, DaemonError> {
        let bin_path = resolve_debug_worker_bin().map_err(DaemonError::BadRequest)?;
        self.start_with_bin(&bin_path, state_dir, req)
    }

    /// Starts a live DAP session using an explicit validated `srx-debug-worker` binary.
    pub fn start_with_bin(
        &mut self,
        bin_path: &Path,
        state_dir: &Path,
        req: &DapStartReq,
    ) -> Result<DapStartResp, DaemonError> {
        if !srx_sys::is_safe_helper_file(bin_path) {
            return Err(DaemonError::BadRequest(format!(
                "debug worker binary '{}' is missing, a symlink, or not a safe executable",
                bin_path.display()
            )));
        }
        validate_no_parent_traversal("adapter", &req.adapter)?;
        if let Some(ref p) = req.program {
            validate_no_parent_traversal("program", p)?;
        }
        for arg in &req.adapter_args {
            validate_clean_field("adapter_arg", arg)?;
        }
        for arg in &req.program_args {
            validate_clean_field("program_arg", arg)?;
        }
        let workspace_dir = match req.cwd.as_deref() {
            Some(cwd) if !cwd.trim().is_empty() => {
                validate_no_parent_traversal("cwd", cwd)?;
                PathBuf::from(cwd)
            }
            _ => state_dir.to_path_buf(),
        };
        self.stop_worker();
        self.ensure_spawned(bin_path, &workspace_dir)?;
        let resp: DapStartResp = self.call_worker(CMD_DAP_START, req)?;
        self.active_session_id = Some(resp.session_id.clone());
        Ok(resp)
    }

    pub fn set_breakpoints(
        &mut self,
        req: &DapSetBreakpointsReq,
    ) -> Result<DapSetBreakpointsResp, DaemonError> {
        validate_no_parent_traversal("file_path", &req.file_path)?;
        self.call_worker(CMD_DAP_SET_BREAKPOINTS, req)
    }

    pub fn step(&mut self, req: &DapStepReq) -> Result<DapStepResp, DaemonError> {
        let resp: DapStepResp = self.call_worker(CMD_DAP_STEP, req)?;
        if resp.terminated {
            self.stop_worker();
        }
        Ok(resp)
    }

    pub fn stack_trace(
        &mut self,
        req: &DapStackTraceReq,
    ) -> Result<DapStackTraceResp, DaemonError> {
        self.call_worker(CMD_DAP_STACK_TRACE, req)
    }

    pub fn variables(&mut self, req: &DapVariablesReq) -> Result<DapVariablesResp, DaemonError> {
        self.call_worker(CMD_DAP_VARIABLES, req)
    }

    pub fn evaluate(&mut self, req: &DapEvaluateReq) -> Result<DapEvaluateResp, DaemonError> {
        validate_clean_field("expression", &req.expression)?;
        self.call_worker(CMD_DAP_EVALUATE, req)
    }

    pub fn stop(&mut self, req: &DapStopReq) -> Result<DapStopResp, DaemonError> {
        let res = if self.worker.is_some() {
            self.call_worker::<_, DapStopResp>(CMD_DAP_STOP, req)
                .unwrap_or(DapStopResp {
                    session_id: req.session_id.clone(),
                    stopped: true,
                })
        } else {
            DapStopResp {
                session_id: req.session_id.clone(),
                stopped: true,
            }
        };
        self.stop_worker();
        Ok(res)
    }
}
