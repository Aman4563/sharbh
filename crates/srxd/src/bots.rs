//! Lazy per-profile `srx-proxy` pool, zero-RSS routine worker parking, and bot-to-webview
//! Cedar mediation (`design/bots.md` Phase 1, keeping `K-INV-15` intact).

use crate::DaemonError;
use srx_policy::{
    BotProfilePolicyContext, CedarPolicyEngine, PolicyDecision, PolicyRequest, PolicyVerdict,
};
use srx_store::validate_profile_slug;
use std::collections::BTreeMap;
use std::process::Child;

/// Maximum concurrent lazy proxy sessions per profile.
pub const MAX_PROXY_SESSIONS_PER_PROFILE: usize = 16;
/// Maximum concurrent lazy proxy sessions across one host.
pub const MAX_PROXY_SESSIONS_PER_HOST: usize = 128;
/// Default idle TTL before reaping an idle per-profile `srx-proxy` process (`60 s`).
pub const BOT_PROXY_IDLE_TTL_NS: i64 = 60 * 1_000_000_000;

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
