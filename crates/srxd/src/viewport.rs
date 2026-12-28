//! Split-tier interactive browser viewport daemon RPC handlers (`0x0DA0..=0x0DA5`, `ADR-0037`).
//!
//! Keeps zero `L0 -> L4` dependency (`srxd` uses only `srx-proto`, `srx-policy`, `srx-kernel`,
//! and `srx-store`).

use crate::{DaemonError, DaemonRuntime};
use srx_kernel::{AuditCategory, AuditOutboxEntry, OutboxSeq};
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, BrowserTakeoverPolicyContext, EgressTier, PolicyContext,
    PolicyRequest, PolicyVerdict, SandboxTier, TrustRank,
};
use srx_proto::{
    MAX_VIEWPORT_INPUT_PAYLOAD_BYTES, SessionId, SurfaceKind, ViewportFramePullReq,
    ViewportFramePullResp, ViewportInputSendReq, ViewportInputSendResp, ViewportSessionCloseReq,
    ViewportSessionCloseResp, ViewportSessionDto, ViewportSessionOpenReq, ViewportTakeoverReq,
    ViewportTakeoverResumeReq, ViewportTakeoverStateDto, ViewportTierDto,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;

/// Maximum concurrent Tier A Chromium sessions per host (`ADR-0037`).
pub const MAX_TIER_A_SESSIONS: usize = 2;
/// Maximum concurrent Tier B `Mandrh` microVM sessions per host (`ADR-0037`).
pub const MAX_TIER_B_SESSIONS: usize = 2;
/// TTL for an unanswered `HumanTakeoverRequested` transition (`300 s`).
pub const TAKEOVER_REQUEST_TTL_NS: i64 = 300 * 1_000_000_000;
/// Idle reap timeout for interactive viewport sessions (`120 s`).
pub const VIEWPORT_IDLE_REAP_NS: i64 = 120 * 1_000_000_000;
/// Maximum viewport width or height (`4096`).
pub const MAX_VIEWPORT_DIM: u32 = 4096;

const BLOCKED_VAULT_HOSTS: &[&str] = &[
    "1password.com",
    "bitwarden.com",
    "lastpass.com",
    "dashlane.com",
    "keepersecurity.com",
    "nordpass.com",
    "proton.me",
];

fn now_ns() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

fn validate_session_id(raw: &str) -> Result<String, DaemonError> {
    if raw.is_empty()
        || raw.len() > 64
        || !raw
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    {
        return Err(DaemonError::BadRequest(
            "viewport session_id must be 1..=64 ASCII [a-z0-9_-] bytes".to_owned(),
        ));
    }
    Ok(raw.to_owned())
}

fn normalize_origin_and_check_vault(url: &str) -> Result<String, DaemonError> {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.len() > 2048
        || trimmed
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
    {
        return Err(DaemonError::BadRequest(
            "viewport URL is empty, oversized, or contains control/BiDi chars".to_owned(),
        ));
    }
    let (scheme, rest) = if let Some(r) = trimmed.strip_prefix("https://") {
        ("https", r)
    } else if let Some(r) = trimmed.strip_prefix("http://") {
        ("http", r)
    } else {
        return Err(DaemonError::BadRequest(
            "viewport URL must use http:// or https://".to_owned(),
        ));
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err(DaemonError::BadRequest(
            "viewport URL authority is empty or contains userinfo".to_owned(),
        ));
    }
    let host_only = authority
        .split(':')
        .next()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if host_only.is_empty() {
        return Err(DaemonError::BadRequest(
            "viewport URL host is empty".to_owned(),
        ));
    }
    for blocked in BLOCKED_VAULT_HOSTS {
        if host_only == *blocked || host_only.ends_with(&format!(".{blocked}")) {
            return Err(DaemonError::Policy(format!(
                "vault domain '{host_only}' blocked in browser viewport"
            )));
        }
    }
    Ok(format!("{scheme}://{authority}").to_ascii_lowercase())
}

#[derive(Clone, Debug)]
struct ViewportSessionEntry {
    dto: ViewportSessionDto,
    last_activity_ns: i64,
}

/// Daemon-side registry managing Tier A allowlist, `Mandrh` Tier B readiness, and active sessions.
#[derive(Default)]
pub struct ViewportSessionRegistry {
    sessions: BTreeMap<String, ViewportSessionEntry>,
    tier_a_allowlist: BTreeSet<String>,
    mandrh_available: bool,
    mandrh_attested: bool,
}

impl ViewportSessionRegistry {
    pub fn new() -> Self {
        let mut reg = Self::default();
        if let Ok(raw) = std::env::var("SRX_TIER_A_ALLOWLIST") {
            for token in raw.split(',') {
                let trimmed = token.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(norm) = normalize_origin_and_check_vault(trimmed) {
                    reg.tier_a_allowlist.insert(norm);
                }
            }
        }
        reg
    }

    pub fn set_tier_a_allowlist(&mut self, origins: &[&str]) -> Result<(), DaemonError> {
        let mut next = BTreeSet::new();
        for raw in origins {
            next.insert(normalize_origin_and_check_vault(raw)?);
        }
        self.tier_a_allowlist = next;
        Ok(())
    }

    pub fn set_mandrh_tier_b_status(&mut self, available: bool, attested: bool) {
        self.mandrh_available = available;
        self.mandrh_attested = attested;
    }

    fn reap_idle(&mut self, ts: i64) {
        self.sessions.retain(|_, entry| {
            entry.dto.state != ViewportTakeoverStateDto::Closed
                && ts.saturating_sub(entry.last_activity_ns) < VIEWPORT_IDLE_REAP_NS
        });
    }

    fn count_tier(&self, tier: ViewportTierDto) -> usize {
        self.sessions
            .values()
            .filter(|s| s.dto.tier == tier)
            .count()
    }
}

impl DaemonRuntime {
    /// Configures normalized operator-allowlisted origins permitted for `TierA` Chromium `Interop`.
    pub fn configure_browser_tier_a_allowlist(&self, origins: &[&str]) -> Result<(), DaemonError> {
        let mut reg = self
            .viewport_sessions
            .lock()
            .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
        reg.set_tier_a_allowlist(origins)
    }

    /// Updates `Mandrh` `TierB` host availability and attestation status (fails closed by default).
    pub fn configure_browser_mandrh_tier_b(&self, available: bool, attested: bool) {
        if let Ok(mut reg) = self.viewport_sessions.lock() {
            reg.set_mandrh_tier_b_status(available, attested);
        }
    }

    fn enforce_viewport_policy(
        &self,
        tier: ViewportTierDto,
        origin_allowlisted: bool,
        takeover_active: bool,
        actor_role: Option<&str>,
        surface_kind: Option<SurfaceKind>,
        is_mutation: bool,
    ) -> Result<(), DaemonError> {
        let role = actor_role.unwrap_or("Operator");
        let surface = surface_kind.unwrap_or(SurfaceKind::DesktopGui);
        let req = PolicyRequest {
            principal_type: "Peer".to_owned(),
            principal_id: "viewport-caller".to_owned(),
            action: if is_mutation {
                "WriteFile".to_owned()
            } else {
                "ReadFile".to_owned()
            },
            resource_type: "File".to_owned(),
            resource_id: "viewport".to_owned(),
            context: PolicyContext {
                session_id: SessionId([0u8; 16]),
                autonomy_mode: AutonomyMode::SupervisedWave,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: EgressTier::InternetRelay,
                agent_mode: AgentMode::Build,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: TrustRank::OperatorSigned,
                action_risk: if is_mutation {
                    ActionRisk::LocalStateWrite
                } else {
                    ActionRisk::ReadOnly
                },
                human_approved: true,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: false,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: surface,
                peer_role: role.to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };
        let bctx = BrowserTakeoverPolicyContext {
            tier: Some(tier.as_cedar_str().to_owned()),
            origin_allowlisted,
            takeover_active,
        };
        let decision = {
            let guard = self
                .policy
                .read()
                .map_err(|_| DaemonError::Policy("policy lock poisoned".to_owned()))?;
            guard
                .evaluate_with_browser_takeover_attrs(&req, &bctx, now_ns())
                .map_err(|e| DaemonError::Policy(e.to_string()))?
        };
        match decision.verdict {
            PolicyVerdict::Permit => Ok(()),
            PolicyVerdict::Forbid { rule_id } => Err(DaemonError::Policy(format!(
                "viewport policy denied ({rule_id})"
            ))),
            other => Err(DaemonError::Policy(format!(
                "viewport policy did not permit: {other:?}"
            ))),
        }
    }

    fn append_browser_audit(&self, op: &str, session_id: &str, tier: ViewportTierDto) {
        let seq = self.next_audit_seq.fetch_add(1, Ordering::AcqRel);
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(seq),
            event_id: uuid::Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "srxd".to_owned(),
            payload_jcs: serde_json::json!({
                "op": op,
                "session_id": session_id,
                "tier": tier.as_cedar_str(),
            })
            .to_string(),
            created_ns: now_ns(),
        };
        let ext = serde_json::json!({
            "srx_browser_v1": {
                "op": op,
                "session_id": session_id,
                "tier": tier.as_cedar_str(),
            }
        })
        .to_string();
        if let Ok(audit) = self.audit_db.lock() {
            let _ = audit.append_event_with_ext(&entry, &ext);
        }
    }

    pub fn handle_viewport_session_open(
        &self,
        req: &ViewportSessionOpenReq,
    ) -> Result<ViewportSessionDto, DaemonError> {
        let sid = validate_session_id(&req.session_id)?;
        let origin = normalize_origin_and_check_vault(&req.url)?;
        let width = req.width.unwrap_or(1280);
        let height = req.height.unwrap_or(720);
        if width == 0 || height == 0 || width > MAX_VIEWPORT_DIM || height > MAX_VIEWPORT_DIM {
            return Err(DaemonError::BadRequest(format!(
                "viewport {width}x{height} outside 1..={MAX_VIEWPORT_DIM}"
            )));
        }
        let ts = now_ns();
        let (allowlisted, tier, mandrh_ok) = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            reg.reap_idle(ts);
            let allowlisted = reg.tier_a_allowlist.contains(&origin);
            let tier = if allowlisted {
                ViewportTierDto::TierA
            } else {
                ViewportTierDto::TierB
            };
            (
                allowlisted,
                tier,
                reg.mandrh_available && reg.mandrh_attested,
            )
        };
        self.enforce_viewport_policy(
            tier,
            allowlisted,
            false,
            req.actor_role.as_deref(),
            req.surface_kind,
            true,
        )?;
        // Fail closed for Tier B when Mandrh/KVM or attestation is absent (zero silent Tier A downgrade).
        if tier == ViewportTierDto::TierB && !mandrh_ok {
            return Err(DaemonError::Policy(
                "Tier B refused: Mandrh/KVM or attestation unavailable (no silent Tier A downgrade)"
                    .to_owned(),
            ));
        }
        let dto = ViewportSessionDto {
            session_id: sid.clone(),
            tier,
            origin,
            width,
            height,
            frame_seq: 0,
            state: ViewportTakeoverStateDto::AgentActive,
        };
        let prev_entry = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            let cap = match tier {
                ViewportTierDto::TierA => MAX_TIER_A_SESSIONS,
                ViewportTierDto::TierB => MAX_TIER_B_SESSIONS,
                ViewportTierDto::Static => MAX_TIER_A_SESSIONS,
            };
            if !reg.sessions.contains_key(&sid) && reg.count_tier(tier) >= cap {
                return Err(DaemonError::Policy(format!(
                    "{} session cap ({cap}) reached",
                    tier.as_cedar_str()
                )));
            }
            reg.sessions.insert(
                sid.clone(),
                ViewportSessionEntry {
                    dto: dto.clone(),
                    last_activity_ns: ts,
                },
            )
        };
        if tier == ViewportTierDto::TierA {
            let ipc = serde_json::json!({
                "op": "TierAViewportOpen",
                "session_id": sid,
                "url": req.url,
                "width": width,
                "height": height,
            });
            if let Err(err) = self.forward_webview_json(&ipc) {
                if let Ok(mut reg) = self.viewport_sessions.lock() {
                    if let Some(prev) = prev_entry {
                        reg.sessions.insert(sid, prev);
                    } else {
                        reg.sessions.remove(&sid);
                    }
                }
                return Err(err);
            }
        }
        self.append_browser_audit("viewport_open", &sid, tier);
        Ok(dto)
    }

    pub fn handle_viewport_frame_pull(
        &self,
        req: &ViewportFramePullReq,
    ) -> Result<ViewportFramePullResp, DaemonError> {
        let sid = validate_session_id(&req.session_id)?;
        let ts = now_ns();
        let (tier, takeover_active) = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            reg.reap_idle(ts);
            let entry = reg.sessions.get(&sid).ok_or_else(|| {
                DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
            })?;
            (
                entry.dto.tier,
                entry.dto.state == ViewportTakeoverStateDto::HumanTakeoverActive,
            )
        };
        self.enforce_viewport_policy(
            tier,
            tier == ViewportTierDto::TierA,
            takeover_active,
            req.actor_role.as_deref(),
            req.surface_kind,
            false,
        )?;
        let (dirty_rect_count, byte_len) = if tier == ViewportTierDto::TierA {
            let ipc = serde_json::json!({
                "op": "TierAViewportFramePull",
                "session_id": sid,
            });
            match self.forward_webview_json(&ipc)? {
                Some(val) => (
                    val.get("dirty_rect_count")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(0) as usize,
                    val.get("byte_len")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(0),
                ),
                None => (0, 0),
            }
        } else {
            (0, 0)
        };
        let mut reg = self
            .viewport_sessions
            .lock()
            .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
        let entry = reg.sessions.get_mut(&sid).ok_or_else(|| {
            DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
        })?;
        entry.dto.frame_seq = entry.dto.frame_seq.saturating_add(1);
        entry.last_activity_ns = ts;
        Ok(ViewportFramePullResp {
            session: entry.dto.clone(),
            dirty_rect_count,
            byte_len,
        })
    }

    pub fn handle_viewport_input_send(
        &self,
        req: &ViewportInputSendReq,
    ) -> Result<ViewportInputSendResp, DaemonError> {
        let sid = validate_session_id(&req.session_id)?;
        let kind_norm = req.kind.trim().to_ascii_lowercase();
        if !matches!(
            kind_norm.as_str(),
            "click" | "type" | "key" | "scroll" | "pinch"
        ) {
            return Err(DaemonError::BadRequest(format!(
                "unsupported viewport input kind '{}'",
                req.kind
            )));
        }
        if req.payload_json.len() > MAX_VIEWPORT_INPUT_PAYLOAD_BYTES
            || req
                .payload_json
                .chars()
                .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
        {
            return Err(DaemonError::BadRequest(
                "viewport input payload exceeds 4 KiB or contains control/BiDi chars".to_owned(),
            ));
        }
        let ts = now_ns();
        let (tier, takeover_active) = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            reg.reap_idle(ts);
            let entry = reg.sessions.get(&sid).ok_or_else(|| {
                DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
            })?;
            (
                entry.dto.tier,
                entry.dto.state == ViewportTakeoverStateDto::HumanTakeoverActive,
            )
        };
        self.enforce_viewport_policy(
            tier,
            tier == ViewportTierDto::TierA,
            takeover_active,
            req.actor_role.as_deref(),
            req.surface_kind,
            true,
        )?;
        if tier == ViewportTierDto::TierA {
            let ipc = serde_json::json!({
                "op": "TierAViewportInput",
                "session_id": sid,
                "kind": kind_norm,
                "payload_json": req.payload_json,
            });
            let _ = self.forward_webview_json(&ipc)?;
        }
        let mut reg = self
            .viewport_sessions
            .lock()
            .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
        let entry = reg.sessions.get_mut(&sid).ok_or_else(|| {
            DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
        })?;
        entry.last_activity_ns = ts;
        Ok(ViewportInputSendResp {
            session: entry.dto.clone(),
            accepted_kind: kind_norm,
        })
    }

    pub fn handle_viewport_takeover_request(
        &self,
        req: &ViewportTakeoverReq,
    ) -> Result<ViewportSessionDto, DaemonError> {
        let sid = validate_session_id(&req.session_id)?;
        let ts = now_ns();
        let tier = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            reg.reap_idle(ts);
            reg.sessions
                .get(&sid)
                .ok_or_else(|| {
                    DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
                })?
                .dto
                .tier
        };
        self.enforce_viewport_policy(
            tier,
            tier == ViewportTierDto::TierA,
            req.accept,
            req.actor_role.as_deref(),
            req.surface_kind,
            true,
        )?;
        let dto = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            let entry = reg.sessions.get_mut(&sid).ok_or_else(|| {
                DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
            })?;
            if req.accept {
                match entry.dto.state {
                    ViewportTakeoverStateDto::HumanTakeoverRequested { expires_ns, .. } => {
                        if ts > expires_ns {
                            entry.dto.state = ViewportTakeoverStateDto::AgentActive;
                            return Err(DaemonError::Policy(
                                "takeover request expired after 300 s TTL".to_owned(),
                            ));
                        }
                        entry.dto.state = ViewportTakeoverStateDto::HumanTakeoverActive;
                    }
                    _ => {
                        return Err(DaemonError::BadRequest(
                            "no pending HumanTakeoverRequested transition".to_owned(),
                        ));
                    }
                }
            } else {
                if entry.dto.state != ViewportTakeoverStateDto::AgentActive {
                    return Err(DaemonError::BadRequest(
                        "takeover can only be requested from AgentActive".to_owned(),
                    ));
                }
                entry.dto.state = ViewportTakeoverStateDto::HumanTakeoverRequested {
                    requested_ns: ts,
                    expires_ns: ts.saturating_add(TAKEOVER_REQUEST_TTL_NS),
                };
            }
            entry.last_activity_ns = ts;
            entry.dto.clone()
        };
        self.append_browser_audit(
            if req.accept {
                "viewport_takeover_accept"
            } else {
                "viewport_takeover_request"
            },
            &sid,
            tier,
        );
        Ok(dto)
    }

    pub fn handle_viewport_takeover_resume(
        &self,
        req: &ViewportTakeoverResumeReq,
    ) -> Result<ViewportSessionDto, DaemonError> {
        let sid = validate_session_id(&req.session_id)?;
        let ts = now_ns();
        let tier = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            reg.reap_idle(ts);
            reg.sessions
                .get(&sid)
                .ok_or_else(|| {
                    DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
                })?
                .dto
                .tier
        };
        self.enforce_viewport_policy(
            tier,
            tier == ViewportTierDto::TierA,
            false,
            req.actor_role.as_deref(),
            req.surface_kind,
            true,
        )?;
        let dto = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            let entry = reg.sessions.get_mut(&sid).ok_or_else(|| {
                DaemonError::BadRequest(format!("viewport session '{sid}' not found"))
            })?;
            match entry.dto.state {
                ViewportTakeoverStateDto::HumanTakeoverActive
                | ViewportTakeoverStateDto::HumanTakeoverRequested { .. } => {
                    entry.dto.state = ViewportTakeoverStateDto::AgentActive;
                }
                _ => {
                    return Err(DaemonError::BadRequest(
                        "cannot resume agent from current takeover state".to_owned(),
                    ));
                }
            }
            entry.last_activity_ns = ts;
            entry.dto.clone()
        };
        self.append_browser_audit("viewport_takeover_resume", &sid, tier);
        Ok(dto)
    }

    pub fn handle_viewport_session_close(
        &self,
        req: &ViewportSessionCloseReq,
    ) -> Result<ViewportSessionCloseResp, DaemonError> {
        let sid = validate_session_id(&req.session_id)?;
        let removed = {
            let mut reg = self
                .viewport_sessions
                .lock()
                .map_err(|_| DaemonError::Io("viewport_sessions lock poisoned".to_owned()))?;
            reg.sessions.remove(&sid)
        };
        if let Some(entry) = &removed {
            if entry.dto.tier == ViewportTierDto::TierA {
                let ipc = serde_json::json!({
                    "op": "TierAViewportClose",
                    "session_id": sid,
                });
                let _ = self.forward_webview_json(&ipc);
            }
            self.append_browser_audit("viewport_close", &sid, entry.dto.tier);
        }
        Ok(ViewportSessionCloseResp {
            session_id: sid,
            closed: removed.is_some(),
        })
    }
}
