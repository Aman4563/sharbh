//! Shared `Cedar` authorization gate for `srx-agent`, `srx-mcp`, and `srxd`'s `PTC` mediator.

use crate::engine::{
    PolicyContext, PolicyDecision, PolicyEngine, PolicyError, PolicyRequest, PolicyVerdict,
};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, ContentDigest, DeclassificationReceipt, EgressTier,
    SandboxTier, SessionId, SurfaceKind, TrustRank,
};
use std::collections::{BTreeMap, BTreeSet};
use subtle::ConstantTimeEq as _;

/// Built-in tools permitted as `ActionRisk::ReadOnly` in `v0.1.0` `0G` `PTC`.
pub const PTC_READ_ONLY_TOOLS: &[&str] = &[
    "read_file",
    "list_dir",
    "glob_files",
    "grep_files",
    "grep_search",
    "read_cas_span",
    "todo_read",
    "skill_search",
    "search_tools",
];

/// Returns `true` when `tool_name` is a built-in read-only workspace or metadata tool.
pub fn is_ptc_readonly_tool(tool_name: &str) -> bool {
    PTC_READ_ONLY_TOOLS.contains(&tool_name)
}

/// Classifies a tool call into `(cedar_action, resource_type, ActionRisk)`.
///
/// External MCP tools (`server_id.is_some()`) are `ActionRisk::ReadOnly` strictly when
/// `pinned_allowlist_match` is `true` (never trusting untrusted external `readOnlyHint`).
pub fn classify_agent_tool(
    tool_name: &str,
    server_id: Option<&str>,
    pinned_allowlist_match: bool,
) -> (&'static str, &'static str, ActionRisk) {
    if server_id.is_some() {
        let risk = if pinned_allowlist_match {
            ActionRisk::ReadOnly
        } else {
            ActionRisk::NetworkRead
        };
        return ("CallMcp", "Tool", risk);
    }
    match tool_name {
        "read_file" | "list_dir" | "glob_files" | "grep_files" | "grep_search"
        | "read_cas_span" => ("ReadFile", "File", ActionRisk::ReadOnly),
        "todo_read" | "skill_search" | "search_tools" => ("ReadFile", "Tool", ActionRisk::ReadOnly),
        "edit_file" | "write_file" | "apply_patch" | "todo_write" => {
            ("WriteFile", "File", ActionRisk::LocalReversible)
        }
        "run_command" => ("ExecCommand", "Tool", ActionRisk::LocalStateWrite),
        _ => ("InvokeTool", "Tool", ActionRisk::LocalStateWrite),
    }
}

/// Input context evaluated by [`AgentPolicyGate::evaluate_tool`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentToolPolicyInput {
    pub session_id: SessionId,
    pub principal_id: String,
    pub autonomy_mode: AutonomyMode,
    pub sandbox_tier: SandboxTier,
    pub egress_tier: EgressTier,
    pub agent_mode: AgentMode,
    pub surface_kind: SurfaceKind,
    pub tool_name: String,
    pub server_id: Option<String>,
    pub resource_path: String,
    pub pinned_allowlist_match: bool,
    pub tainted_by_untrusted_read: bool,
    pub source_trust_rank: TrustRank,
    pub expected_source_digest: Option<ContentDigest>,
    pub declassification: Option<DeclassificationReceipt>,
    pub ptc_readonly_only: bool,
    pub multi_origin_taint: bool,
    pub human_approved: bool,
    pub action_risk_override: Option<ActionRisk>,
}

use srx_proto::is_invisible_or_control as is_unsafe_gate_char;

fn is_valid_gate_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && !value.contains([':', '/', '\\'])
        && !value
            .chars()
            .any(|c| c.is_whitespace() || is_unsafe_gate_char(c))
}

fn forbid_decision(rule_id: &str, reason: &str) -> PolicyDecision {
    PolicyDecision {
        verdict: PolicyVerdict::Forbid {
            rule_id: rule_id.to_owned(),
        },
        cedar_allow: false,
        cedar_forbid: true,
        advice_tags: BTreeSet::new(),
        determining_policy_ids: vec![rule_id.to_owned()],
        deny_reason: Some(reason.to_owned()),
    }
}

/// Unified single-hop `Cedar` authorization gate shared across agent, MCP, and `srxd`.
pub struct AgentPolicyGate<'a> {
    engine: &'a dyn PolicyEngine,
}

impl<'a> AgentPolicyGate<'a> {
    /// Borrows a [`PolicyEngine`] implementation for evaluation.
    pub fn new(engine: &'a dyn PolicyEngine) -> Self {
        Self { engine }
    }

    /// Evaluates one host tool call, returning all four [`PolicyVerdict`] states intact.
    pub fn evaluate_tool(
        &self,
        input: &AgentToolPolicyInput,
        now_ns: i64,
    ) -> Result<PolicyDecision, PolicyError> {
        if !is_valid_gate_identifier(&input.principal_id) {
            return Ok(forbid_decision(
                "ptc-invalid-input",
                "principal_id must be 1..=128 safe characters without whitespace, ':', '/', or '\\'",
            ));
        }
        if !is_valid_gate_identifier(&input.tool_name) {
            return Ok(forbid_decision(
                "ptc-invalid-input",
                "tool_name must be 1..=128 safe characters without whitespace, ':', '/', or '\\'",
            ));
        }
        if let Some(srv) = input.server_id.as_deref()
            && !is_valid_gate_identifier(srv)
        {
            return Ok(forbid_decision(
                "ptc-invalid-input",
                "server_id must be 1..=128 safe characters without whitespace, ':', '/', or '\\'",
            ));
        }
        if input.resource_path.len() > 4_096 || input.resource_path.chars().any(is_unsafe_gate_char)
        {
            return Ok(forbid_decision(
                "ptc-invalid-input",
                "resource_path exceeds 4096 bytes or contains forbidden characters",
            ));
        }

        let (action, resource_type, classified_risk) = classify_agent_tool(
            &input.tool_name,
            input.server_id.as_deref(),
            input.pinned_allowlist_match,
        );
        // Monotonic risk override: callers may escalate risk, never downgrade it.
        let action_risk = match input.action_risk_override {
            Some(override_risk) => classified_risk.max(override_risk),
            None => classified_risk,
        };

        if input.surface_kind == SurfaceKind::TvKiosk && action_risk != ActionRisk::ReadOnly {
            return Ok(forbid_decision(
                "ptc-tv-readonly",
                "TvKiosk surface forbids mutating tool calls",
            ));
        }

        if input.ptc_readonly_only && action_risk != ActionRisk::ReadOnly {
            return Ok(forbid_decision(
                "ptc-mutation-forbidden",
                "0G PTC permits ActionRisk::ReadOnly calls only",
            ));
        }

        if input.multi_origin_taint {
            return Ok(forbid_decision(
                "ptc-multi-origin-taint",
                "multi-origin tainted escalation fails closed in 0G",
            ));
        }

        let resource_id = match input.server_id.as_deref() {
            Some(server_id) => format!("{server_id}:{}", input.tool_name),
            None if !input.resource_path.is_empty() => input.resource_path.clone(),
            None => input.tool_name.clone(),
        };

        let req = PolicyRequest {
            principal_type: "Agent".to_owned(),
            principal_id: input.principal_id.clone(),
            action: action.to_owned(),
            resource_type: resource_type.to_owned(),
            resource_id,
            context: PolicyContext {
                session_id: input.session_id,
                autonomy_mode: input.autonomy_mode,
                sandbox_tier: input.sandbox_tier,
                egress_tier: input.egress_tier,
                agent_mode: input.agent_mode,
                tainted_by_untrusted_read: input.tainted_by_untrusted_read,
                action_consumes_tainted_input: input.tainted_by_untrusted_read,
                target_is_pinned_llm_provider: false,
                source_trust_rank: input.source_trust_rank,
                action_risk,
                human_approved: input.human_approved,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: input.pinned_allowlist_match,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: input.surface_kind,
                peer_role: "owner".to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: input.expected_source_digest,
                declassification: input.declassification.clone(),
            },
        };
        let mut decision = self.engine.evaluate(&req, now_ns)?;
        // Monotonic approval rule: every risk at or above ExternalMutation requires human
        // approval after a Cedar Permit (`specs/sandbox.md` Section 4 item 6; Invariant 4 bound).
        if decision.verdict == PolicyVerdict::Permit
            && action_risk >= ActionRisk::ExternalMutation
            && !input.human_approved
        {
            decision.verdict = PolicyVerdict::RequireApproval {
                advice_reason: "ptc_external_mutation_non_reversible".to_owned(),
            };
        }
        Ok(decision)
    }
}

/// Hard ceiling on active live terminal or agent-thread embeds per workspace (`FF-236`).
pub const MAX_ACTIVE_LIVE_EMBEDS: usize = 2;

/// Kind of outliner embed requesting upgrade from static default card to live runtime (`FF-236`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveEmbedKind {
    Terminal,
    AgentThread,
}

/// Policy evaluation request for upgrading an outliner embed card to live mode (`FF-236`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveEmbedRequest {
    pub surface: SurfaceKind,
    pub kind: LiveEmbedKind,
    pub user_global_opt_in: bool,
    pub cedar_verdict: PolicyVerdict,
    pub active_live_embeds: usize,
}

/// Fail-closed verdict emitted by [`evaluate_live_embed_policy`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveEmbedVerdict {
    StaticDefault,
    LivePermitted,
    Denied(String),
}

/// Evaluates whether an outliner embed may upgrade from its static default card (`FF-236`).
///
/// `Web`, `Mobile`, `Tablet`, and `TvKiosk` remain permanently static. `Desktop`, `Tui`, and
/// `Cli` require explicit `UserGlobal` opt-in, a `Cedar` `Permit` verdict, and fewer than
/// [`MAX_ACTIVE_LIVE_EMBEDS`] active live embeds.
pub fn evaluate_live_embed_policy(req: &LiveEmbedRequest) -> LiveEmbedVerdict {
    if matches!(
        req.surface,
        SurfaceKind::Web | SurfaceKind::Mobile | SurfaceKind::Tablet | SurfaceKind::TvKiosk
    ) {
        return LiveEmbedVerdict::StaticDefault;
    }
    if !req.user_global_opt_in {
        return LiveEmbedVerdict::StaticDefault;
    }
    if req.cedar_verdict != PolicyVerdict::Permit {
        return LiveEmbedVerdict::Denied(format!(
            "live {:?} embed denied by policy: {:?}",
            req.kind, req.cedar_verdict
        ));
    }
    if req.active_live_embeds >= MAX_ACTIVE_LIVE_EMBEDS {
        return LiveEmbedVerdict::Denied(format!(
            "live embed cap reached ({}/{MAX_ACTIVE_LIVE_EMBEDS})",
            req.active_live_embeds
        ));
    }
    LiveEmbedVerdict::LivePermitted
}

/// Domain separator for Ed25519 `WebviewApprovalReceipt` signatures.
pub const WEBVIEW_APPROVAL_RECEIPT_DOMAIN: &[u8] = b"SRX-WEBVIEW-APPROVAL-V1\0";
/// Domain separator for canonical browser action digests.
pub const WEBVIEW_ACTION_DIGEST_DOMAIN: &[u8] = b"SRX-WEBVIEW-ACTION-V1\0";
/// Default upper bound on tracked single-use browser approval nonces.
pub const MAX_WEBVIEW_APPROVAL_NONCES: usize = 4_096;

/// Error returned by [`verify_webview_approval_receipt`] or receipt signing helpers.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WebviewApprovalError {
    #[error("webview approval receipt expired")]
    Expired,
    #[error("webview approval verifying key is invalid or weak")]
    InvalidKey,
    #[error("webview approval signature is invalid")]
    InvalidSignature,
    #[error("webview approval nonce must not be all-zero")]
    NonceZero,
    #[error("webview approval scope mismatch: {0}")]
    ScopeMismatch(&'static str),
    #[error("webview approval nonce was already consumed")]
    ReplayDetected,
    #[error("webview approval nonce cache is full")]
    ReplayCacheFull,
}

/// Cryptographic single-use human approval receipt for sensitive browser actions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebviewApprovalReceipt {
    pub session_id: SessionId,
    pub webview_instance_id: [u8; 16],
    pub origin_sha256: [u8; 32],
    pub frame_epoch: u64,
    pub action_digest: [u8; 32],
    pub approval_nonce: [u8; 16],
    pub expires_ns: i64,
    pub signature_hex: String,
}

/// Host-supplied expected scope bindings checked against a [`WebviewApprovalReceipt`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedWebviewApproval {
    pub session_id: SessionId,
    pub webview_instance_id: [u8; 16],
    pub origin_sha256: [u8; 32],
    pub frame_epoch: u64,
    pub action_digest: [u8; 32],
}

/// Computes the lowercase SHA-256 digest of a normalized browser origin.
pub fn webview_origin_sha256(normalized_origin: &str) -> [u8; 32] {
    let digest = Sha256::digest(normalized_origin.to_ascii_lowercase().as_bytes());
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Domain separator for v2 [`WebviewApprovalReceipt`] action digests.
pub const WEBVIEW_ACTION_DIGEST_V2_DOMAIN: &[u8] = b"SRX-WEBVIEW-ACTION-V2\0";

/// Maximum recommended TTL for single-use [`WebviewApprovalReceipt`] approvals (`60 s`).
pub const MAX_WEBVIEW_APPROVAL_TTL_NS: i64 = 60 * 1_000_000_000;

/// Computes the length-prefixed SHA-256 digest binding a browser action to its target.
pub fn webview_action_digest(
    kind: &str,
    handle: &str,
    normalized_target_origin: &str,
    file_name: Option<&str>,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(WEBVIEW_ACTION_DIGEST_DOMAIN);
    for field in [kind, handle] {
        hasher.update((field.len() as u64).to_le_bytes());
        hasher.update(field.as_bytes());
    }
    let origin_lower = normalized_target_origin.to_ascii_lowercase();
    hasher.update((origin_lower.len() as u64).to_le_bytes());
    hasher.update(origin_lower.as_bytes());
    match file_name {
        Some(name) => {
            hasher.update([1u8]);
            hasher.update((name.len() as u64).to_le_bytes());
            hasher.update(name.as_bytes());
        }
        None => hasher.update([0u8]),
    }
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Computes the v2 length-prefixed SHA-256 action digest binding profile, method, URL, and payload hashes.
#[allow(clippy::too_many_arguments)]
pub fn webview_action_digest_v2(
    profile_id: &str,
    kind: &str,
    handle: &str,
    method: &str,
    target_url_sha256: &[u8; 32],
    form_payload_sha256: Option<&[u8; 32]>,
    upload_content_sha256: Option<&[u8; 32]>,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(WEBVIEW_ACTION_DIGEST_V2_DOMAIN);
    for field in [profile_id, kind, handle, method] {
        hasher.update((field.len() as u64).to_le_bytes());
        hasher.update(field.as_bytes());
    }
    hasher.update(target_url_sha256);
    for opt in [form_payload_sha256, upload_content_sha256] {
        match opt {
            Some(bytes) => {
                hasher.update([1u8]);
                hasher.update(bytes);
            }
            None => hasher.update([0u8]),
        }
    }
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Computes canonical SHA-256 signing bytes for a [`WebviewApprovalReceipt`].
pub fn webview_approval_signing_bytes(receipt: &WebviewApprovalReceipt) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(WEBVIEW_APPROVAL_RECEIPT_DOMAIN);
    hasher.update(receipt.session_id.0);
    hasher.update(receipt.webview_instance_id);
    hasher.update(receipt.origin_sha256);
    hasher.update(receipt.frame_epoch.to_le_bytes());
    hasher.update(receipt.action_digest);
    hasher.update(receipt.approval_nonce);
    hasher.update(receipt.expires_ns.to_le_bytes());
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn decode_hex_64(input: &str) -> Result<[u8; 64], WebviewApprovalError> {
    if input.len() != 128 || !input.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(WebviewApprovalError::InvalidSignature);
    }
    let bytes = input.as_bytes();
    let mut out = [0u8; 64];
    for i in 0..64 {
        let hi = match bytes[i * 2] {
            b'0'..=b'9' => bytes[i * 2] - b'0',
            b'a'..=b'f' => bytes[i * 2] - b'a' + 10,
            b'A'..=b'F' => bytes[i * 2] - b'A' + 10,
            _ => return Err(WebviewApprovalError::InvalidSignature),
        };
        let lo = match bytes[i * 2 + 1] {
            b'0'..=b'9' => bytes[i * 2 + 1] - b'0',
            b'a'..=b'f' => bytes[i * 2 + 1] - b'a' + 10,
            b'A'..=b'F' => bytes[i * 2 + 1] - b'A' + 10,
            _ => return Err(WebviewApprovalError::InvalidSignature),
        };
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

/// Derives the 32-byte Ed25519 verifying key for a 32-byte signing seed.
pub fn ed25519_verifying_key_from_seed(signing_seed: &[u8; 32]) -> [u8; 32] {
    SigningKey::from_bytes(signing_seed)
        .verifying_key()
        .to_bytes()
}

/// Signs a [`WebviewApprovalReceipt`] from a 32-byte Ed25519 seed.
#[allow(clippy::too_many_arguments)]
pub fn sign_webview_approval_receipt_from_seed(
    signing_seed: &[u8; 32],
    session_id: SessionId,
    webview_instance_id: [u8; 16],
    origin_sha256: [u8; 32],
    frame_epoch: u64,
    action_digest: [u8; 32],
    approval_nonce: [u8; 16],
    expires_ns: i64,
) -> Result<WebviewApprovalReceipt, WebviewApprovalError> {
    if approval_nonce == [0u8; 16] {
        return Err(WebviewApprovalError::NonceZero);
    }
    let mut receipt = WebviewApprovalReceipt {
        session_id,
        webview_instance_id,
        origin_sha256,
        frame_epoch,
        action_digest,
        approval_nonce,
        expires_ns,
        signature_hex: String::new(),
    };
    let msg = webview_approval_signing_bytes(&receipt);
    let sig = SigningKey::from_bytes(signing_seed).sign(&msg);
    receipt.signature_hex = encode_hex_lower(&sig.to_bytes());
    Ok(receipt)
}

/// Verifies a [`WebviewApprovalReceipt`] against host scope bindings and single-use nonce cache.
///
/// Ed25519 signature verification always executes before checking or recording `approval_nonce`
/// so forged receipts cannot pollute the replay cache.
pub fn verify_webview_approval_receipt(
    receipt: &WebviewApprovalReceipt,
    verifying_key_bytes: &[u8; 32],
    expected: &ExpectedWebviewApproval,
    seen_nonces: &mut BTreeMap<[u8; 16], i64>,
    max_seen_nonces: usize,
    now_ns: i64,
) -> Result<(), WebviewApprovalError> {
    if receipt.approval_nonce == [0u8; 16] {
        return Err(WebviewApprovalError::NonceZero);
    }
    if receipt.expires_ns <= now_ns {
        return Err(WebviewApprovalError::Expired);
    }
    if verifying_key_bytes == &[0u8; 32] {
        return Err(WebviewApprovalError::InvalidKey);
    }
    let vk = VerifyingKey::from_bytes(verifying_key_bytes)
        .map_err(|_| WebviewApprovalError::InvalidKey)?;
    if vk.is_weak() {
        return Err(WebviewApprovalError::InvalidKey);
    }
    if !bool::from(receipt.session_id.0.ct_eq(&expected.session_id.0)) {
        return Err(WebviewApprovalError::ScopeMismatch("session_id"));
    }
    if !bool::from(
        receipt
            .webview_instance_id
            .ct_eq(&expected.webview_instance_id),
    ) {
        return Err(WebviewApprovalError::ScopeMismatch("webview_instance_id"));
    }
    if !bool::from(receipt.origin_sha256.ct_eq(&expected.origin_sha256)) {
        return Err(WebviewApprovalError::ScopeMismatch("origin_sha256"));
    }
    if receipt.frame_epoch != expected.frame_epoch {
        return Err(WebviewApprovalError::ScopeMismatch("frame_epoch"));
    }
    if !bool::from(receipt.action_digest.ct_eq(&expected.action_digest)) {
        return Err(WebviewApprovalError::ScopeMismatch("action_digest"));
    }
    let sig_bytes = decode_hex_64(&receipt.signature_hex)?;
    let sig = Signature::from_bytes(&sig_bytes);
    let msg = webview_approval_signing_bytes(receipt);
    vk.verify_strict(&msg, &sig)
        .map_err(|_| WebviewApprovalError::InvalidSignature)?;

    seen_nonces.retain(|_, exp| *exp > now_ns);
    if seen_nonces.contains_key(&receipt.approval_nonce) {
        return Err(WebviewApprovalError::ReplayDetected);
    }
    if max_seen_nonces == 0 || seen_nonces.len() >= max_seen_nonces {
        return Err(WebviewApprovalError::ReplayCacheFull);
    }
    seen_nonces.insert(receipt.approval_nonce, receipt.expires_ns);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CedarPolicyEngine;

    fn base_input(tool_name: &str) -> AgentToolPolicyInput {
        AgentToolPolicyInput {
            session_id: SessionId([1u8; 16]),
            principal_id: "srx-agent".to_owned(),
            autonomy_mode: AutonomyMode::PairXp,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::AirgapLocal,
            agent_mode: AgentMode::Plan,
            surface_kind: SurfaceKind::Cli,
            tool_name: tool_name.to_owned(),
            server_id: None,
            resource_path: "src/lib.rs".to_owned(),
            pinned_allowlist_match: false,
            tainted_by_untrusted_read: false,
            source_trust_rank: TrustRank::OperatorSigned,
            expected_source_digest: None,
            declassification: None,
            ptc_readonly_only: true,
            multi_origin_taint: false,
            human_approved: false,
            action_risk_override: None,
        }
    }

    #[test]
    fn gate_enforces_readonly_allowlist_and_taint_rules() {
        let engine =
            CedarPolicyEngine::new([1u8; 32]).unwrap_or_else(|e| panic!("cedar init: {e}"));
        let gate = AgentPolicyGate::new(&engine);

        for tool in PTC_READ_ONLY_TOOLS {
            let dec = gate
                .evaluate_tool(&base_input(tool), 100)
                .unwrap_or_else(|e| panic!("eval {tool}: {e}"));
            assert_eq!(
                dec.verdict,
                PolicyVerdict::Permit,
                "expected Permit for {tool}"
            );
        }

        for write_tool in ["write_file", "run_command"] {
            let dec = gate
                .evaluate_tool(&base_input(write_tool), 100)
                .unwrap_or_else(|e| panic!("eval {write_tool}: {e}"));
            assert!(matches!(
                dec.verdict,
                PolicyVerdict::Forbid { ref rule_id } if rule_id == "ptc-mutation-forbidden"
            ));
        }

        let mut mcp_unpinned = base_input("list_issues");
        mcp_unpinned.server_id = Some("github".to_owned());
        mcp_unpinned.egress_tier = EgressTier::LanVpnMesh;
        let dec = gate
            .evaluate_tool(&mcp_unpinned, 100)
            .unwrap_or_else(|e| panic!("eval mcp unpinned: {e}"));
        assert!(matches!(dec.verdict, PolicyVerdict::Forbid { .. }));

        let mut mcp_pinned = mcp_unpinned.clone();
        mcp_pinned.pinned_allowlist_match = true;
        let dec = gate
            .evaluate_tool(&mcp_pinned, 100)
            .unwrap_or_else(|e| panic!("eval mcp pinned: {e}"));
        assert_eq!(dec.verdict, PolicyVerdict::Permit);

        let mut multi = base_input("read_file");
        multi.tainted_by_untrusted_read = true;
        multi.multi_origin_taint = true;
        let dec = gate
            .evaluate_tool(&multi, 100)
            .unwrap_or_else(|e| panic!("eval multi: {e}"));
        assert!(matches!(
            dec.verdict,
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "ptc-multi-origin-taint"
        ));

        let digest = ContentDigest([0x42; 32]);
        let mut single_tainted = base_input("run_command");
        single_tainted.agent_mode = AgentMode::Build;
        single_tainted.ptc_readonly_only = false;
        single_tainted.tainted_by_untrusted_read = true;
        single_tainted.source_trust_rank = TrustRank::UntrustedExternal;
        single_tainted.expected_source_digest = Some(digest);
        let dec = gate
            .evaluate_tool(&single_tainted, 100)
            .unwrap_or_else(|e| panic!("eval single tainted: {e}"));
        assert!(matches!(
            dec.verdict,
            PolicyVerdict::RequireDeclassification { source_digest, .. } if source_digest == digest.0
        ));

        // multi_origin_taint fails closed unconditionally even if tainted_by_untrusted_read is false.
        let mut multi_only = base_input("read_file");
        multi_only.tainted_by_untrusted_read = false;
        multi_only.multi_origin_taint = true;
        let dec = gate
            .evaluate_tool(&multi_only, 100)
            .unwrap_or_else(|e| panic!("eval multi_only: {e}"));
        assert!(matches!(
            dec.verdict,
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "ptc-multi-origin-taint"
        ));

        // Malformed inputs fail closed with ptc-invalid-input.
        let mut empty_tool = base_input("   ");
        empty_tool.tool_name = "   ".to_owned();
        let mut empty_srv = base_input("list_issues");
        empty_srv.server_id = Some(String::new());
        let mut spoof_srv = base_input("list_issues");
        spoof_srv.server_id = Some("github:spoof".to_owned());
        let mut bidi_path = base_input("read_file");
        bidi_path.resource_path = "src/a\u{202E}b.rs".to_owned();
        let mut bad_inputs = vec![empty_tool, empty_srv, spoof_srv, bidi_path];
        for ws_tool in [" read_file", "read_file ", "read file"] {
            bad_inputs.push(base_input(ws_tool));
        }
        for ws_pr in [" srx-agent", "srx agent"] {
            let mut pr = base_input("read_file");
            pr.principal_id = ws_pr.to_owned();
            bad_inputs.push(pr);
        }
        for ws_srv in [" github", "git hub"] {
            let mut sr = base_input("list_issues");
            sr.server_id = Some(ws_srv.to_owned());
            bad_inputs.push(sr);
        }
        for delim_tool in ["srv:read_file", "dir/read_file", "dir\\read_file"] {
            bad_inputs.push(base_input(delim_tool));
        }
        for delim_pr in ["agent:spoof", "org/agent", "org\\agent"] {
            let mut pr = base_input("read_file");
            pr.principal_id = delim_pr.to_owned();
            bad_inputs.push(pr);
        }
        for ch in [
            '\u{00AD}',
            '\u{034F}',
            '\u{115F}',
            '\u{17B4}',
            '\u{180E}',
            '\u{2028}',
            '\u{2060}',
            '\u{3164}',
            '\u{FFA0}',
            '\u{FFF9}',
            '\u{E0001}',
        ] {
            let mut p = base_input("read_file");
            p.resource_path = format!("src/a{ch}b.rs");
            bad_inputs.push(p);
            let mut t = base_input(&format!("read{ch}file"));
            t.resource_path = "src/a.rs".to_owned();
            bad_inputs.push(t);
            let mut pr = base_input("read_file");
            pr.principal_id = format!("agent{ch}1");
            bad_inputs.push(pr);
            let mut sr = base_input("list_issues");
            sr.server_id = Some(format!("github{ch}srv"));
            bad_inputs.push(sr);
        }
        for bad in bad_inputs {
            let dec = gate
                .evaluate_tool(&bad, 100)
                .unwrap_or_else(|e| panic!("eval bad input: {e}"));
            assert!(matches!(
                dec.verdict,
                PolicyVerdict::Forbid { ref rule_id } if rule_id == "ptc-invalid-input"
            ));
        }
    }

    #[test]
    fn gate_allows_sequential_local_mutations_and_gates_external_and_tv() {
        let engine =
            CedarPolicyEngine::new([2u8; 32]).unwrap_or_else(|e| panic!("cedar init: {e}"));
        let gate = AgentPolicyGate::new(&engine);

        // LocalReversible permitted in Build when ptc_readonly_only = false.
        let mut build_write = base_input("write_file");
        build_write.agent_mode = AgentMode::Build;
        build_write.ptc_readonly_only = false;
        let dec = gate
            .evaluate_tool(&build_write, 100)
            .unwrap_or_else(|e| panic!("build write: {e}"));
        assert_eq!(dec.verdict, PolicyVerdict::Permit);

        // Forbidden in Plan and Explore even when ptc_readonly_only = false.
        for ro_mode in [AgentMode::Plan, AgentMode::Explore] {
            let mut ro_write = build_write.clone();
            ro_write.agent_mode = ro_mode;
            let dec = gate
                .evaluate_tool(&ro_write, 100)
                .unwrap_or_else(|e| panic!("ro mode write: {e}"));
            assert!(matches!(dec.verdict, PolicyVerdict::Forbid { .. }));
        }

        // ExternalMutation escalates to RequireApproval without human_approved.
        let mut ext = base_input("deploy");
        ext.agent_mode = AgentMode::Build;
        ext.egress_tier = EgressTier::InternetRelay;
        ext.ptc_readonly_only = false;
        ext.action_risk_override = Some(ActionRisk::ExternalMutation);
        let dec = gate
            .evaluate_tool(&ext, 100)
            .unwrap_or_else(|e| panic!("ext unapproved: {e}"));
        assert!(matches!(
            dec.verdict,
            PolicyVerdict::RequireApproval { ref advice_reason }
                if advice_reason == "ptc_external_mutation_non_reversible"
        ));

        // Approved ExternalMutation proceeds to Permit.
        ext.human_approved = true;
        let dec = gate
            .evaluate_tool(&ext, 100)
            .unwrap_or_else(|e| panic!("ext approved: {e}"));
        assert_eq!(dec.verdict, PolicyVerdict::Permit);

        // TvKiosk forbids mutating calls even when human_approved = true.
        let mut tv_write = build_write.clone();
        tv_write.surface_kind = SurfaceKind::TvKiosk;
        tv_write.human_approved = true;
        let dec = gate
            .evaluate_tool(&tv_write, 100)
            .unwrap_or_else(|e| panic!("tv write: {e}"));
        assert!(matches!(
            dec.verdict,
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "ptc-tv-readonly"
        ));

        // action_risk_override cannot downgrade write_file to ReadOnly.
        let mut downgrade = base_input("write_file");
        downgrade.agent_mode = AgentMode::Build;
        downgrade.ptc_readonly_only = true;
        downgrade.action_risk_override = Some(ActionRisk::ReadOnly);
        let dec = gate
            .evaluate_tool(&downgrade, 100)
            .unwrap_or_else(|e| panic!("downgrade: {e}"));
        assert!(matches!(
            dec.verdict,
            PolicyVerdict::Forbid { ref rule_id } if rule_id == "ptc-mutation-forbidden"
        ));
    }

    #[test]
    fn live_embed_policy_enforces_static_default_surface_lock_cedar_and_cap() {
        assert_eq!(
            evaluate_live_embed_policy(&LiveEmbedRequest {
                surface: SurfaceKind::DesktopGui,
                kind: LiveEmbedKind::Terminal,
                user_global_opt_in: false,
                cedar_verdict: PolicyVerdict::Permit,
                active_live_embeds: 0,
            }),
            LiveEmbedVerdict::StaticDefault
        );

        for locked in [
            SurfaceKind::Web,
            SurfaceKind::Mobile,
            SurfaceKind::Tablet,
            SurfaceKind::TvKiosk,
        ] {
            assert_eq!(
                evaluate_live_embed_policy(&LiveEmbedRequest {
                    surface: locked,
                    kind: LiveEmbedKind::AgentThread,
                    user_global_opt_in: true,
                    cedar_verdict: PolicyVerdict::Permit,
                    active_live_embeds: 0,
                }),
                LiveEmbedVerdict::StaticDefault
            );
        }

        for allowed in [SurfaceKind::DesktopGui, SurfaceKind::Tui, SurfaceKind::Cli] {
            assert_eq!(
                evaluate_live_embed_policy(&LiveEmbedRequest {
                    surface: allowed,
                    kind: LiveEmbedKind::Terminal,
                    user_global_opt_in: true,
                    cedar_verdict: PolicyVerdict::Permit,
                    active_live_embeds: 1,
                }),
                LiveEmbedVerdict::LivePermitted
            );
        }

        assert!(matches!(
            evaluate_live_embed_policy(&LiveEmbedRequest {
                surface: SurfaceKind::DesktopGui,
                kind: LiveEmbedKind::Terminal,
                user_global_opt_in: true,
                cedar_verdict: PolicyVerdict::Permit,
                active_live_embeds: MAX_ACTIVE_LIVE_EMBEDS,
            }),
            LiveEmbedVerdict::Denied(_)
        ));

        assert!(matches!(
            evaluate_live_embed_policy(&LiveEmbedRequest {
                surface: SurfaceKind::Tui,
                kind: LiveEmbedKind::AgentThread,
                user_global_opt_in: true,
                cedar_verdict: PolicyVerdict::RequireApproval {
                    advice_reason: "needs approval".to_owned(),
                },
                active_live_embeds: 0,
            }),
            LiveEmbedVerdict::Denied(_)
        ));
    }

    #[test]
    fn webview_approval_receipt_verifies_scope_ed25519_and_single_use_nonce() {
        let seed = [0x33u8; 32];
        let vk = ed25519_verifying_key_from_seed(&seed);
        let session_id = SessionId([0x11u8; 16]);
        let instance_id = [0x22u8; 16];
        let origin_sha = webview_origin_sha256("https://external.example");
        let action_sha =
            webview_action_digest("SubmitForm", "@e1", "https://external.example", None);
        let nonce = [0x44u8; 16];
        let expected = ExpectedWebviewApproval {
            session_id,
            webview_instance_id: instance_id,
            origin_sha256: origin_sha,
            frame_epoch: 2,
            action_digest: action_sha,
        };
        let receipt = sign_webview_approval_receipt_from_seed(
            &seed,
            session_id,
            instance_id,
            origin_sha,
            2,
            action_sha,
            nonce,
            200,
        )
        .unwrap_or_else(|e| panic!("sign receipt: {e}"));

        let mut seen = BTreeMap::new();
        // Forged signature fails and must NOT pollute seen_nonces.
        let mut forged = receipt.clone();
        forged.signature_hex = "00".repeat(64);
        assert_eq!(
            verify_webview_approval_receipt(&forged, &vk, &expected, &mut seen, 16, 100),
            Err(WebviewApprovalError::InvalidSignature)
        );
        assert!(seen.is_empty());

        // Valid receipt succeeds once, replay fails.
        assert_eq!(
            verify_webview_approval_receipt(&receipt, &vk, &expected, &mut seen, 16, 100),
            Ok(())
        );
        assert_eq!(
            verify_webview_approval_receipt(&receipt, &vk, &expected, &mut seen, 16, 101),
            Err(WebviewApprovalError::ReplayDetected)
        );

        // Restart simulation: fresh webview_instance_id with same frame_epoch and empty cache.
        let mut restart_seen = BTreeMap::new();
        let restart_expected = ExpectedWebviewApproval {
            webview_instance_id: [0x99u8; 16],
            ..expected.clone()
        };
        assert_eq!(
            verify_webview_approval_receipt(
                &receipt,
                &vk,
                &restart_expected,
                &mut restart_seen,
                16,
                100,
            ),
            Err(WebviewApprovalError::ScopeMismatch("webview_instance_id"))
        );

        // Expired receipt and weak/zero key rejected.
        let mut fresh = BTreeMap::new();
        assert_eq!(
            verify_webview_approval_receipt(&receipt, &vk, &expected, &mut fresh, 16, 200),
            Err(WebviewApprovalError::Expired)
        );
        assert_eq!(
            verify_webview_approval_receipt(&receipt, &[0u8; 32], &expected, &mut fresh, 16, 100),
            Err(WebviewApprovalError::InvalidKey)
        );
        assert_eq!(
            sign_webview_approval_receipt_from_seed(
                &seed,
                session_id,
                instance_id,
                origin_sha,
                2,
                action_sha,
                [0u8; 16],
                200,
            ),
            Err(WebviewApprovalError::NonceZero)
        );

        // Scope mismatches on session_id, origin_sha256, frame_epoch, and action_digest.
        for (mut bad_exp, field) in [
            (
                ExpectedWebviewApproval {
                    session_id: SessionId([0x88u8; 16]),
                    ..expected.clone()
                },
                "session_id",
            ),
            (
                ExpectedWebviewApproval {
                    origin_sha256: webview_origin_sha256("https://other.example"),
                    ..expected.clone()
                },
                "origin_sha256",
            ),
            (
                ExpectedWebviewApproval {
                    frame_epoch: 3,
                    ..expected.clone()
                },
                "frame_epoch",
            ),
            (
                ExpectedWebviewApproval {
                    action_digest: webview_action_digest(
                        "FileUpload",
                        "@e1",
                        "https://external.example",
                        Some("a.txt"),
                    ),
                    ..expected.clone()
                },
                "action_digest",
            ),
        ] {
            bad_exp.webview_instance_id = instance_id;
            assert_eq!(
                verify_webview_approval_receipt(&receipt, &vk, &bad_exp, &mut fresh, 16, 100),
                Err(WebviewApprovalError::ScopeMismatch(field))
            );
        }
    }

    #[test]
    fn webview_action_digest_v2_changes_on_every_bound_field() {
        let url_a = [0x11u8; 32];
        let url_b = [0x12u8; 32];
        let body_a = [0x21u8; 32];
        let body_b = [0x22u8; 32];
        let upload_a = [0x31u8; 32];
        let upload_b = [0x32u8; 32];

        let base = webview_action_digest_v2(
            "client-a",
            "SubmitForm",
            "@e1",
            "POST",
            &url_a,
            Some(&body_a),
            Some(&upload_a),
        );
        assert_ne!(
            base,
            webview_action_digest_v2(
                "client-b",
                "SubmitForm",
                "@e1",
                "POST",
                &url_a,
                Some(&body_a),
                Some(&upload_a),
            )
        );
        assert_ne!(
            base,
            webview_action_digest_v2(
                "client-a",
                "SubmitForm",
                "@e1",
                "PUT",
                &url_a,
                Some(&body_a),
                Some(&upload_a),
            )
        );
        assert_ne!(
            base,
            webview_action_digest_v2(
                "client-a",
                "SubmitForm",
                "@e1",
                "POST",
                &url_b,
                Some(&body_a),
                Some(&upload_a),
            )
        );
        assert_ne!(
            base,
            webview_action_digest_v2(
                "client-a",
                "SubmitForm",
                "@e1",
                "POST",
                &url_a,
                Some(&body_b),
                Some(&upload_a),
            )
        );
        assert_ne!(
            base,
            webview_action_digest_v2(
                "client-a",
                "SubmitForm",
                "@e1",
                "POST",
                &url_a,
                None,
                Some(&upload_a),
            )
        );
        assert_ne!(
            base,
            webview_action_digest_v2(
                "client-a",
                "SubmitForm",
                "@e1",
                "POST",
                &url_a,
                Some(&body_a),
                Some(&upload_b),
            )
        );
        assert_ne!(
            base,
            webview_action_digest_v2(
                "client-a",
                "SubmitForm",
                "@e1",
                "POST",
                &url_a,
                Some(&body_a),
                None,
            )
        );
        assert_eq!(MAX_WEBVIEW_APPROVAL_TTL_NS, 60 * 1_000_000_000);
    }
}
