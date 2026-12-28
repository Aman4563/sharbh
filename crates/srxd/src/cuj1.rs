//! `CUJ 1` live chat, steer, verify-before-apply, restore points, and worktree leases.

use crate::{DaemonError, DaemonRuntime};
use serde::Deserialize;
use srx_proto::{EgressTier, SessionId, WorktreeCreateReq};
use srx_sandbox::{PinnedAllowRule, ProxyConfig, ProxyMode};
use srx_sys::{OsClock, SystemClock};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const AGENT_TIMEOUT: Duration = Duration::from_secs(120);
const VERIFY_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_STEER_BYTES: usize = 4_096;

#[derive(Debug, Deserialize)]
struct AgentRunJson {
    final_text: String,
}

struct Cuj1State {
    in_flight: BTreeSet<String>,
    steers: BTreeMap<String, Vec<String>>,
}

fn state() -> &'static Mutex<Cuj1State> {
    static STATE: OnceLock<Mutex<Cuj1State>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(Cuj1State {
            in_flight: BTreeSet::new(),
            steers: BTreeMap::new(),
        })
    })
}

fn cuj1_dir(state_dir: &Path, session_id: &str) -> PathBuf {
    state_dir.join("cuj1").join(session_id)
}

fn write_flag(path: &Path, body: &str) -> Result<(), DaemonError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| DaemonError::Io(e.to_string()))?;
    }
    let mut opts = OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(path)
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    file.write_all(body.as_bytes())
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    Ok(())
}

fn llm_endpoint() -> Option<(String, u16, String)> {
    let port = std::env::var("SRX_LLM_PORT")
        .ok()
        .and_then(|raw| raw.parse::<u16>().ok())?;
    if port == 0 {
        return None;
    }
    let host = std::env::var("SRX_LLM_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    if host != "127.0.0.1" && host != "::1" && host != "localhost" {
        return None;
    }
    let protocol = std::env::var("SRX_LLM_PROTOCOL").unwrap_or_else(|_| "openai".to_owned());
    Some((host, port, protocol))
}

fn empty_laptop_guidance() -> String {
    "No live inference endpoint. For Cloud API, run `srx auth login` or export a provider API key. For Offline Local, run `srx models pull` and set SRX_LLM_PORT to the loopback listener.".to_owned()
}

fn env_flag_truthy(key: &str) -> bool {
    std::env::var(key)
        .ok()
        .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
}

fn saved_mode_is_offline(state_dir: &Path) -> bool {
    let path = state_dir.join("onboarding-mode.toml");
    let Ok(body) = fs::read_to_string(path) else {
        return false;
    };
    body.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == "mode = \"offline\"" || trimmed == "mode=\"offline\""
    })
}

struct VaultCredential {
    slot: &'static str,
    secret: String,
    upstream_host: &'static str,
    upstream_base: &'static str,
    protocol: &'static str,
}

fn provider_route(
    env_key: &str,
) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    let keys = srx_sandbox_sys::PROVIDER_API_KEY_ENV;
    if keys.get(1).copied() == Some(env_key) {
        return Some((
            "keychain://sharbh/anthropic",
            "api.anthropic.com",
            "https://api.anthropic.com",
            "anthropic",
        ));
    }
    if keys.first().copied() == Some(env_key) {
        return Some((
            "keychain://sharbh/openai",
            "api.openai.com",
            "https://api.openai.com",
            "openai",
        ));
    }
    None
}

fn read_vault_credential(state_dir: &Path) -> Option<VaultCredential> {
    let vault = state_dir.join("byok");
    let keys = srx_sandbox_sys::PROVIDER_API_KEY_ENV;
    let ordered = [keys.get(1).copied(), keys.first().copied()];
    for env_key in ordered.into_iter().flatten() {
        let Some((slot, host, base, protocol)) = provider_route(env_key) else {
            continue;
        };
        let path = vault.join(env_key);
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            continue;
        }
        let Ok(secret) = fs::read_to_string(&path) else {
            continue;
        };
        let secret = secret.trim().to_owned();
        if secret.is_empty() || secret.chars().any(|c| c.is_control()) {
            continue;
        }
        return Some(VaultCredential {
            slot,
            secret,
            upstream_host: host,
            upstream_base: base,
            protocol,
        });
    }
    None
}

struct CloudProxyGuard {
    child: Child,
    port: u16,
    upstream_host: String,
    protocol: String,
    receipt_seed_hex: String,
}

impl Drop for CloudProxyGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn write_private_file(path: &Path, body: &str) -> Result<(), DaemonError> {
    write_flag(path, body)
}

fn spawn_cloud_proxy(
    state_dir: &Path,
    cred: &VaultCredential,
) -> Result<CloudProxyGuard, DaemonError> {
    let Some(proxy_bin) = locate_helper("srx-proxy") else {
        return Err(DaemonError::Io(
            "srx-proxy helper is missing. Build with `cargo build -p srx-sandbox --features proxy --bin srx-proxy`.".to_owned(),
        ));
    };
    let dir = state_dir.join("cuj1");
    fs::create_dir_all(&dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| DaemonError::Io(format!("CSPRNG failed: {e}")))?;
    if seed == [0u8; 32] {
        seed[0] = 1;
    }
    let pubkey = ed25519_dalek::SigningKey::from_bytes(&seed)
        .verifying_key()
        .to_bytes();
    let mut session_bytes = [0u8; 16];
    getrandom::fill(&mut session_bytes)
        .map_err(|e| DaemonError::Io(format!("CSPRNG failed: {e}")))?;
    if session_bytes == [0u8; 16] {
        session_bytes[0] = 1;
    }
    let cfg = ProxyConfig {
        session_id: SessionId(session_bytes),
        mode: ProxyMode::ScopedReverseProxy,
        egress_tier: EgressTier::InternetRelay,
        allowlist: vec![PinnedAllowRule {
            scheme: "https".to_owned(),
            host: cred.upstream_host.to_owned(),
            path_prefix: "/v1/".to_owned(),
            credential_slot: cred.slot.to_owned(),
            account_handle_header: None,
            require_cedar_permit: false,
            max_redirects: 0,
        }],
        deny_private_ranges: true,
        max_body_bytes: 1024 * 1024,
    };
    let cfg_path = dir.join("proxy-config.json");
    let cfg_json = serde_json::json!({
        "proxy": cfg,
        "upstream_base_url": cred.upstream_base,
        "byok_inference_only": true,
    })
    .to_string();
    write_private_file(&cfg_path, &cfg_json)?;
    let broker = serde_json::json!({ cred.slot: cred.secret }).to_string();
    let mut cmd = Command::new(&proxy_bin);
    cmd.env_clear()
        .args([
            "--receipt-pubkey-hex",
            &hex_encode(&pubkey),
            "--config-json",
        ])
        .arg(&cfg_path)
        .arg("--broker-stdin-json")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for key in ["PATH", "HOME", "TMPDIR", "LANG"] {
        if let Some(val) = std::env::var_os(key) {
            cmd.env(key, val);
        }
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| DaemonError::Io(format!("spawn srx-proxy: {e}")))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(broker.as_bytes())
            .map_err(|e| DaemonError::Io(format!("write proxy broker FD: {e}")))?;
    }
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| DaemonError::Io("srx-proxy stdout missing".to_owned()))?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let result = reader.read_line(&mut line).map(|_| line);
        let _ = tx.send(result);
    });
    let line = match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(line)) if !line.trim().is_empty() => line,
        Ok(Ok(_)) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DaemonError::Io(
                "srx-proxy exited before listen_addr".to_owned(),
            ));
        }
        Ok(Err(e)) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DaemonError::Io(format!("read srx-proxy listen_addr: {e}")));
        }
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DaemonError::Io(
                "srx-proxy listen_addr timed out".to_owned(),
            ));
        }
    };
    let parsed: serde_json::Value = serde_json::from_str(line.trim())
        .map_err(|e| DaemonError::Io(format!("parse srx-proxy listen_addr: {e}")))?;
    let listen = parsed["listen_addr"]
        .as_str()
        .ok_or_else(|| DaemonError::Io("srx-proxy listen_addr missing".to_owned()))?;
    let port = listen
        .rsplit(':')
        .next()
        .and_then(|p| p.parse::<u16>().ok())
        .filter(|p| *p != 0)
        .ok_or_else(|| DaemonError::Io("srx-proxy listen_addr port invalid".to_owned()))?;
    Ok(CloudProxyGuard {
        child,
        port,
        upstream_host: cred.upstream_host.to_owned(),
        protocol: cred.protocol.to_owned(),
        receipt_seed_hex: hex_encode(&seed),
    })
}

fn locate_helper(name: &str) -> Option<PathBuf> {
    srx_sys::resolve_helper_bin(name)
}

fn git_output(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

/// Reaps dead worktree leases and unlinks orphan directories under the worktrees root.
pub fn reap_worktree_leases(runtime: &DaemonRuntime) {
    let now_ns = SystemClock.now_ns();
    let report = {
        let Ok(db) = runtime.kernel_db.lock() else {
            return;
        };
        db.reap_dead_worktree_leases(now_ns, |pid| {
            if pid == 0 {
                return None;
            }
            let alive = Command::new("kill")
                .args(["-0", &pid.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
            if alive { Some(1) } else { None }
        })
    };
    let Ok(report) = report else {
        return;
    };
    for path in report.reaped_paths {
        let p = PathBuf::from(&path);
        if p.starts_with(&runtime.orch.worktrees_dir) && p.is_dir() {
            let _ = fs::remove_dir_all(&p);
        }
    }
}

/// Acquires a kernel worktree lease for `worktree_path`.
pub fn acquire_lease_public(runtime: &DaemonRuntime, worktree_path: &str) {
    acquire_lease(runtime, worktree_path);
}

fn acquire_lease(runtime: &DaemonRuntime, worktree_path: &str) {
    let mut lease_id = [0u8; 16];
    lease_id.copy_from_slice(uuid::Uuid::now_v7().as_bytes());
    if lease_id == [0u8; 16] {
        lease_id[0] = 1;
    }
    let now_ns = SystemClock.now_ns();
    if let Ok(db) = runtime.kernel_db.lock() {
        let _ = db.acquire_worktree_lease(lease_id, std::process::id(), 1, worktree_path, now_ns);
    }
}

impl DaemonRuntime {
    /// Returns `true` when `session_id` already has a live `CUJ 1` turn.
    pub fn cuj1_turn_in_flight(&self, session_id: &str) -> bool {
        state()
            .lock()
            .ok()
            .is_some_and(|g| g.in_flight.contains(session_id))
    }

    /// Records a mid-run steer and writes the steer file for `srx-agent`.
    pub fn cuj1_push_steer(&self, session_id: &str, text: &str) -> Result<(), DaemonError> {
        let bounded: String = text.chars().take(MAX_STEER_BYTES).collect();
        {
            let mut guard = state()
                .lock()
                .map_err(|_| DaemonError::Store("cuj1 state lock poisoned".to_owned()))?;
            guard
                .steers
                .entry(session_id.to_owned())
                .or_default()
                .push(bounded.clone());
        }
        let dir = cuj1_dir(&self.config.state_dir, session_id);
        write_flag(&dir.join("steer.txt"), &bounded)?;
        Ok(())
    }

    /// Marks a session turn as cancelled so `srx-agent` and quick-check can stop.
    pub fn cuj1_request_cancel(&self, session_id: &str) -> Result<(), DaemonError> {
        let dir = cuj1_dir(&self.config.state_dir, session_id);
        write_flag(&dir.join("cancel"), "1")?;
        write_flag(&dir.join("skip-verify"), "1")?;
        Ok(())
    }

    /// Runs the live `CUJ 1` turn: isolate, infer, verify, restore, apply.
    pub fn cuj1_run_live_turn(
        &self,
        session_id: &str,
        prompt: &str,
        model_id: &str,
    ) -> Result<String, DaemonError> {
        {
            let mut guard = state()
                .lock()
                .map_err(|_| DaemonError::Store("cuj1 state lock poisoned".to_owned()))?;
            guard.in_flight.insert(session_id.to_owned());
        }
        let result = self.cuj1_run_live_turn_inner(session_id, prompt, model_id);
        if let Ok(mut guard) = state().lock() {
            guard.in_flight.remove(session_id);
            guard.steers.remove(session_id);
        }
        result
    }

    fn cuj1_run_live_turn_inner(
        &self,
        session_id: &str,
        prompt: &str,
        model_id: &str,
    ) -> Result<String, DaemonError> {
        let dir = cuj1_dir(&self.config.state_dir, session_id);
        fs::create_dir_all(&dir).map_err(|e| DaemonError::Io(e.to_string()))?;
        let _ = fs::remove_file(dir.join("steer.txt"));
        let _ = fs::remove_file(dir.join("cancel"));
        let _ = fs::remove_file(dir.join("skip-verify"));

        let Some(agent_bin) = locate_helper("srx-agent") else {
            return Ok(
                "srx-agent helper is missing. Rebuild the 21-crate CUJ 1 core and retry."
                    .to_owned(),
            );
        };
        let airgap = env_flag_truthy("SRX_AIRGAP");
        let offline_mode = saved_mode_is_offline(&self.config.state_dir) || airgap;
        let mut cloud_proxy = None;
        let (host, port, protocol) = if let Some(endpoint) = llm_endpoint() {
            endpoint
        } else if !offline_mode {
            if let Some(cred) = read_vault_credential(&self.config.state_dir) {
                match spawn_cloud_proxy(&self.config.state_dir, &cred) {
                    Ok(guard) => {
                        let endpoint = ("127.0.0.1".to_owned(), guard.port, guard.protocol.clone());
                        cloud_proxy = Some(guard);
                        endpoint
                    }
                    Err(err) => {
                        return Ok(format!("Cloud API proxy failed to start: {err}"));
                    }
                }
            } else {
                return Ok(empty_laptop_guidance());
            }
        } else {
            return Ok(empty_laptop_guidance());
        };

        let workspace = &self.config.workspace_root;
        let mut run_root = workspace.clone();
        let mut isolated = false;
        if workspace.join(".git").exists() {
            let nonce = uuid::Uuid::now_v7().simple().to_string();
            let slug = format!("cuj1-{}", &nonce[..12.min(nonce.len())]);
            if self
                .orch
                .worktree_create(&WorktreeCreateReq {
                    slug: slug.clone(),
                    branch: Some(format!("task/{slug}")),
                    base_ref: Some("HEAD".to_owned()),
                    cow_seed: true,
                })
                .is_ok()
            {
                let wt = self.orch.worktrees_dir.join(&slug);
                acquire_lease(self, &wt.to_string_lossy());
                run_root = wt;
                isolated = true;
            }
        }

        let steer_path = dir.join("steer.txt");
        let cancel_path = dir.join("cancel");
        let mut args = vec![
            "run".to_owned(),
            "--workspace".to_owned(),
            run_root.to_string_lossy().into_owned(),
            "--host".to_owned(),
            host,
            "--port".to_owned(),
            port.to_string(),
            "--model".to_owned(),
            model_id.to_owned(),
            "--prompt".to_owned(),
            prompt.to_owned(),
            "--protocol".to_owned(),
            protocol,
            "--json".to_owned(),
            "--steer-file".to_owned(),
            steer_path.to_string_lossy().into_owned(),
            "--cancel-file".to_owned(),
            cancel_path.to_string_lossy().into_owned(),
        ];
        let mut stdin_bytes = None;
        if let Some(proxy) = cloud_proxy.as_ref() {
            args.push("--upstream-host".to_owned());
            args.push(proxy.upstream_host.clone());
            args.push("--receipt-stdin".to_owned());
            stdin_bytes = Some(proxy.receipt_seed_hex.as_bytes().to_vec());
        }
        let stdout = match crate::run_worker_json(
            &agent_bin,
            &args,
            stdin_bytes.as_deref(),
            AGENT_TIMEOUT,
        ) {
            Ok(bytes) => bytes,
            Err(err) => {
                return Ok(format!("Live agent turn failed: {err}"));
            }
        };
        drop(cloud_proxy);
        let parsed: AgentRunJson = serde_json::from_slice(&stdout).unwrap_or(AgentRunJson {
            final_text: String::from_utf8_lossy(&stdout).into_owned(),
        });
        let mut assistant = parsed.final_text;
        if assistant.trim().is_empty() {
            assistant = "The agent turn finished with empty text.".to_owned();
        }

        if isolated {
            let _ = git_output(&run_root, &["add", "-A"]);
            let diff = git_output(&run_root, &["diff", "--cached", "--"]).unwrap_or_default();
            if !diff.trim().is_empty() {
                let skip = dir.join("skip-verify").is_file();
                if !skip {
                    match self.cuj1_verify_worktree(&run_root, &diff, &dir) {
                        Ok(note) => {
                            assistant.push('\n');
                            assistant.push_str(&note);
                        }
                        Err(reason) => {
                            assistant.push('\n');
                            assistant
                                .push_str(&format!("Quick Check failed. Apply skipped. {reason}"));
                            return Ok(assistant);
                        }
                    }
                } else {
                    assistant.push('\n');
                    assistant.push_str("Quick Check skipped.");
                }
                self.cuj1_save_restore_point(session_id, &diff)?;
                if let Err(reason) = apply_diff(workspace, &diff) {
                    assistant.push('\n');
                    assistant.push_str(&format!("Restore Point saved. Apply failed: {reason}"));
                } else {
                    assistant.push('\n');
                    assistant.push_str("Restore Point saved. Patch applied.");
                }
            }
        }
        Ok(assistant)
    }

    fn cuj1_verify_worktree(
        &self,
        worktree: &Path,
        diff: &str,
        dir: &Path,
    ) -> Result<String, String> {
        let diff_path = dir.join("patch.diff");
        fs::write(&diff_path, diff).map_err(|e| e.to_string())?;
        let Some(verify_bin) = locate_helper("srx-verify") else {
            return Err("srx-verify helper is missing".to_owned());
        };
        let args = vec![
            "quick-check".to_owned(),
            "--workspace".to_owned(),
            worktree.to_string_lossy().into_owned(),
            "--diff".to_owned(),
            diff_path.to_string_lossy().into_owned(),
            "--json".to_owned(),
        ];
        match crate::run_worker_json(&verify_bin, &args, None, VERIFY_TIMEOUT) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                Ok(format!("Quick Check passed. {text}"))
            }
            Err(err) => Err(err.to_string()),
        }
    }

    fn cuj1_save_restore_point(&self, session_id: &str, diff: &str) -> Result<(), DaemonError> {
        let dir = self.config.state_dir.join("restore-points");
        fs::create_dir_all(&dir).map_err(|e| DaemonError::Io(e.to_string()))?;
        let head = git_output(&self.config.workspace_root, &["rev-parse", "HEAD"])
            .unwrap_or_else(|| "unknown".to_owned());
        let now_ns = SystemClock.now_ns();
        let body = serde_json::json!({
            "schema": "sharbh.restore-point/v1",
            "session_id": session_id,
            "head": head.trim(),
            "created_ns": now_ns,
        })
        .to_string();
        write_flag(&dir.join(format!("{session_id}-{now_ns}.json")), &body)?;
        write_flag(&dir.join(format!("{session_id}-{now_ns}.diff")), diff)?;
        Ok(())
    }
}

fn apply_diff(workspace: &Path, diff: &str) -> Result<(), String> {
    let mut child = Command::new("git")
        .args(["apply", "--whitespace=nowarn", "-"])
        .current_dir(workspace)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(diff.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{empty_laptop_guidance, read_vault_credential, saved_mode_is_offline};
    use std::fs;

    #[test]
    fn empty_laptop_guidance_names_cloud_and_offline_next_steps() {
        let text = empty_laptop_guidance();
        assert!(text.contains("srx auth login"));
        assert!(text.contains("srx models pull"));
    }

    #[test]
    fn vault_and_mode_helpers_fail_closed_on_missing_files() {
        let dir = std::env::temp_dir().join(format!("srxd-cuj1-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(&dir).ok();
        assert!(!saved_mode_is_offline(&dir));
        assert!(read_vault_credential(&dir).is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
