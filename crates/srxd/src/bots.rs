//! Lazy per-profile `srx-proxy` pool, zero-RSS routine worker parking, and bot-to-webview
//! Cedar mediation (`design/bots.md` Phase 1, keeping `K-INV-15` intact).

use crate::DaemonError;
use srx_policy::{
    BotProfilePolicyContext, CedarPolicyEngine, PolicyDecision, PolicyRequest, PolicyVerdict,
};
use srx_store::validate_profile_slug;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};

/// Maximum concurrent lazy proxy sessions per profile.
pub const MAX_PROXY_SESSIONS_PER_PROFILE: usize = 16;
/// Maximum concurrent lazy proxy sessions across one host.
pub const MAX_PROXY_SESSIONS_PER_HOST: usize = 128;
/// Default idle TTL before reaping an idle per-profile `srx-proxy` process (`60 s`).
pub const BOT_PROXY_IDLE_TTL_NS: i64 = 60 * 1_000_000_000;
/// Maximum `--broker-stdin-json` payload size accepted for per-profile `srx-proxy` (`64 KiB`).
pub const MAX_BROKER_STDIN_JSON_BYTES: usize = 64 * 1024;
/// Baseline estimated RSS attributed to a spawned per-profile `srx-proxy` handle (`16 MiB`).
const DEFAULT_PROXY_ESTIMATED_RSS_BYTES: u64 = 16 * 1024 * 1024;

struct ManagedProxyHandle {
    child: Option<Child>,
    last_activity_ns: i64,
    estimated_rss_bytes: u64,
}

impl ManagedProxyHandle {
    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.estimated_rss_bytes = 0;
    }
}

impl Drop for ManagedProxyHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Manages lazy per-profile `srx-proxy --broker-stdin-json` worker handles, reaping idle ones to `0 B` RSS.
#[derive(Default)]
pub struct LazyProfileProxyPool {
    handles: BTreeMap<(String, String), ManagedProxyHandle>,
}

impl LazyProfileProxyPool {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an active proxy handle (or placeholder in tests) under `(profile_slug, slot_id)`.
    pub fn register_session(
        &mut self,
        profile_slug: &str,
        slot_id: &str,
        child: Option<Child>,
        estimated_rss_bytes: u64,
        now_ns: i64,
    ) -> Result<(), DaemonError> {
        let slug = validate_profile_slug(profile_slug)
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        if slot_id.trim().is_empty() || slot_id.len() > 128 {
            return Err(DaemonError::BadRequest(
                "proxy slot_id must be 1..=128 bytes".to_owned(),
            ));
        }
        let key = (slug.clone(), slot_id.to_owned());
        if !self.handles.contains_key(&key) {
            if self.handles.len() >= MAX_PROXY_SESSIONS_PER_HOST {
                return Err(DaemonError::Policy(format!(
                    "host proxy session cap ({MAX_PROXY_SESSIONS_PER_HOST}) reached"
                )));
            }
            let prof_count = self.handles.keys().filter(|(p, _)| p == &slug).count();
            if prof_count >= MAX_PROXY_SESSIONS_PER_PROFILE {
                return Err(DaemonError::Policy(format!(
                    "profile proxy session cap ({MAX_PROXY_SESSIONS_PER_PROFILE}) reached"
                )));
            }
        }
        self.handles.insert(
            key,
            ManagedProxyHandle {
                child,
                last_activity_ns: now_ns,
                estimated_rss_bytes,
            },
        );
        Ok(())
    }

    /// Spawns a confined per-profile `srx-proxy --broker-stdin-json` child using `env_clear()`.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_proxy_stdin_json(
        &mut self,
        proxy_bin: &Path,
        receipt_pubkey_hex: &str,
        config_json_path: &Path,
        profile_slug: &str,
        slot_id: &str,
        broker_stdin_json: &[u8],
        now_ns: i64,
    ) -> Result<u32, DaemonError> {
        let slug = validate_profile_slug(profile_slug)
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        if slot_id.trim().is_empty() || slot_id.len() > 128 {
            return Err(DaemonError::BadRequest(
                "proxy slot_id must be 1..=128 bytes".to_owned(),
            ));
        }
        if broker_stdin_json.len() > MAX_BROKER_STDIN_JSON_BYTES {
            return Err(DaemonError::BadRequest(format!(
                "--broker-stdin-json exceeds {MAX_BROKER_STDIN_JSON_BYTES} byte limit"
            )));
        }
        if receipt_pubkey_hex.len() != 64
            || !receipt_pubkey_hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(DaemonError::BadRequest(
                "receipt_pubkey_hex must be 64 ASCII hex characters".to_owned(),
            ));
        }
        for (path, label) in [
            (proxy_bin, "proxy_bin"),
            (config_json_path, "config_json_path"),
        ] {
            if path.as_os_str().is_empty() {
                return Err(DaemonError::BadRequest(format!(
                    "{label} must not be empty"
                )));
            }
            let meta = std::fs::symlink_metadata(path)
                .map_err(|e| DaemonError::Io(format!("{label} stat failed: {e}")))?;
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(DaemonError::BadRequest(format!(
                    "{label} must be a regular non-symlink file"
                )));
            }
        }
        let key = (slug.clone(), slot_id.to_owned());
        if !self.handles.contains_key(&key) {
            if self.handles.len() >= MAX_PROXY_SESSIONS_PER_HOST {
                return Err(DaemonError::Policy(format!(
                    "host proxy session cap ({MAX_PROXY_SESSIONS_PER_HOST}) reached"
                )));
            }
            let prof_count = self.handles.keys().filter(|(p, _)| p == &slug).count();
            if prof_count >= MAX_PROXY_SESSIONS_PER_PROFILE {
                return Err(DaemonError::Policy(format!(
                    "profile proxy session cap ({MAX_PROXY_SESSIONS_PER_PROFILE}) reached"
                )));
            }
        }
        let mut child = Command::new(proxy_bin)
            .env_clear()
            .args(["--receipt-pubkey-hex", receipt_pubkey_hex, "--config-json"])
            .arg(config_json_path)
            .arg("--broker-stdin-json")
            .args(srx_sys::parent_pid_args())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| DaemonError::Io(format!("failed to spawn srx-proxy: {e}")))?;
        if let Some(mut stdin) = child.stdin.take()
            && let Err(e) = stdin.write_all(broker_stdin_json)
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err(DaemonError::Io(format!(
                "failed to write --broker-stdin-json payload: {e}"
            )));
        }
        let pid = child.id();
        self.handles.insert(
            key,
            ManagedProxyHandle {
                child: Some(child),
                last_activity_ns: now_ns,
                estimated_rss_bytes: DEFAULT_PROXY_ESTIMATED_RSS_BYTES,
            },
        );
        Ok(pid)
    }

    /// Refreshes the last-activity timestamp for a running profile proxy session.
    pub fn touch(&mut self, profile_slug: &str, slot_id: &str, now_ns: i64) {
        if let Some(entry) = self
            .handles
            .get_mut(&(profile_slug.to_owned(), slot_id.to_owned()))
        {
            entry.last_activity_ns = now_ns;
        }
    }

    /// Terminates and removes every proxy session idle for at least `idle_ttl_ns`.
    pub fn reap_idle(&mut self, now_ns: i64, idle_ttl_ns: i64) -> usize {
        let expired_keys: Vec<(String, String)> = self
            .handles
            .iter()
            .filter(|(_, h)| now_ns.saturating_sub(h.last_activity_ns) >= idle_ttl_ns)
            .map(|(k, _)| k.clone())
            .collect();
        let count = expired_keys.len();
        for key in expired_keys {
            if let Some(mut handle) = self.handles.remove(&key) {
                handle.stop();
            }
        }
        count
    }

    /// Terminates all active proxy sessions and drops pool RSS to `0 B`.
    pub fn stop_all(&mut self) {
        for (_, mut handle) in std::mem::take(&mut self.handles) {
            handle.stop();
        }
    }

    /// Returns the number of live per-profile proxy handles.
    pub fn active_handles(&self) -> usize {
        self.handles.len()
    }

    /// Returns total estimated RSS bytes held by active proxy handles (`0` when idle).
    pub fn estimated_rss_bytes(&self) -> u64 {
        self.handles.values().map(|h| h.estimated_rss_bytes).sum()
    }
}

struct ActiveRoutineWorker {
    child: Option<Child>,
    estimated_rss_bytes: u64,
}

impl ActiveRoutineWorker {
    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.estimated_rss_bytes = 0;
    }
}

impl Drop for ActiveRoutineWorker {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Tracks active routine workers and exits paused workers to `0 B` RSS on `RequireApproval`.
#[derive(Default)]
pub struct RoutineWorkerPool {
    workers: BTreeMap<(String, [u8; 16]), ActiveRoutineWorker>,
}

impl RoutineWorkerPool {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an active routine worker under `(profile_slug, run_id)`.
    pub fn register_worker(
        &mut self,
        profile_slug: &str,
        run_id: [u8; 16],
        child: Option<Child>,
        estimated_rss_bytes: u64,
    ) -> Result<(), DaemonError> {
        let slug = validate_profile_slug(profile_slug)
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        self.workers.insert(
            (slug, run_id),
            ActiveRoutineWorker {
                child,
                estimated_rss_bytes,
            },
        );
        Ok(())
    }

    /// Stops and removes a paused routine worker on `RequireApproval` so it occupies `0 B` RSS.
    pub fn park_on_require_approval(&mut self, profile_slug: &str, run_id: [u8; 16]) -> bool {
        if let Some(mut worker) = self.workers.remove(&(profile_slug.to_owned(), run_id)) {
            worker.stop();
            true
        } else {
            false
        }
    }

    /// Stops all active routine workers on daemon shutdown.
    pub fn stop_all(&mut self) {
        for (_, mut worker) in std::mem::take(&mut self.workers) {
            worker.stop();
        }
    }

    pub fn active_workers(&self) -> usize {
        self.workers.len()
    }

    pub fn estimated_rss_bytes(&self) -> u64 {
        self.workers.values().map(|w| w.estimated_rss_bytes).sum()
    }
}

/// Mediates bot-initiated `srx-webview` UDS IPC calls through Cedar `inv-17a`/`inv-17b`.
pub fn mediate_bot_webview_action(
    policy: &CedarPolicyEngine,
    request: &PolicyRequest,
    bot_profile: &BotProfilePolicyContext,
    now_ns: i64,
) -> Result<PolicyDecision, DaemonError> {
    let decision = policy
        .evaluate_with_bot_profile_attrs(request, bot_profile, now_ns)
        .map_err(|e| DaemonError::Policy(e.to_string()))?;
    if !matches!(decision.verdict, PolicyVerdict::Permit) {
        return Err(DaemonError::Policy(decision.deny_reason.unwrap_or_else(
            || format!("Cedar verdict {:?}", decision.verdict),
        )));
    }
    Ok(decision)
}

impl crate::DaemonRuntime {
    /// Spawns a confined per-profile `srx-proxy --broker-stdin-json` worker under `bot_proxies`.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_bot_profile_proxy(
        &self,
        proxy_bin: &Path,
        receipt_pubkey_hex: &str,
        config_json_path: &Path,
        profile_slug: &str,
        slot_id: &str,
        broker_stdin_json: &[u8],
        now_ns: i64,
    ) -> Result<u32, DaemonError> {
        let mut pool = self
            .bot_proxies
            .lock()
            .map_err(|_| DaemonError::Io("bot_proxies lock poisoned".to_owned()))?;
        pool.spawn_proxy_stdin_json(
            proxy_bin,
            receipt_pubkey_hex,
            config_json_path,
            profile_slug,
            slot_id,
            broker_stdin_json,
            now_ns,
        )
    }

    /// Registers a managed proxy handle under `(profile_slug, slot_id)`.
    pub fn register_bot_proxy_handle(
        &self,
        profile_slug: &str,
        slot_id: &str,
        child: Option<Child>,
        estimated_rss_bytes: u64,
        now_ns: i64,
    ) -> Result<(), DaemonError> {
        let mut pool = self
            .bot_proxies
            .lock()
            .map_err(|_| DaemonError::Io("bot_proxies lock poisoned".to_owned()))?;
        pool.register_session(profile_slug, slot_id, child, estimated_rss_bytes, now_ns)
    }

    /// Reaps every idle bot proxy handle older than `idle_ttl_ns` to `0 B` RSS.
    pub fn reap_idle_bot_proxies(&self, now_ns: i64, idle_ttl_ns: i64) -> usize {
        self.bot_proxies
            .lock()
            .map(|mut pool| pool.reap_idle(now_ns, idle_ttl_ns))
            .unwrap_or(0)
    }

    /// Returns the active bot proxy handle count.
    pub fn bot_proxy_active_count(&self) -> usize {
        self.bot_proxies
            .lock()
            .map(|pool| pool.active_handles())
            .unwrap_or(0)
    }

    /// Returns total estimated RSS bytes held by active bot proxy handles.
    pub fn bot_proxy_estimated_rss_bytes(&self) -> u64 {
        self.bot_proxies
            .lock()
            .map(|pool| pool.estimated_rss_bytes())
            .unwrap_or(0)
    }

    /// Registers an active routine worker under `(profile_slug, run_id)`.
    pub fn register_routine_worker(
        &self,
        profile_slug: &str,
        run_id: [u8; 16],
        child: Option<Child>,
        estimated_rss_bytes: u64,
    ) -> Result<(), DaemonError> {
        let mut pool = self
            .routine_workers
            .lock()
            .map_err(|_| DaemonError::Io("routine_workers lock poisoned".to_owned()))?;
        pool.register_worker(profile_slug, run_id, child, estimated_rss_bytes)
    }

    /// Stops and removes a paused or completed routine worker so it occupies `0 B` RSS.
    pub fn park_routine_worker(&self, profile_slug: &str, run_id: [u8; 16]) -> bool {
        self.routine_workers
            .lock()
            .map(|mut pool| pool.park_on_require_approval(profile_slug, run_id))
            .unwrap_or(false)
    }

    /// Returns the active routine worker count.
    pub fn routine_worker_active_count(&self) -> usize {
        self.routine_workers
            .lock()
            .map(|pool| pool.active_workers())
            .unwrap_or(0)
    }

    /// Returns total estimated RSS bytes held by active routine workers.
    pub fn routine_worker_estimated_rss_bytes(&self) -> u64 {
        self.routine_workers
            .lock()
            .map(|pool| pool.estimated_rss_bytes())
            .unwrap_or(0)
    }

    /// Mediates a bot-initiated `srx-webview` IPC action through the daemon's active Cedar engine.
    pub fn mediate_bot_webview_rpc(
        &self,
        request: &PolicyRequest,
        bot_profile: &BotProfilePolicyContext,
        now_ns: i64,
    ) -> Result<PolicyDecision, DaemonError> {
        let policy = self
            .policy
            .read()
            .map_err(|_| DaemonError::Io("policy lock poisoned".to_owned()))?;
        mediate_bot_webview_action(&policy, request, bot_profile, now_ns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_policy::{
        ActionRisk, AgentMode, AutonomyMode, EgressTier, PolicyContext, SandboxTier, SessionId,
        SurfaceKind, TrustRank,
    };

    #[test]
    fn lazy_proxy_pool_enforces_caps_and_reaps_idle_to_zero_rss() {
        let mut pool = LazyProfileProxyPool::new();
        for i in 0..MAX_PROXY_SESSIONS_PER_PROFILE {
            pool.register_session("client-a", &format!("slot-{i}"), None, 4096, 1_000)
                .unwrap_or_else(|e| panic!("register slot-{i}: {e}"));
        }
        assert!(matches!(
            pool.register_session("client-a", "slot-overflow", None, 4096, 1_000),
            Err(DaemonError::Policy(_))
        ));
        assert_eq!(pool.active_handles(), MAX_PROXY_SESSIONS_PER_PROFILE);
        assert!(pool.estimated_rss_bytes() > 0);

        // Before idle TTL nothing is reaped.
        assert_eq!(
            pool.reap_idle(1_000 + BOT_PROXY_IDLE_TTL_NS - 1, BOT_PROXY_IDLE_TTL_NS),
            0
        );
        // After idle TTL all handles drop to 0 B RSS.
        assert_eq!(
            pool.reap_idle(1_000 + BOT_PROXY_IDLE_TTL_NS, BOT_PROXY_IDLE_TTL_NS),
            MAX_PROXY_SESSIONS_PER_PROFILE
        );
        assert_eq!(pool.active_handles(), 0);
        assert_eq!(pool.estimated_rss_bytes(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn proxy_spawn_binds_the_worker_to_this_process() -> Result<(), Box<dyn std::error::Error>> {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("srxd-bot-ppid-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir)?;
        let bin = dir.join("fake-proxy");
        let args_file = dir.join("fake-proxy.args");
        std::fs::write(
            &bin,
            "#!/bin/sh\necho \"$@\" > \"$0.tmp\" && mv \"$0.tmp\" \"$0.args\"\nexec cat >/dev/null\n",
        )?;
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700))?;
        let config = dir.join("config.json");
        std::fs::write(&config, "{}")?;

        let mut pool = LazyProfileProxyPool::new();
        pool.spawn_proxy_stdin_json(
            &bin,
            &"a".repeat(64),
            &config,
            "client-a",
            "slot-0",
            b"{}",
            1_000,
        )?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !args_file.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let args = std::fs::read_to_string(&args_file)?;
        pool.stop_all();
        std::fs::remove_dir_all(&dir)?;
        assert!(
            args.contains(&format!("--parent-pid {}", std::process::id())),
            "srx-proxy args lack the parent watch: {args}"
        );
        Ok(())
    }

    #[test]
    fn routine_worker_parks_to_zero_rss_on_require_approval() {
        let mut pool = RoutineWorkerPool::new();
        pool.register_worker("client-a", [0x11; 16], None, 8192)
            .unwrap_or_else(|e| panic!("register worker: {e}"));
        assert_eq!(pool.active_workers(), 1);
        assert_eq!(pool.estimated_rss_bytes(), 8192);
        assert!(pool.park_on_require_approval("client-a", [0x11; 16]));
        assert_eq!(pool.active_workers(), 0);
        assert_eq!(pool.estimated_rss_bytes(), 0);
    }

    #[test]
    fn mediate_bot_webview_action_denies_cross_profile_without_receipt() {
        let policy = CedarPolicyEngine::new([0x31; 32]).unwrap_or_else(|e| panic!("cedar: {e}"));
        let req = PolicyRequest {
            principal_type: "Agent".to_owned(),
            principal_id: "bot-a".to_owned(),
            action: "InvokeTool".to_owned(),
            resource_type: "Tool".to_owned(),
            resource_id: "webview.submit".to_owned(),
            context: PolicyContext {
                session_id: SessionId([0x41; 16]),
                autonomy_mode: AutonomyMode::SupervisedWave,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: EgressTier::AirgapLocal,
                agent_mode: AgentMode::Build,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                source_trust_rank: TrustRank::ToolOutput,
                action_risk: ActionRisk::ReadOnly,
                target_is_pinned_llm_provider: false,
                has_verified_tier3_override: false,
                human_approved: true,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                pinned_allowlist_match: false,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: SurfaceKind::Cli,
                peer_role: "owner".to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                declassification: None,
                expected_source_digest: None,
            },
        };
        let cross = BotProfilePolicyContext {
            active_profile_slug: Some("client-a".to_owned()),
            target_profile_slug: Some("personal".to_owned()),
            has_transfer_receipt: false,
        };
        assert!(matches!(
            mediate_bot_webview_action(&policy, &req, &cross, 100),
            Err(DaemonError::Policy(_))
        ));
        let same = BotProfilePolicyContext {
            target_profile_slug: Some("client-a".to_owned()),
            ..cross
        };
        assert!(mediate_bot_webview_action(&policy, &req, &same, 100).is_ok());
    }
}
