//! Daemon-verified deep-link ingress, rate limits, cold-start buffering, and palette dispatch (`0x00F4..=0x00F6`).

use crate::{DaemonError, DaemonRuntime};
use srx_kernel::{AuditCategory, AuditLedger, AuditOutboxEntry, OutboxSeq};
use srx_policy::{
    DeepLinkEntityAttrs, PolicyContext, PolicyRequest, PolicyVerdict, is_invisible_format,
    validate_relay_authority,
};
use srx_proto::{
    ApprovalDecideReq, DeepLinkDispatchReq, DeepLinkDispatchResp, DeepLinkSource, DeepLinkTarget,
    EgressTier, LinkActionMode, MAX_CLIENT_INLINE_PAGE_BYTES, MAX_DEEP_LINK_RAW_URI_BYTES,
    MAX_PALETTE_QUERY_LIMIT, MAX_PALETTE_SUMMON_QUERY_BYTES, PaletteEntry, PaletteQueryReq,
    PaletteQueryResp, PaletteSummonReq, PaletteSummonResp, PendingApprovalRecord,
};
use srx_sys::{OsClock, SystemClock};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// Minimum inter-arrival spacing between accepted external deep links (`500 ms`).
pub const DEEP_LINK_INTER_ARRIVAL: Duration = Duration::from_millis(500);
/// Maximum exponential burst backoff after repeated deep-link rejections (`16 s`).
pub const DEEP_LINK_MAX_BACKOFF: Duration = Duration::from_secs(16);
/// TTL for a single-flight pending `Confirm` deep-link approval (`60 s`).
pub const DEEP_LINK_APPROVAL_TTL: Duration = Duration::from_secs(60);
/// TTL for the single-slot cold-start `"ui"` event buffer (`15 s`).
pub const UI_COLD_START_BUFFER_TTL: Duration = Duration::from_secs(15);
/// Maximum decoded UTF-8 byte length for `srx://stage/*?q=...` text.
pub const MAX_STAGE_QUERY_BYTES: usize = 1024;
/// Push subscription topic name carrying UI summon and deep-link events.
pub const UI_EVENT_TOPIC: &str = "ui";

/// Parsed server-side classification of an external deep link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDeepLink {
    pub scheme: String,
    pub verb: String,
    pub mode: LinkActionMode,
    pub host: String,
    pub target: DeepLinkTarget,
}

/// Active single-flight `Confirm` deep-link challenge held by `srxd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingDeepLinkApproval {
    pub approval_id: String,
    pub challenge_blake3: [u8; 32],
    pub target: DeepLinkTarget,
    pub source: DeepLinkSource,
    pub uri_digest_hex: String,
    pub created_at: Instant,
}

/// Single-slot cold-start buffer for when zero `"ui"` subscribers are attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferedUiEvent {
    pub payload_json: String,
    pub created_at: Instant,
}

/// Mutable state for bounded `Lane::UiIngress` deep-link and cold-start handling.
#[derive(Debug, Default)]
pub struct UiIngressState {
    last_accepted_at: Option<Instant>,
    next_allowed_at: Option<Instant>,
    rejection_strikes: u32,
    pending_confirm: Option<PendingDeepLinkApproval>,
    cold_start_event: Option<BufferedUiEvent>,
    rate_limit_drops: u64,
}

impl UiIngressState {
    /// Creates an empty ingress state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns total requests dropped by rate limit or backoff.
    pub const fn rate_limit_drops(&self) -> u64 {
        self.rate_limit_drops
    }

    /// Clears expired single-flight approval and cold-start buffer entries at `now`.
    pub fn prune_expired(&mut self, now: Instant) {
        if self
            .pending_confirm
            .as_ref()
            .is_some_and(|p| now.duration_since(p.created_at) >= DEEP_LINK_APPROVAL_TTL)
        {
            self.pending_confirm = None;
        }
        if self
            .cold_start_event
            .as_ref()
            .is_some_and(|e| now.duration_since(e.created_at) >= UI_COLD_START_BUFFER_TTL)
        {
            self.cold_start_event = None;
        }
    }

    /// Enforces `500 ms` inter-arrival spacing and exponential burst backoff.
    pub fn check_rate_limit(&mut self, now: Instant) -> Result<(), &'static str> {
        if let Some(next) = self.next_allowed_at
            && now < next
        {
            self.rate_limit_drops = self.rate_limit_drops.saturating_add(1);
            self.record_rejection(now);
            return Err("deep link rejected by burst backoff");
        }
        if let Some(prev) = self.last_accepted_at
            && now.duration_since(prev) < DEEP_LINK_INTER_ARRIVAL
        {
            self.rate_limit_drops = self.rate_limit_drops.saturating_add(1);
            self.record_rejection(now);
            return Err("deep link inter-arrival below 500 ms");
        }
        Ok(())
    }

    /// Records an accepted link and resets burst backoff strikes.
    pub fn record_accepted(&mut self, now: Instant) {
        self.last_accepted_at = Some(now);
        self.next_allowed_at = None;
        self.rejection_strikes = 0;
    }

    /// Advances exponential backoff (`500 ms * 2^(strikes.min(5))`, capped at `16 s`).
    pub fn record_rejection(&mut self, now: Instant) {
        let exp = self.rejection_strikes.min(5);
        let mult = 1u32 << exp;
        let wait = DEEP_LINK_INTER_ARRIVAL
            .saturating_mul(mult)
            .min(DEEP_LINK_MAX_BACKOFF);
        self.rejection_strikes = self.rejection_strikes.saturating_add(1);
        self.next_allowed_at = Some(now + wait);
    }

    /// Returns true if a non-expired single-flight `Confirm` approval is active.
    pub fn has_active_confirm(&mut self, now: Instant) -> bool {
        self.prune_expired(now);
        self.pending_confirm.is_some()
    }

    /// Stores the active single-flight `Confirm` approval.
    pub fn set_pending_confirm(&mut self, pending: PendingDeepLinkApproval) {
        self.pending_confirm = Some(pending);
    }

    /// Stores at most one cold-start `"ui"` event (`15 s` TTL).
    pub fn buffer_cold_start(&mut self, payload_json: String, now: Instant) {
        self.cold_start_event = Some(BufferedUiEvent {
            payload_json,
            created_at: now,
        });
    }

    /// Drains the cold-start `"ui"` event if still inside its `15 s` TTL.
    pub fn take_cold_start(&mut self, now: Instant) -> Option<String> {
        self.prune_expired(now);
        self.cold_start_event.take().map(|e| e.payload_json)
    }

    /// Returns the active pending approval matching `approval_id`, clearing it if expired.
    pub fn take_matching_confirm(
        &mut self,
        approval_id: &str,
        now: Instant,
    ) -> Result<Option<PendingDeepLinkApproval>, &'static str> {
        if let Some(p) = self.pending_confirm.as_ref()
            && p.approval_id == approval_id
        {
            if now.duration_since(p.created_at) >= DEEP_LINK_APPROVAL_TTL {
                self.pending_confirm = None;
                return Err("deep link approval expired after 60 s TTL");
            }
            return Ok(self.pending_confirm.take());
        }
        self.prune_expired(now);
        Ok(None)
    }

    /// Restores a pending confirm if settlement verification fails before completion.
    pub fn restore_confirm(&mut self, pending: PendingDeepLinkApproval) {
        self.pending_confirm = Some(pending);
    }
}

/// Strict UTF-8 percent-decoder rejecting malformed escapes, control chars, and BiDi format chars.
fn percent_decode_strict(raw: &str, max_bytes: usize) -> Result<String, &'static str> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len().min(max_bytes));
    let mut i = 0usize;
    while i < bytes.len() {
        let b = if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err("malformed percent escape in deep link");
            }
            let hi = (bytes[i + 1] as char)
                .to_digit(16)
                .ok_or("invalid percent escape in deep link")?;
            let lo = (bytes[i + 2] as char)
                .to_digit(16)
                .ok_or("invalid percent escape in deep link")?;
            i += 3;
            ((hi << 4) | lo) as u8
        } else {
            let v = bytes[i];
            i += 1;
            v
        };
        if out.len() >= max_bytes {
            return Err("decoded deep link field exceeds byte cap");
        }
        out.push(b);
    }
    let decoded = String::from_utf8(out).map_err(|_| "invalid UTF-8 in deep link")?;
    if decoded
        .chars()
        .any(|c| c == '\0' || c.is_control() || is_invisible_format(c))
    {
        return Err("deep link contains control or BiDi characters");
    }
    Ok(decoded)
}

fn validate_plain_text(raw: &str, max_bytes: usize) -> Result<(), &'static str> {
    if raw.len() > max_bytes {
        return Err("text exceeds byte cap");
    }
    if raw
        .chars()
        .any(|c| c == '\0' || c.is_control() || is_invisible_format(c))
    {
        return Err("text contains control or BiDi characters");
    }
    Ok(())
}

fn extract_single_query_param<'a>(
    query: &'a str,
    key: &str,
) -> Result<Option<&'a str>, &'static str> {
    if query.is_empty() {
        return Ok(None);
    }
    let mut found: Option<&'a str> = None;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let Some((k, v)) = pair.split_once('=') else {
            return Err("malformed query parameter in deep link");
        };
        if k == key {
            if found.is_some() {
                return Err("duplicate query parameter in deep link");
            }
            found = Some(v);
        }
    }
    Ok(found)
}

/// Parses and classifies an untrusted external URI strictly inside `srxd`.
pub fn parse_and_classify_deep_link(raw_uri: &str) -> Result<ParsedDeepLink, &'static str> {
    if raw_uri.is_empty() {
        return Err("empty deep link URI");
    }
    if raw_uri.len() > MAX_DEEP_LINK_RAW_URI_BYTES {
        return Err("deep link exceeds 2048 B cap");
    }
    if raw_uri
        .chars()
        .any(|c| c == '\0' || c.is_control() || is_invisible_format(c))
    {
        return Err("deep link contains control or BiDi characters");
    }
    if raw_uri.to_ascii_lowercase().starts_with("srx-ref://") {
        return Err("srx-ref:// is restricted to internal in-app jumps");
    }

    if let Some(rest) = raw_uri.strip_prefix("sharbh://v1/") {
        let (verb, query) = match rest.split_once('?') {
            Some((v, q)) => (v, q),
            None => (rest, ""),
        };
        let target = match verb {
            "open-workspace" => {
                let raw_val = extract_single_query_param(query, "path")?
                    .or_else(|| (!query.is_empty() && !query.contains('=')).then_some(query))
                    .unwrap_or("");
                let path = percent_decode_strict(raw_val, MAX_DEEP_LINK_RAW_URI_BYTES)?;
                DeepLinkTarget::OpenWorkspace { path }
            }
            "open-session" => {
                let raw_val = extract_single_query_param(query, "id")?
                    .or_else(|| (!query.is_empty() && !query.contains('=')).then_some(query))
                    .unwrap_or("");
                let id = percent_decode_strict(raw_val, MAX_STAGE_QUERY_BYTES)?;
                DeepLinkTarget::OpenSession { id }
            }
            "review-diff" => {
                let raw_val = extract_single_query_param(query, "id")?
                    .or_else(|| (!query.is_empty() && !query.contains('=')).then_some(query))
                    .unwrap_or("");
                let id = percent_decode_strict(raw_val, MAX_STAGE_QUERY_BYTES)?;
                DeepLinkTarget::ReviewDiff { id }
            }
            "show-plan" => {
                let raw_val = extract_single_query_param(query, "id")?
                    .or_else(|| (!query.is_empty() && !query.contains('=')).then_some(query))
                    .unwrap_or("");
                let id = percent_decode_strict(raw_val, MAX_STAGE_QUERY_BYTES)?;
                DeepLinkTarget::ShowPlan { id }
            }
            _ => return Err("unknown sharbh://v1/ verb"),
        };
        return Ok(ParsedDeepLink {
            scheme: "sharbh".to_owned(),
            verb: verb.to_owned(),
            mode: LinkActionMode::Open,
            host: "v1".to_owned(),
            target,
        });
    }

    if let Some(rest) = raw_uri.strip_prefix("srx://stage/") {
        let (stage_kind, query) = rest
            .split_once('?')
            .ok_or("srx://stage/ requires ?q= parameter")?;
        let raw_q =
            extract_single_query_param(query, "q")?.ok_or("srx://stage/ requires q= parameter")?;
        let decoded_q = percent_decode_strict(raw_q, MAX_STAGE_QUERY_BYTES)?;
        let target = match stage_kind {
            "palette" => DeepLinkTarget::StagePalette { query: decoded_q },
            "prompt" => DeepLinkTarget::StagePrompt { query: decoded_q },
            _ => return Err("unknown srx://stage/ target"),
        };
        return Ok(ParsedDeepLink {
            scheme: "srx".to_owned(),
            verb: "stage".to_owned(),
            mode: LinkActionMode::Stage,
            host: "stage".to_owned(),
            target,
        });
    }

    if let Some(rest) = raw_uri.strip_prefix("srx://thread/") {
        let (thread_id, query) = rest
            .split_once('?')
            .ok_or("missing relay query parameter in srx://thread/ link")?;
        if thread_id.is_empty()
            || thread_id.len() > 64
            || !thread_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err("invalid thread_id in srx://thread/ link");
        }
        let mut relay_raw: Option<&str> = None;
        for pair in query.split('&') {
            let Some((k, v)) = pair.split_once('=') else {
                return Err("malformed query parameter in srx://thread/ link");
            };
            if k != "relay" || v.is_empty() || relay_raw.is_some() {
                return Err("srx://thread/ requires exactly one relay= parameter");
            }
            relay_raw = Some(v);
        }
        let relay_encoded = relay_raw.ok_or("missing relay= parameter in srx://thread/ link")?;
        let decoded_relay = percent_decode_strict(relay_encoded, MAX_DEEP_LINK_RAW_URI_BYTES)?;
        let validated = validate_relay_authority(&decoded_relay)
            .map_err(|_| "invalid relay authority in srx://thread/ link")?;
        return Ok(ParsedDeepLink {
            scheme: "srx".to_owned(),
            verb: "thread".to_owned(),
            mode: LinkActionMode::Confirm,
            host: "thread".to_owned(),
            target: DeepLinkTarget::JoinThread {
                thread_id: thread_id.to_owned(),
                relay_url: validated.canonical_url,
            },
        });
    }

    Err("unsupported deep link scheme")
}

fn uri_digest_hex(raw_uri: &str) -> String {
    blake3::hash(raw_uri.as_bytes()).to_hex().to_string()
}

fn deny_resp(reason: impl Into<String>) -> DeepLinkDispatchResp {
    DeepLinkDispatchResp {
        mode: LinkActionMode::Deny,
        action: None,
        approval_id: None,
        challenge_blake3: None,
        deny_reason: Some(reason.into()),
    }
}

fn build_deep_link_policy_req(egress: EgressTier, resource_id: &str) -> PolicyRequest {
    PolicyRequest {
        principal_type: "User".to_owned(),
        principal_id: "operator".to_owned(),
        action: "InvokeDeepLink".to_owned(),
        resource_type: "DeepLink".to_owned(),
        resource_id: resource_id.to_owned(),
        context: PolicyContext {
            session_id: srx_proto::SessionId([0u8; 16]),
            autonomy_mode: srx_proto::AutonomyMode::SupervisedWave,
            sandbox_tier: srx_proto::SandboxTier::Tier2OsSandbox,
            egress_tier: egress,
            agent_mode: srx_proto::AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            target_is_pinned_llm_provider: false,
            source_trust_rank: srx_proto::TrustRank::UntrustedExternal,
            action_risk: srx_proto::ActionRisk::ExternalMutation,
            human_approved: false,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            has_verified_tier3_override: false,
            pinned_allowlist_match: false,
            room_shared: false,
            scrubbed_clean: true,
            surface_kind: srx_proto::SurfaceKind::DesktopGui,
            peer_role: "Member".to_owned(),
            peer_verified: false,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            expected_source_digest: None,
            declassification: None,
        },
    }
}

impl DaemonRuntime {
    /// Increments the active `"ui"` topic subscriber counter and returns any unexpired cold-start event.
    pub fn register_ui_subscriber_at(&self, now: Instant) -> Option<String> {
        self.ui_subscribers.fetch_add(1, Ordering::AcqRel);
        self.ui_ingress
            .lock()
            .ok()
            .and_then(|mut s| s.take_cold_start(now))
    }

    /// Decrements the active `"ui"` topic subscriber counter on disconnect.
    pub fn unregister_ui_subscriber(&self) {
        let mut cur = self.ui_subscribers.load(Ordering::Acquire);
        while cur > 0 {
            match self.ui_subscribers.compare_exchange_weak(
                cur,
                cur - 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => break,
                Err(actual) => cur = actual,
            }
        }
    }

    /// Returns the number of active `"ui"` topic subscribers.
    pub fn ui_subscriber_count(&self) -> usize {
        self.ui_subscribers.load(Ordering::Acquire)
    }

    /// Publishes an event on `"ui"` if subscribers are active, or buffers one cold-start event (`15 s` TTL).
    fn publish_or_buffer_ui_event(&self, payload_json: String, now: Instant) -> bool {
        if self.ui_subscribers.load(Ordering::Acquire) > 0 {
            self.publish_daemon_event(UI_EVENT_TOPIC, payload_json);
            true
        } else {
            if let Ok(mut st) = self.ui_ingress.lock() {
                st.buffer_cold_start(payload_json, now);
            }
            false
        }
    }

    /// Records a sanitized `PolicyDecision` audit receipt containing only URI digest and metadata.
    fn record_deep_link_audit(
        &self,
        uri_digest: &str,
        source: DeepLinkSource,
        mode: LinkActionMode,
        verb: &str,
        reason: Option<&str>,
    ) {
        let seq = self.next_audit_seq.fetch_add(1, Ordering::Relaxed);
        let payload_jcs = serde_json::json!({
            "event": "deep_link_dispatch",
            "uri_blake3": uri_digest,
            "source": source.as_cedar_str(),
            "mode": mode.as_cedar_str(),
            "verb": verb,
            "deny_reason": reason,
        })
        .to_string();
        if let Ok(audit) = self.audit_db.lock() {
            let _ = audit.append_idempotent(&AuditOutboxEntry {
                outbox_seq: OutboxSeq(seq),
                event_id: uuid::Uuid::now_v7(),
                category: AuditCategory::PolicyDecision,
                actor: "srxd:ui-ingress".to_owned(),
                payload_jcs,
                created_ns: OsClock::now_ns(&SystemClock),
            });
        }
    }

    /// Handles `CMD_PALETTE_SUMMON` (`0x00F4`) with clock injection for deterministic tests.
    pub fn handle_palette_summon_at(
        &self,
        req: &PaletteSummonReq,
        now: Instant,
    ) -> Result<PaletteSummonResp, DaemonError> {
        if let Some(q) = req.query.as_deref() {
            validate_plain_text(q, MAX_PALETTE_SUMMON_QUERY_BYTES)
                .map_err(|e| DaemonError::BadRequest(e.to_owned()))?;
        }
        let payload = serde_json::json!({
            "kind": "palette_summon",
            "query": req.query,
        })
        .to_string();
        let delivered = self.publish_or_buffer_ui_event(payload, now);
        Ok(PaletteSummonResp { delivered })
    }

    /// Handles `CMD_DEEP_LINK_DISPATCH` (`0x00F5`) with clock injection for deterministic tests.
    pub fn handle_deep_link_dispatch_at(
        &self,
        req: &DeepLinkDispatchReq,
        now: Instant,
    ) -> Result<DeepLinkDispatchResp, DaemonError> {
        let digest = uri_digest_hex(&req.raw_uri);
        {
            let mut st = self
                .ui_ingress
                .lock()
                .map_err(|_| DaemonError::Io("ui_ingress lock poisoned".to_owned()))?;
            st.prune_expired(now);
            if let Err(msg) = st.check_rate_limit(now) {
                drop(st);
                self.record_deep_link_audit(
                    &digest,
                    req.source,
                    LinkActionMode::Deny,
                    "rate-limit",
                    Some(msg),
                );
                return Ok(deny_resp(msg));
            }
        }

        let parsed = match parse_and_classify_deep_link(&req.raw_uri) {
            Ok(p) => p,
            Err(msg) => {
                if let Ok(mut st) = self.ui_ingress.lock() {
                    st.record_rejection(now);
                }
                self.record_deep_link_audit(
                    &digest,
                    req.source,
                    LinkActionMode::Deny,
                    "invalid",
                    Some(msg),
                );
                return Ok(deny_resp(msg));
            }
        };

        if self.config.safe_mode && parsed.mode == LinkActionMode::Confirm {
            if let Ok(mut st) = self.ui_ingress.lock() {
                st.record_rejection(now);
            }
            let msg = "confirm deep link blocked under --safe-mode";
            self.record_deep_link_audit(
                &digest,
                req.source,
                LinkActionMode::Deny,
                &parsed.verb,
                Some(msg),
            );
            return Ok(deny_resp(msg));
        }

        let policy_req = build_deep_link_policy_req(self.axes.egress, &digest);
        let check_receipt = parsed.mode == LinkActionMode::Confirm;
        let attrs = DeepLinkEntityAttrs {
            scheme: parsed.scheme.clone(),
            verb: parsed.verb.clone(),
            mode: parsed.mode.as_cedar_str().to_owned(),
            source: req.source.as_cedar_str().to_owned(),
            host: parsed.host.clone(),
            has_approval_receipt: check_receipt,
        };
        let decision = {
            let guard = self
                .policy
                .read()
                .map_err(|_| DaemonError::Policy("policy lock poisoned".to_owned()))?;
            guard
                .evaluate_with_deep_link_attrs(&policy_req, &attrs, OsClock::now_ns(&SystemClock))
                .map_err(|e| DaemonError::Policy(e.to_string()))?
        };
        if !matches!(decision.verdict, PolicyVerdict::Permit) {
            if let Ok(mut st) = self.ui_ingress.lock() {
                st.record_rejection(now);
            }
            let msg = decision
                .deny_reason
                .unwrap_or_else(|| "deep link denied by policy".to_owned());
            self.record_deep_link_audit(
                &digest,
                req.source,
                LinkActionMode::Deny,
                &parsed.verb,
                Some(&msg),
            );
            return Ok(deny_resp(msg));
        }

        if parsed.mode == LinkActionMode::Confirm {
            // Confirm that without a human receipt, Cedar inv-17d denies execution.
            let unapproved_attrs = DeepLinkEntityAttrs {
                has_approval_receipt: false,
                ..attrs
            };
            let unapproved = {
                let guard = self
                    .policy
                    .read()
                    .map_err(|_| DaemonError::Policy("policy lock poisoned".to_owned()))?;
                guard
                    .evaluate_with_deep_link_attrs(
                        &policy_req,
                        &unapproved_attrs,
                        OsClock::now_ns(&SystemClock),
                    )
                    .map_err(|e| DaemonError::Policy(e.to_string()))?
            };
            if matches!(unapproved.verdict, PolicyVerdict::Permit) {
                return Err(DaemonError::Policy(
                    "inv-17d failed closed check for unapproved Confirm link".to_owned(),
                ));
            }
            {
                let mut st = self
                    .ui_ingress
                    .lock()
                    .map_err(|_| DaemonError::Io("ui_ingress lock poisoned".to_owned()))?;
                if st.has_active_confirm(now) {
                    st.record_rejection(now);
                    drop(st);
                    let msg = "another deep link approval is active";
                    self.record_deep_link_audit(
                        &digest,
                        req.source,
                        LinkActionMode::Deny,
                        &parsed.verb,
                        Some(msg),
                    );
                    return Ok(deny_resp(msg));
                }
            }
            let thread_id = match &parsed.target {
                DeepLinkTarget::JoinThread { thread_id, .. } => Some(thread_id.as_str()),
                _ => None,
            };
            let rec = self.orch.approval_create_bound(
                None,
                thread_id,
                "Confirm external deep link",
                "deep_link:confirm",
                Some(&digest),
                Some("ExternalMutation"),
            )?;
            let challenge_blake3 = rec.payload_blake3.ok_or_else(|| {
                DaemonError::Store("missing payload_blake3 on deep-link approval".to_owned())
            })?;
            {
                let mut st = self
                    .ui_ingress
                    .lock()
                    .map_err(|_| DaemonError::Io("ui_ingress lock poisoned".to_owned()))?;
                st.record_accepted(now);
                st.set_pending_confirm(PendingDeepLinkApproval {
                    approval_id: rec.id.clone(),
                    challenge_blake3,
                    target: parsed.target.clone(),
                    source: req.source,
                    uri_digest_hex: digest.clone(),
                    created_at: now,
                });
            }
            let resp = DeepLinkDispatchResp {
                mode: LinkActionMode::Confirm,
                action: Some(parsed.target),
                approval_id: Some(rec.id),
                challenge_blake3: Some(challenge_blake3),
                deny_reason: None,
            };
            if let Ok(payload) = serde_json::to_string(&serde_json::json!({
                "kind": "deep_link",
                "dispatch": &resp,
            })) {
                self.publish_or_buffer_ui_event(payload, now);
            }
            self.record_deep_link_audit(
                &digest,
                req.source,
                LinkActionMode::Confirm,
                &parsed.verb,
                None,
            );
            return Ok(resp);
        }

        if let Ok(mut st) = self.ui_ingress.lock() {
            st.record_accepted(now);
        }
        let resp = DeepLinkDispatchResp {
            mode: parsed.mode,
            action: Some(parsed.target),
            approval_id: None,
            challenge_blake3: None,
            deny_reason: None,
        };
        if let Ok(payload) = serde_json::to_string(&serde_json::json!({
            "kind": "deep_link",
            "dispatch": &resp,
        })) {
            self.publish_or_buffer_ui_event(payload, now);
        }
        self.record_deep_link_audit(&digest, req.source, parsed.mode, &parsed.verb, None);
        Ok(resp)
    }

    /// Settles a pending deep-link `Confirm` approval via `CMD_APPROVAL_DECIDE` (`0x0051`).
    pub fn maybe_settle_deep_link_approval_at(
        &self,
        req: &ApprovalDecideReq,
        now: Instant,
    ) -> Result<Option<PendingApprovalRecord>, DaemonError> {
        let pending = {
            let mut st = self
                .ui_ingress
                .lock()
                .map_err(|_| DaemonError::Io("ui_ingress lock poisoned".to_owned()))?;
            match st.take_matching_confirm(&req.approval_id, now) {
                Ok(p) => p,
                Err(msg) => return Err(DaemonError::BadRequest(msg.to_owned())),
            }
        };
        let Some(pending) = pending else {
            return Ok(None);
        };
        if req.payload_blake3 != Some(pending.challenge_blake3) {
            if let Ok(mut st) = self.ui_ingress.lock() {
                st.restore_confirm(pending);
            }
            return Err(DaemonError::BadRequest(
                "deep link challenge_blake3 mismatch".to_owned(),
            ));
        }

        let mut policy_req = build_deep_link_policy_req(self.axes.egress, &pending.uri_digest_hex);
        policy_req.context.human_approved = req.allow;
        let attrs = DeepLinkEntityAttrs {
            scheme: "srx".to_owned(),
            verb: "thread".to_owned(),
            mode: "confirm".to_owned(),
            source: pending.source.as_cedar_str().to_owned(),
            host: "thread".to_owned(),
            has_approval_receipt: req.allow,
        };
        if req.allow {
            let decision = {
                let guard = self
                    .policy
                    .read()
                    .map_err(|_| DaemonError::Policy("policy lock poisoned".to_owned()))?;
                guard
                    .evaluate_with_deep_link_attrs(
                        &policy_req,
                        &attrs,
                        OsClock::now_ns(&SystemClock),
                    )
                    .map_err(|e| DaemonError::Policy(e.to_string()))?
            };
            if !matches!(decision.verdict, PolicyVerdict::Permit) {
                return Err(DaemonError::Policy(decision.deny_reason.unwrap_or_else(
                    || "deep link confirm denied by policy".to_owned(),
                )));
            }
        }
        let settled = self.orch.approval_decide(req)?;
        self.record_deep_link_audit(
            &pending.uri_digest_hex,
            pending.source,
            if req.allow {
                LinkActionMode::Confirm
            } else {
                LinkActionMode::Deny
            },
            "thread",
            if req.allow {
                None
            } else {
                Some("operator denied deep link")
            },
        );
        if req.allow
            && let Ok(payload) = serde_json::to_string(&serde_json::json!({
                "kind": "deep_link_confirmed",
                "approval_id": req.approval_id,
                "target": pending.target,
            }))
        {
            self.publish_or_buffer_ui_event(payload, now);
        }
        Ok(Some(settled))
    }

    /// Handles read-only paginated `CMD_PALETTE_QUERY` (`0x00F6`) capped at `48 KiB`.
    pub fn handle_palette_query(
        &self,
        req: &PaletteQueryReq,
    ) -> Result<PaletteQueryResp, DaemonError> {
        validate_plain_text(&req.query, MAX_PALETTE_SUMMON_QUERY_BYTES)
            .map_err(|e| DaemonError::BadRequest(e.to_owned()))?;
        let needle = req.query.trim().to_ascii_lowercase();
        let limit = usize::from(req.limit.clamp(1, MAX_PALETTE_QUERY_LIMIT));
        let start: usize = match req.cursor.as_deref() {
            None | Some("") => 0,
            Some(c) => c
                .parse::<usize>()
                .map_err(|_| DaemonError::BadRequest("invalid palette query cursor".to_owned()))?,
        };

        let mut all: Vec<PaletteEntry> = vec![
            PaletteEntry {
                id: "cmd:open-workspace".to_owned(),
                title: "Open Workspace".to_owned(),
                kind: "command".to_owned(),
                workspace: Some(self.config.workspace_root.display().to_string()),
            },
            PaletteEntry {
                id: "cmd:open-session".to_owned(),
                title: "Open Session".to_owned(),
                kind: "command".to_owned(),
                workspace: None,
            },
            PaletteEntry {
                id: "cmd:review-diff".to_owned(),
                title: "Review Diff".to_owned(),
                kind: "command".to_owned(),
                workspace: None,
            },
            PaletteEntry {
                id: "cmd:show-plan".to_owned(),
                title: "Show Plan".to_owned(),
                kind: "command".to_owned(),
                workspace: None,
            },
        ];
        if let Ok(runs) = self.orch.run_list() {
            for r in runs {
                all.push(PaletteEntry {
                    id: format!("run:{}", r.id),
                    title: r.name,
                    kind: "run".to_owned(),
                    workspace: r.worktree_id,
                });
            }
        }
        let filtered: Vec<PaletteEntry> = if needle.is_empty() {
            all
        } else {
            all.into_iter()
                .filter(|e| {
                    e.title.to_ascii_lowercase().contains(&needle)
                        || e.id.to_ascii_lowercase().contains(&needle)
                        || e.kind.to_ascii_lowercase().contains(&needle)
                })
                .collect()
        };
        paginate_palette_entries(&filtered, start, limit)
    }
}

/// Paginates palette entries inside `MAX_CLIENT_INLINE_PAGE_BYTES` (`48 KiB`).
pub fn paginate_palette_entries(
    filtered: &[PaletteEntry],
    start: usize,
    limit: usize,
) -> Result<PaletteQueryResp, DaemonError> {
    if start >= filtered.len() {
        return Ok(PaletteQueryResp {
            items: Vec::new(),
            next_cursor: None,
        });
    }
    let mut items = Vec::new();
    let mut next_idx = start;
    for entry in filtered.iter().skip(start).take(limit) {
        items.push(entry.clone());
        let tentative = PaletteQueryResp {
            items: items.clone(),
            next_cursor: Some(next_idx.saturating_add(1).to_string()),
        };
        let encoded_len = serde_json::to_vec(&tentative)
            .map_err(|e| DaemonError::Io(format!("encode palette page: {e}")))?
            .len();
        if encoded_len > MAX_CLIENT_INLINE_PAGE_BYTES {
            items.pop();
            if items.is_empty() {
                // Skip oversized single item safely instead of spinning forever.
                next_idx = next_idx.saturating_add(1);
                continue;
            }
            break;
        }
        next_idx = next_idx.saturating_add(1);
    }
    let next_cursor = (next_idx < filtered.len()).then(|| next_idx.to_string());
    Ok(PaletteQueryResp { items, next_cursor })
}
