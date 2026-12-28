//! Live Unix-socket RPC client helpers and automatic `srxd` startup for `srx`.

use serde::Serialize;
use serde::de::DeserializeOwned;
#[cfg(unix)]
use srx_proto::{CMD_PING, ErrorPayload, LocalRpcClient, ProtoError, SocketPlane};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Structured RPC error preserving `ErrorPayload.code` for CLI exit-code mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RpcClientError {
    pub code: Option<String>,
    pub message: String,
}

impl fmt::Display for RpcClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.code {
            Some(c) => write!(f, "{c}: {}", self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

#[cfg(unix)]
fn parse_proto_error(err: ProtoError) -> RpcClientError {
    if let ProtoError::Io(ref raw) = err
        && let Ok(payload) = serde_json::from_str::<ErrorPayload>(raw)
    {
        return RpcClientError {
            code: Some(payload.code),
            message: payload.message,
        };
    }
    RpcClientError {
        code: None,
        message: err.to_string(),
    }
}

use srx_proto::is_invisible_format as is_bidi_override;

fn validate_cli_dir(path: &Path, label: &str) -> Result<(), String> {
    if path.as_os_str().is_empty()
        || path
            .to_string_lossy()
            .chars()
            .any(|c| c == '\0' || c.is_control() || is_bidi_override(c))
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(format!(
            "{label} '{}' is empty, contains control/BiDi characters, or traverses '..'",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn validate_state_dir_for_rpc(state_dir: &Path) -> Result<(), String> {
    validate_cli_dir(state_dir, "state_dir")?;
    match std::fs::symlink_metadata(state_dir) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_dir() => Err(format!(
            "state_dir '{}' must be a regular non-symlink directory",
            state_dir.display()
        )),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!(
            "cannot stat state_dir '{}': {e}",
            state_dir.display()
        )),
    }
}

/// Sends a typed JSON RPC request and preserves structured [`ErrorPayload`] codes.
#[cfg(unix)]
pub fn rpc_call_structured<Req: Serialize, Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
    req: &Req,
) -> Result<Resp, RpcClientError> {
    validate_state_dir_for_rpc(state_dir).map_err(|message| RpcClientError {
        code: Some("invalid_path".to_owned()),
        message,
    })?;
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| RpcClientError {
        code: None,
        message: format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        ),
    })?;
    let body = serde_json::to_vec(req).map_err(|e| RpcClientError {
        code: Some("bad_request".to_owned()),
        message: e.to_string(),
    })?;
    let resp_bytes = client.call_raw(kind, body).map_err(parse_proto_error)?;
    serde_json::from_slice(&resp_bytes).map_err(|e| RpcClientError {
        code: None,
        message: format!("invalid srxd response JSON: {e}"),
    })
}

/// Sends a binary `postcard` RPC request and returns raw response bytes.
#[cfg(unix)]
pub fn rpc_call_postcard_raw(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
    body: Vec<u8>,
) -> Result<Vec<u8>, RpcClientError> {
    validate_state_dir_for_rpc(state_dir).map_err(|message| RpcClientError {
        code: Some("invalid_path".to_owned()),
        message,
    })?;
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| RpcClientError {
        code: None,
        message: format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        ),
    })?;
    client.call_raw(kind, body).map_err(parse_proto_error)
}

/// Sends an empty-body RPC request and preserves structured [`ErrorPayload`] codes.
#[cfg(unix)]
pub fn rpc_call_empty_structured<Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
) -> Result<Resp, RpcClientError> {
    validate_state_dir_for_rpc(state_dir).map_err(|message| RpcClientError {
        code: Some("invalid_path".to_owned()),
        message,
    })?;
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| RpcClientError {
        code: None,
        message: format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        ),
    })?;
    let resp_bytes = client
        .call_raw(kind, Vec::new())
        .map_err(parse_proto_error)?;
    serde_json::from_slice(&resp_bytes).map_err(|e| RpcClientError {
        code: None,
        message: format!("invalid srxd response JSON: {e}"),
    })
}

#[cfg(not(unix))]
pub fn rpc_call_structured<Req: Serialize, Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
    _req: &Req,
) -> Result<Resp, RpcClientError> {
    Err(RpcClientError {
        code: None,
        message: "live Windows Named Pipe client lands in Phase 1B".to_owned(),
    })
}

#[cfg(not(unix))]
pub fn rpc_call_empty_structured<Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
) -> Result<Resp, RpcClientError> {
    Err(RpcClientError {
        code: None,
        message: "live Windows Named Pipe client lands in Phase 1B".to_owned(),
    })
}

/// Sends a typed JSON RPC request to `srxd`'s `client.sock` or `admin.sock`.
#[cfg(unix)]
pub fn rpc_call<Req: Serialize, Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
    req: &Req,
) -> Result<Resp, String> {
    validate_state_dir_for_rpc(state_dir)?;
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| {
        format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        )
    })?;
    let body = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    let resp_bytes = client.call_raw(kind, body).map_err(|e| e.to_string())?;
    serde_json::from_slice(&resp_bytes).map_err(|e| format!("invalid srxd response JSON: {e}"))
}

/// Sends an empty-body RPC request and returns the raw JSON bytes.
#[cfg(unix)]
pub fn rpc_call_empty<Resp: DeserializeOwned>(
    state_dir: &Path,
    plane: SocketPlane,
    kind: u16,
) -> Result<Resp, String> {
    validate_state_dir_for_rpc(state_dir)?;
    let sock = match plane {
        SocketPlane::Admin => state_dir.join("admin.sock"),
        _ => state_dir.join("client.sock"),
    };
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| {
        format!(
            "cannot connect to srxd at {} ({e}); run `srx daemon start`",
            sock.display()
        )
    })?;
    let resp_bytes = client
        .call_raw(kind, Vec::new())
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&resp_bytes).map_err(|e| format!("invalid srxd response JSON: {e}"))
}

#[cfg(not(unix))]
pub fn rpc_call<Req: Serialize, Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
    _req: &Req,
) -> Result<Resp, String> {
    Err("live Windows Named Pipe client lands in Phase 1B".to_owned())
}

#[cfg(not(unix))]
pub fn rpc_call_empty<Resp: DeserializeOwned>(
    _state_dir: &Path,
    _plane: srx_proto::SocketPlane,
    _kind: u16,
) -> Result<Resp, String> {
    Err("live Windows Named Pipe client lands in Phase 1B".to_owned())
}

/// Starts `srxd` in the background if `client.sock` is not already reachable.
///
/// Coordinates concurrent launches through `srx_sys::ensure_daemon_ready` (`srxd-boot.lock`),
/// reaps stale sockets when `srxd.lock` is released, and logs scrubbed bootstrap lines to `srxd.log`.
pub fn ensure_daemon_running(state_dir: &Path, workspace_root: &Path) -> Result<PathBuf, String> {
    validate_cli_dir(state_dir, "state_dir")?;
    validate_cli_dir(workspace_root, "workspace_root")?;
    let sock = state_dir.join("client.sock");
    let opts = srx_sys::DaemonBootOptions::for_state_dir(state_dir.to_path_buf());
    let log = srx_sys::RotatingPrivateLog::for_state_dir(state_dir);
    let ws = workspace_root.to_path_buf();
    let scrub = |line: &str| {
        use srx_policy::SecretMatcher;
        let matcher = srx_policy::LinearSecretMatcher::new();
        matcher.redact(line).0
    };
    let outcome = srx_sys::ensure_daemon_ready(
        &opts,
        probe_daemon_ready,
        |dir| {
            let srxd_bin = find_srxd_binary();
            let mut cmd = Command::new(&srxd_bin);
            cmd.arg("--state-dir")
                .arg(dir)
                .arg("--workspace")
                .arg(&ws)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            for key in srx_sandbox_sys::PROVIDER_API_KEY_ENV {
                cmd.env_remove(key);
            }
            match cmd.spawn() {
                Ok(_child) => {
                    let _ = log.append_line(
                        &format!(
                            "srxd spawned workspace={} bin={}",
                            ws.display(),
                            srxd_bin.display()
                        ),
                        Some(&scrub),
                    );
                    Ok(())
                }
                Err(e) => {
                    let msg = format!("failed to spawn {}: {e}", srxd_bin.display());
                    let _ = log.append_line(&msg, Some(&scrub));
                    Err(srx_sys::SysError::Io(msg))
                }
            }
        },
    )
    .map_err(|e| e.to_string())?;
    if outcome == srx_sys::DaemonBootOutcome::ReapedStaleAndStarted {
        let _ = log.append_line("reaped stale srxd sockets before start", Some(&scrub));
    }
    Ok(sock)
}

fn probe_daemon_ready(state_dir: &Path) -> bool {
    #[cfg(unix)]
    {
        let sock = state_dir.join("client.sock");
        sock.exists()
            && LocalRpcClient::connect(&sock, SocketPlane::Client)
                .and_then(|mut c| c.call_raw(CMD_PING, Vec::new()))
                .is_ok()
    }
    #[cfg(not(unix))]
    {
        let _ = state_dir;
        false
    }
}

fn find_srxd_binary() -> PathBuf {
    srx_sys::resolve_helper_bin("srxd")
        .unwrap_or_else(|| PathBuf::from(srx_sys::platform_bin_name("srxd")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_cli_dir_rejects_canonical_invisible_format_scalars() {
        for ch in ['\u{00AD}', '\u{200B}', '\u{3164}', '\u{FFF9}', '\u{E0001}'] {
            let p = PathBuf::from(format!("/tmp/srx{ch}dir"));
            assert!(
                validate_cli_dir(&p, "--state-dir").is_err(),
                "expected cli dir rejection for U+{:04X}",
                ch as u32
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn daemon_boot_reaps_stale_client_socket_before_spawn() {
        use std::os::unix::net::UnixListener;
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;
        let dir = std::env::temp_dir().join(format!(
            "srx-cli-boot-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let stale = dir.join("client.sock");
        let listener = UnixListener::bind(&stale);
        assert!(listener.is_ok());
        drop(listener);
        assert!(stale.exists());
        let ready = Arc::new(AtomicBool::new(false));
        let rp = Arc::clone(&ready);
        let rs = Arc::clone(&ready);
        let opts = srx_sys::DaemonBootOptions {
            state_dir: dir.clone(),
            startup_timeout: Duration::from_secs(2),
            initial_backoff: Duration::from_millis(5),
            max_backoff: Duration::from_millis(20),
        };
        let out = srx_sys::ensure_daemon_ready(
            &opts,
            move |_| rp.load(Ordering::Acquire),
            move |_| {
                assert!(!dir.join("client.sock").exists());
                rs.store(true, Ordering::Release);
                Ok(())
            },
        );
        assert_eq!(out.ok(), Some(srx_sys::DaemonBootOutcome::ReapedStaleAndStarted));
        let _ = std::fs::remove_dir_all(&opts.state_dir);
    }
}
