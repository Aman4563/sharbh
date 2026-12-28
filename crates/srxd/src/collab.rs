//! Lean resident `srxd` live collaboration state (`CMD_COLLAB_*`, `0x00D0..=0x00D4`).
//!
//! Pure Rust, zero `iroh`/`str0m`/`srx-collab` dependencies (`srx-proto` + `srx-policy` only).
//! Enforces `AirgapLocal` fail-closed joins, shared relay-authority/SSRF validation, cycle-free
//! follow tracking, bounded cursor retention, and idle-reap signaling.

use crate::DaemonError;
use serde::Serialize;
use serde::de::DeserializeOwned;
use srx_policy::{is_invisible_format, validate_relay_authority};
use srx_proto::rpc_kind::{
    CMD_COLLAB_FOLLOW, CMD_COLLAB_LEAVE, CMD_COLLAB_PEER_CURSORS, CMD_COLLAB_VOICE_STATE,
    CMD_COLLAB_WORKER_ADD_PEER, CMD_COLLAB_WORKER_CURSOR_UPSERT, CMD_COLLAB_WORKER_ERROR,
    CMD_COLLAB_WORKER_P2P_INFO, CMD_COLLAB_WORKER_PEER_FOLLOW,
};
use srx_proto::{
    CMD_COLLAB_JOIN, CollabFollowReq, CollabFollowResp, CollabJoinReq, CollabJoinResp,
    CollabLeaveReq, CollabLeaveResp, CollabPeerCursorDto, CollabPeerCursorsReq,
    CollabPeerCursorsResp, CollabVoiceStateReq, CollabVoiceStateResp, CollabWorkerAck,
    CollabWorkerAddPeerReq, CollabWorkerError, CollabWorkerP2pInfoResp, CollabWorkerPeerFollowReq,
    EgressTier, FRAME_HEADER_LEN, FrameFlags, ProtoVersion, RpcEnvelope, SocketPlane,
    StreamSeqTracker, decode_worker_frame, decode_worker_frame_header, encode_worker_frame,
};
use srx_sandbox_sys::{
    ChildProcessHandle, JailPlan, spawn_confined_process, terminate_process_group,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, ChildStdout};
use std::time::{Duration, Instant};

const MAX_COLLAB_WORKER_FRAME_BYTES: usize = 1_048_576;

fn hex_encode_node_id(node_id: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in node_id {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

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
    if total_len > MAX_COLLAB_WORKER_FRAME_BYTES {
        return Err(format!(
            "WorkerPipe frame length {total_len} exceeds {MAX_COLLAB_WORKER_FRAME_BYTES}"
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

#[derive(Debug)]
struct ActiveCollabWorker {
    handle: ChildProcessHandle,
    stdin: ChildStdin,
    stdout: ChildStdout,
    next_tx_seq: u64,
    rx_tracker: StreamSeqTracker,
}

/// Default idle reap TTL after leaving a collaboration room (`60 s`).
pub const DEFAULT_COLLAB_IDLE_REAP_SECS: u64 = 60;
/// Maximum configurable idle reap TTL (`24 h`).
pub const MAX_COLLAB_IDLE_REAP_SECS: u64 = 86_400;

/// Maximum follow edges tracked inside [`CollabDaemonState`].
pub const MAX_DAEMON_FOLLOW_PEERS: usize = 256;
/// Maximum remote peer cursors tracked inside [`CollabDaemonState`].
pub const MAX_DAEMON_PEER_CURSORS: usize = 256;
/// Maximum ASCII length accepted for a collaboration `thread_id` or `room_id`.
pub const MAX_COLLAB_ID_BYTES: usize = 64;
const MAX_CURSOR_LABEL_BYTES: usize = 128;
const MAX_CURSOR_DOC_ID_BYTES: usize = 256;

fn validate_clean_text(field: &str, raw: &str, max_bytes: usize) -> Result<(), DaemonError> {
    if raw.trim().is_empty()
        || raw.len() > max_bytes
        || raw.chars().any(|c| {
            c.is_control() || is_invisible_format(c) || matches!(c, '\u{E0000}'..='\u{E007F}')
        })
    {
        return Err(DaemonError::BadRequest(format!(
            "invalid {field} (length 1..={max_bytes}, no control or BiDi chars)"
        )));
    }
    Ok(())
}

fn validate_collab_id(field: &str, raw: &str) -> Result<(), DaemonError> {
    if raw.is_empty()
        || raw.len() > MAX_COLLAB_ID_BYTES
        || !raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(DaemonError::BadRequest(format!(
            "invalid {field} (expected 1..={MAX_COLLAB_ID_BYTES} ASCII [A-Za-z0-9_-])"
        )));
    }
    Ok(())
}

/// Resolves `srx-collab-worker` from validated `SRX_COLLAB_WORKER_BIN` override or `srx_sys::resolve_helper_bin`.
pub fn resolve_collab_worker_bin() -> Result<PathBuf, String> {
    if let Some(raw) = std::env::var_os("SRX_COLLAB_WORKER_BIN").filter(|v| !v.is_empty()) {
        let candidate = PathBuf::from(raw);
        if srx_sys::is_safe_helper_file(&candidate) {
            return Ok(candidate);
        }
        return Err(format!(
            "SRX_COLLAB_WORKER_BIN '{}' is missing, a symlink, or not a safe executable",
            candidate.display()
        ));
    }
    srx_sys::resolve_helper_bin("srx-collab-worker").ok_or_else(|| {
        "srx-collab-worker binary not found; build with `cargo build -p srx-collab --features collab-live --bin srx-collab-worker`"
            .to_owned()
    })
}

/// Builds a confined [`JailPlan`] for `srx-collab-worker`.
pub fn build_collab_worker_jail_plan(
    bin_path: &Path,
    state_dir: &Path,
    room_id: &str,
    relay_url: Option<&str>,
    egress: EgressTier,
    idle_timeout_s: u64,
    local_node_id: [u8; 32],
) -> JailPlan {
    let mut read_only_mounts = Vec::new();
    if let Some(parent) = bin_path.parent()
        && !parent.as_os_str().is_empty()
    {
        read_only_mounts.push(parent.to_string_lossy().into_owned());
    }
    let egress_arg = match egress {
        EgressTier::AirgapLocal => "airgap-local",
        EgressTier::LanVpnMesh => "lan-vpn-mesh",
        EgressTier::InternetRelay => "internet-relay",
    };
    let mut command = vec![
        bin_path.to_string_lossy().into_owned(),
        "--egress".to_owned(),
        egress_arg.to_owned(),
        "--room-id".to_owned(),
        room_id.to_owned(),
        "--idle-timeout-s".to_owned(),
        idle_timeout_s
            .clamp(1, MAX_COLLAB_IDLE_REAP_SECS)
            .to_string(),
        "--stdio-ipc".to_owned(),
        "--local-node-id".to_owned(),
        hex_encode_node_id(&local_node_id),
    ];
    if let Some(url) = relay_url {
        command.push("--relay-url".to_owned());
        command.push(url.to_owned());
    }
    let state_str = state_dir.to_string_lossy().into_owned();
    let allow_net = egress != EgressTier::AirgapLocal;
    JailPlan {
        worktree_root: state_str.clone(),
        read_only_mounts,
        writable_dirs: vec![state_str.clone()],
        command,
        clean_env: BTreeMap::new(),
        deny_network: !allow_net,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: allow_net,
        allow_network_inbound: allow_net,
        allow_udp: allow_net,
        allow_unix_socket_dir: Some(state_str),
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: true,
        stdio_piped: true,
        use_seatbelt_if_available: cfg!(target_os = "macos"),
        inherit_handles: Vec::new(),
    }
}

/// Resident collaboration coordination state owned by `DaemonRuntime`.
#[derive(Debug)]
pub struct CollabDaemonState {
    local_node_id: [u8; 32],
    active_room: Option<String>,
    active_relay_url: Option<String>,
    active_egress: EgressTier,
    idle_reap_started: bool,
    idle_reap_deadline: Option<Instant>,
    idle_ttl_secs: u64,
    worker: Option<ActiveCollabWorker>,
    worker_spec: Option<(String, Option<String>, EgressTier)>,
    worker_unavailable_reason: Option<String>,
    muted: bool,
    deafened: bool,
    following: Option<[u8; 32]>,
    peer_follows: BTreeMap<[u8; 32], [u8; 32]>,
    cursors: BTreeMap<[u8; 32], CollabPeerCursorDto>,
}

impl Drop for CollabDaemonState {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

impl Default for CollabDaemonState {
    fn default() -> Self {
        Self::new([1u8; 32])
    }
}

impl CollabDaemonState {
    /// Creates a new fail-closed collaboration state anchored to `local_node_id`.
    pub fn new(local_node_id: [u8; 32]) -> Self {
        Self {
            local_node_id,
            active_room: None,
            active_relay_url: None,
            active_egress: EgressTier::AirgapLocal,
            idle_reap_started: false,
            idle_reap_deadline: None,
            idle_ttl_secs: DEFAULT_COLLAB_IDLE_REAP_SECS,
            worker: None,
            worker_spec: None,
            worker_unavailable_reason: None,
            muted: false,
            deafened: false,
            following: None,
            peer_follows: BTreeMap::new(),
            cursors: BTreeMap::new(),
        }
    }

    pub fn active_room(&self) -> Option<&str> {
        self.active_room.as_deref()
    }

    pub fn active_relay_url(&self) -> Option<&str> {
        self.active_relay_url.as_deref()
    }

    pub fn idle_reap_started(&self) -> bool {
        self.idle_reap_started
    }

    pub fn following(&self) -> Option<[u8; 32]> {
        self.following
    }

    pub fn idle_ttl_secs(&self) -> u64 {
        self.idle_ttl_secs
    }

    pub fn set_idle_ttl_secs(&mut self, secs: u64) {
        self.idle_ttl_secs = secs.clamp(1, MAX_COLLAB_IDLE_REAP_SECS);
    }

    pub fn active_worker_pid(&self) -> Option<u32> {
        self.worker.as_ref().map(|w| w.handle.pid)
    }

    pub fn worker_unavailable_reason(&self) -> Option<&str> {
        self.worker_unavailable_reason.as_deref()
    }

    /// Spawns or reuses the confined `srx-collab-worker` child process on room join.
    pub fn ensure_worker_spawned(
        &mut self,
        state_dir: &Path,
        room_id: &str,
        relay_url: Option<&str>,
        egress: EgressTier,
    ) -> Option<u32> {
        let bin_path = match resolve_collab_worker_bin() {
            Ok(p) => p,
            Err(reason) => {
                if egress == EgressTier::AirgapLocal {
                    self.stop_worker();
                    self.worker_unavailable_reason =
                        Some("collab worker blocked under AirgapLocal egress".to_owned());
                    return None;
                }
                self.worker_unavailable_reason = Some(reason);
                return None;
            }
        };
        self.ensure_worker_spawned_with_bin(&bin_path, state_dir, room_id, relay_url, egress)
    }

    /// Spawns or reuses an explicit validated `srx-collab-worker` binary with `WorkerPipe` IPC.
    pub fn ensure_worker_spawned_with_bin(
        &mut self,
        bin_path: &Path,
        state_dir: &Path,
        room_id: &str,
        relay_url: Option<&str>,
        egress: EgressTier,
    ) -> Option<u32> {
        self.ensure_worker_spawned_with_p2p(bin_path, state_dir, room_id, relay_url, egress, false)
    }

    /// Spawns or reuses an explicit validated `srx-collab-worker` binary with optional `iroh` P2P.
    pub fn ensure_worker_spawned_with_p2p(
        &mut self,
        bin_path: &Path,
        state_dir: &Path,
        room_id: &str,
        relay_url: Option<&str>,
        egress: EgressTier,
        enable_p2p: bool,
    ) -> Option<u32> {
        self.idle_reap_deadline = None;
        if egress == EgressTier::AirgapLocal {
            self.stop_worker();
            self.worker_unavailable_reason =
                Some("collab worker blocked under AirgapLocal egress".to_owned());
            return None;
        }
        if let Err(err) = validate_collab_id("room_id", room_id) {
            self.stop_worker();
            self.worker_unavailable_reason = Some(err.to_string());
            return None;
        }
        let canonical_relay = match relay_url {
            Some(url) => {
                if url.trim() != url
                    || url.chars().any(|c| {
                        c.is_control()
                            || is_invisible_format(c)
                            || matches!(c, '\u{E0000}'..='\u{E007F}')
                    })
                {
                    self.stop_worker();
                    self.worker_unavailable_reason =
                        Some("invalid relay_url characters or whitespace".to_owned());
                    return None;
                }
                match validate_relay_authority(url) {
                    Ok(v) => Some(v.canonical_url),
                    Err(err) => {
                        self.stop_worker();
                        self.worker_unavailable_reason = Some(err.to_string());
                        return None;
                    }
                }
            }
            None => None,
        };
        if let Err(err) = srx_sys::validate_clean_dir_path(state_dir, "state_dir") {
            self.stop_worker();
            self.worker_unavailable_reason = Some(err.to_string());
            return None;
        }
        if let Ok(meta) = std::fs::symlink_metadata(state_dir)
            && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
        {
            self.stop_worker();
            self.worker_unavailable_reason =
                Some("state_dir must be a regular non-symlink directory".to_owned());
            return None;
        }
        if !srx_sys::is_safe_helper_file(bin_path) {
            self.stop_worker();
            self.worker_unavailable_reason = Some(format!(
                "collab worker binary '{}' is missing, a symlink, or not a safe executable",
                bin_path.display()
            ));
            return None;
        }
        let desired_spec = (room_id.to_owned(), canonical_relay.clone(), egress);
        if let Some(ref mut existing) = self.worker {
            if self.worker_spec.as_ref() == Some(&desired_spec) {
                match existing.handle.try_wait() {
                    Ok(None) => return Some(existing.handle.pid),
                    _ => {
                        self.worker = None;
                        self.worker_spec = None;
                    }
                }
            } else {
                self.stop_worker();
            }
        }
        let mut plan = build_collab_worker_jail_plan(
            bin_path,
            state_dir,
            room_id,
            canonical_relay.as_deref(),
            egress,
            self.idle_ttl_secs,
            self.local_node_id,
        );
        if enable_p2p {
            plan.command.push("--iroh-p2p".to_owned());
            plan.allow_loopback_bind = egress != EgressTier::AirgapLocal;
        }
        let mut handle = match spawn_confined_process(&plan) {
            Ok(h) => h,
            Err(err) => {
                self.worker_spec = None;
                self.worker_unavailable_reason = Some(err.to_string());
                return None;
            }
        };
        let (Some(stdin), Some(mut stdout)) = (handle.take_stdin(), handle.take_stdout()) else {
            let _ = terminate_process_group(&mut handle, Duration::from_millis(250));
            self.worker_spec = None;
            self.worker_unavailable_reason =
                Some("srx-collab-worker stdio pipe missing".to_owned());
            return None;
        };
        let mut rx_tracker = StreamSeqTracker::new();
        let ready = match recv_worker_frame(&mut stdout, &mut rx_tracker) {
            Ok(Some(env)) if env.kind == CMD_COLLAB_JOIN => {
                serde_json::from_slice::<CollabJoinResp>(&env.body_bytes).ok()
            }
            _ => None,
        };
        if !matches!(ready, Some(r) if r.joined && r.room_id == room_id) {
            let _ = terminate_process_group(&mut handle, Duration::from_millis(250));
            self.worker_spec = None;
            self.worker_unavailable_reason =
                Some("srx-collab-worker failed WorkerPipe ready handshake".to_owned());
            return None;
        }
        let pid = handle.pid;
        self.worker_unavailable_reason = None;
        self.worker_spec = Some(desired_spec);
        self.worker = Some(ActiveCollabWorker {
            handle,
            stdin,
            stdout,
            next_tx_seq: 0,
            rx_tracker,
        });
        Some(pid)
    }

    fn call_worker_json<Req: Serialize, Resp: DeserializeOwned>(
        &mut self,
        kind: u16,
        req: &Req,
    ) -> Result<Option<Resp>, DaemonError> {
        let Some(ref mut w) = self.worker else {
            return Ok(None);
        };
        let body = serde_json::to_vec(req)
            .map_err(|e| DaemonError::BadRequest(format!("encode collab worker req: {e}")))?;
        if let Err(err) = send_worker_frame(&mut w.stdin, &mut w.next_tx_seq, kind, body) {
            self.stop_worker();
            return Err(DaemonError::Io(err));
        }
        let env = match recv_worker_frame(&mut w.stdout, &mut w.rx_tracker) {
            Ok(Some(e)) => e,
            Ok(None) => {
                self.stop_worker();
                return Err(DaemonError::Io(
                    "srx-collab-worker closed WorkerPipe unexpectedly".to_owned(),
                ));
            }
            Err(err) => {
                self.stop_worker();
                return Err(DaemonError::Io(err));
            }
        };
        if env.kind == CMD_COLLAB_WORKER_ERROR {
            let msg = serde_json::from_slice::<CollabWorkerError>(&env.body_bytes)
                .map(|e| e.message)
                .unwrap_or_else(|_| "collab worker rejected request".to_owned());
            return Err(DaemonError::BadRequest(msg));
        }
        if env.kind != kind {
            self.stop_worker();
            return Err(DaemonError::Io(format!(
                "srx-collab-worker opcode mismatch: expected {kind:#x}, got {:#x}",
                env.kind
            )));
        }
        let decoded = serde_json::from_slice::<Resp>(&env.body_bytes)
            .map_err(|e| DaemonError::Io(format!("decode collab worker resp: {e}")))?;
        Ok(Some(decoded))
    }

    /// Terminates any active `srx-collab-worker` once the idle reap deadline expires.
    pub fn reap_if_idle(&mut self, now: Instant) -> bool {
        if self.idle_reap_deadline.is_some_and(|d| now >= d) {
            self.stop_worker();
            return true;
        }
        false
    }

    /// Queries `iroh` P2P status and endpoint address JSON from the live worker.
    pub fn worker_p2p_info(&mut self) -> Result<Option<CollabWorkerP2pInfoResp>, DaemonError> {
        self.call_worker_json::<_, CollabWorkerP2pInfoResp>(
            CMD_COLLAB_WORKER_P2P_INFO,
            &serde_json::json!({}),
        )
    }

    /// Registers a remote peer `iroh::EndpointAddr` JSON on the live worker.
    pub fn worker_add_peer(
        &mut self,
        req: &CollabWorkerAddPeerReq,
    ) -> Result<Option<CollabWorkerAck>, DaemonError> {
        validate_clean_text("device_label", &req.device_label, MAX_CURSOR_LABEL_BYTES)?;
        if req.endpoint_addr_json.is_empty() || req.endpoint_addr_json.len() > 8_192 {
            return Err(DaemonError::BadRequest(
                "invalid endpoint_addr_json length (expected 1..=8192)".to_owned(),
            ));
        }
        self.call_worker_json::<_, CollabWorkerAck>(CMD_COLLAB_WORKER_ADD_PEER, req)
    }

    /// Immediately terminates any active `srx-collab-worker` and clears the idle deadline.
    pub fn stop_worker(&mut self) {
        if let Some(mut w) = self.worker.take() {
            drop(w.stdin);
            drop(w.stdout);
            let _ = terminate_process_group(&mut w.handle, Duration::from_millis(250));
        }
        self.worker_spec = None;
        self.idle_reap_deadline = None;
    }

    /// Joins a live collaboration room (`CMD_COLLAB_JOIN`, `0x00D0`).
    pub fn join(&mut self, req: &CollabJoinReq) -> Result<CollabJoinResp, DaemonError> {
        if req.plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(CMD_COLLAB_JOIN));
        }
        if req.egress == EgressTier::AirgapLocal {
            return Err(DaemonError::BadRequest(
                "collab join blocked under AirgapLocal egress".to_owned(),
            ));
        }
        validate_collab_id("thread_id", &req.thread_id)?;
        let validated_relay = match req.relay_url.as_deref() {
            Some(url) => {
                if url.trim() != url
                    || url.chars().any(|c| {
                        c.is_control()
                            || is_invisible_format(c)
                            || matches!(c, '\u{E0000}'..='\u{E007F}')
                    })
                {
                    return Err(DaemonError::BadRequest(
                        "invalid relay_url characters or whitespace".to_owned(),
                    ));
                }
                Some(
                    validate_relay_authority(url)
                        .map_err(|e| DaemonError::BadRequest(e.to_string()))?
                        .canonical_url,
                )
            }
            None => None,
        };
        self.active_room = Some(req.thread_id.clone());
        self.active_relay_url = validated_relay;
        self.active_egress = req.egress;
        self.idle_reap_started = false;
        self.idle_reap_deadline = None;
        let peer_count = u32::try_from(self.cursors.len().saturating_add(1)).unwrap_or(u32::MAX);
        Ok(CollabJoinResp {
            joined: true,
            room_id: req.thread_id.clone(),
            peer_count,
        })
    }

    /// Leaves the active collaboration room and starts idle reap (`CMD_COLLAB_LEAVE`, `0x00D1`).
    pub fn leave(&mut self, req: &CollabLeaveReq) -> Result<CollabLeaveResp, DaemonError> {
        validate_collab_id("room_id", &req.room_id)?;
        if let Some(active) = self.active_room.as_deref()
            && active != req.room_id
        {
            return Err(DaemonError::BadRequest(
                "room_id does not match active collaboration room".to_owned(),
            ));
        }
        if self.worker.is_some() {
            let _ = self.call_worker_json::<_, CollabLeaveResp>(CMD_COLLAB_LEAVE, req);
            if let Some(mut w) = self.worker.take() {
                drop(w.stdin);
                drop(w.stdout);
                let deadline = Instant::now() + Duration::from_millis(250);
                let mut exited = false;
                while Instant::now() < deadline {
                    if matches!(w.handle.try_wait(), Ok(Some(_))) {
                        exited = true;
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                if !exited {
                    let _ = terminate_process_group(&mut w.handle, Duration::from_millis(250));
                }
            }
            self.worker_spec = None;
        }
        self.active_room = None;
        self.active_relay_url = None;
        self.active_egress = EgressTier::AirgapLocal;
        self.following = None;
        self.muted = false;
        self.deafened = false;
        self.idle_reap_started = true;
        self.idle_reap_deadline = Some(Instant::now() + Duration::from_secs(self.idle_ttl_secs));
        Ok(CollabLeaveResp {
            left: true,
            idle_reap_started: true,
        })
    }

    /// Updates a peer follow edge, rejecting zero IDs, capacity overflow, and cycles.
    pub fn set_peer_follow(
        &mut self,
        follower: [u8; 32],
        target: Option<[u8; 32]>,
    ) -> Result<(), DaemonError> {
        if follower == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "zero follower node_id rejected".to_owned(),
            ));
        }
        match target {
            Some(t) => {
                if t == [0u8; 32] || t == follower {
                    return Err(DaemonError::BadRequest(
                        "invalid peer follow target".to_owned(),
                    ));
                }
                if !self.peer_follows.contains_key(&follower)
                    && self.peer_follows.len() >= MAX_DAEMON_FOLLOW_PEERS
                {
                    return Err(DaemonError::BadRequest(format!(
                        "follow edge limit exceeded ({MAX_DAEMON_FOLLOW_PEERS})"
                    )));
                }
                let mut cursor = Some(t);
                let mut visited = BTreeSet::new();
                while let Some(node) = cursor {
                    if node == follower || !visited.insert(node) {
                        return Err(DaemonError::BadRequest("follow cycle detected".to_owned()));
                    }
                    cursor = self.peer_follows.get(&node).copied();
                }
                if self.worker.is_some() {
                    let _ = self.call_worker_json::<_, CollabWorkerAck>(
                        CMD_COLLAB_WORKER_PEER_FOLLOW,
                        &CollabWorkerPeerFollowReq {
                            follower_node_id: follower,
                            target_node_id: Some(t),
                        },
                    )?;
                }
                self.peer_follows.insert(follower, t);
            }
            None => {
                if self.worker.is_some() {
                    let _ = self.call_worker_json::<_, CollabWorkerAck>(
                        CMD_COLLAB_WORKER_PEER_FOLLOW,
                        &CollabWorkerPeerFollowReq {
                            follower_node_id: follower,
                            target_node_id: None,
                        },
                    )?;
                }
                self.peer_follows.remove(&follower);
            }
        }
        Ok(())
    }

    /// Sets or clears the local peer's follow target (`CMD_COLLAB_FOLLOW`, `0x00D2`).
    pub fn follow(&mut self, req: &CollabFollowReq) -> Result<CollabFollowResp, DaemonError> {
        if let Some(resp) = self.call_worker_json::<_, CollabFollowResp>(CMD_COLLAB_FOLLOW, req)? {
            self.following = resp.following_node_id;
            return Ok(resp);
        }
        match req.target_node_id {
            None => {
                self.following = None;
                Ok(CollabFollowResp {
                    following_node_id: None,
                })
            }
            Some(target) => {
                if target == [0u8; 32] {
                    return Err(DaemonError::BadRequest(
                        "cannot follow zero node_id".to_owned(),
                    ));
                }
                if target == self.local_node_id {
                    return Err(DaemonError::BadRequest("cannot follow self".to_owned()));
                }
                let mut cursor = Some(target);
                let mut visited = BTreeSet::new();
                while let Some(node) = cursor {
                    if node == self.local_node_id {
                        return Err(DaemonError::BadRequest(
                            "follow cycle detected; target loops to local peer".to_owned(),
                        ));
                    }
                    if !visited.insert(node) {
                        return Err(DaemonError::BadRequest(
                            "follow cycle detected among remote peers".to_owned(),
                        ));
                    }
                    cursor = self.peer_follows.get(&node).copied();
                }
                self.following = Some(target);
                Ok(CollabFollowResp {
                    following_node_id: Some(target),
                })
            }
        }
    }

    /// Updates local mute/deafen state (`CMD_COLLAB_VOICE_STATE`, `0x00D3`).
    pub fn voice_state(
        &mut self,
        req: &CollabVoiceStateReq,
    ) -> Result<CollabVoiceStateResp, DaemonError> {
        if self.active_egress == EgressTier::AirgapLocal {
            return Err(DaemonError::BadRequest(
                "voice state blocked under AirgapLocal egress".to_owned(),
            ));
        }
        let active = self
            .active_room
            .as_deref()
            .ok_or_else(|| DaemonError::BadRequest("no active collaboration room".to_owned()))?;
        if active != req.room_id {
            return Err(DaemonError::BadRequest(
                "room_id does not match active collaboration room".to_owned(),
            ));
        }
        if let Some(resp) =
            self.call_worker_json::<_, CollabVoiceStateResp>(CMD_COLLAB_VOICE_STATE, req)?
        {
            self.muted = resp.muted;
            self.deafened = resp.deafened;
            return Ok(resp);
        }
        self.deafened = req.deafened;
        self.muted = req.muted || req.deafened;
        Ok(CollabVoiceStateResp {
            muted: self.muted,
            deafened: self.deafened,
        })
    }

    /// Applies one bounded LWW peer cursor update.
    pub fn upsert_cursor(&mut self, cursor: CollabPeerCursorDto) -> Result<bool, DaemonError> {
        if cursor.node_id == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "zero node_id rejected in cursor update".to_owned(),
            ));
        }
        validate_clean_text("device_label", &cursor.device_label, MAX_CURSOR_LABEL_BYTES)?;
        validate_clean_text("doc_id", &cursor.doc_id, MAX_CURSOR_DOC_ID_BYTES)?;
        if !self.cursors.contains_key(&cursor.node_id)
            && self.cursors.len() >= MAX_DAEMON_PEER_CURSORS
        {
            return Err(DaemonError::BadRequest(format!(
                "peer cursor limit exceeded ({MAX_DAEMON_PEER_CURSORS})"
            )));
        }
        if let Some(ack) =
            self.call_worker_json::<_, CollabWorkerAck>(CMD_COLLAB_WORKER_CURSOR_UPSERT, &cursor)?
        {
            if ack.ok {
                self.cursors.insert(cursor.node_id, cursor);
            }
            return Ok(ack.ok);
        }
        let replace = self
            .cursors
            .get(&cursor.node_id)
            .is_none_or(|prev| cursor.updated_lamport >= prev.updated_lamport);
        if replace {
            self.cursors.insert(cursor.node_id, cursor);
        }
        Ok(replace)
    }

    /// Lists bounded peer cursors optionally filtered by `doc_id` (`CMD_COLLAB_PEER_CURSORS`, `0x00D4`).
    pub fn peer_cursors(
        &mut self,
        req: &CollabPeerCursorsReq,
    ) -> Result<CollabPeerCursorsResp, DaemonError> {
        validate_collab_id("room_id", &req.room_id)?;
        if let Some(doc_id) = req.doc_id.as_deref() {
            validate_clean_text("doc_id", doc_id, MAX_CURSOR_DOC_ID_BYTES)?;
        }
        if let Some(resp) =
            self.call_worker_json::<_, CollabPeerCursorsResp>(CMD_COLLAB_PEER_CURSORS, req)?
        {
            for c in &resp.cursors {
                self.cursors.insert(c.node_id, c.clone());
            }
            return Ok(resp);
        }
        let cursors = self
            .cursors
            .values()
            .filter(|c| req.doc_id.as_deref().is_none_or(|d| c.doc_id == d))
            .take(MAX_DAEMON_PEER_CURSORS)
            .cloned()
            .collect();
        Ok(CollabPeerCursorsResp { cursors })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_worker_spawned_clears_worker_spec_on_stop_and_mismatch() {
        let mut state = CollabDaemonState::new([7u8; 32]);
        let dir = std::env::temp_dir().join(format!("srxd-collab-spec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);

        let pid = state.ensure_worker_spawned(&dir, "room-a", None, EgressTier::LanVpnMesh);
        assert_eq!(state.worker_spec.is_some(), pid.is_some());
        state.stop_worker();
        assert!(state.worker_spec.is_none());
        assert!(state.active_worker_pid().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
