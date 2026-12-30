//! Verified execution, hybrid context engine, and local rule wire DTOs (`ADR-0038`).

use crate::TrustRank;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Default TTL matching 5-minute provider prompt-cache windows (`ADR-0038`).
pub const DEFAULT_KV_PREFIX_LEASE_TTL_SECS: u32 = 300;

/// Maximum UTF-8 byte length of a `trace_id` inside `RFC-C1` reproducer frames.
pub const MAX_REPRO_TRACE_ID_BYTES: usize = 128;
/// Maximum ephemeral raw slice payload byte length (`4 MiB`) accepted by `CMD_REPRO_BUNDLE_INGEST`.
pub const MAX_REPRO_SLICE_BYTES: usize = 4 * 1024 * 1024;
/// Maximum pre-LLM distilled fault summary byte length (`4 KiB`).
pub const MAX_REPRO_SUMMARY_BYTES: usize = 4 * 1024;
/// Maximum number of stratified `ReplayTapeV2` digests inside one `CMD_REPRO_SHADOW_REPLAY` call.
pub const MAX_SHADOW_CORPUS_TAPES: usize = 64;
/// Maximum boundary entries inside one [`FidelityBadge`].
pub const MAX_REPRO_BOUNDARY_ITEMS: usize = 32;
/// Maximum UTF-8 byte length of bounded text fields inside [`DivergencePoint`].
pub const MAX_REPRO_DIVERGENCE_TEXT_BYTES: usize = 256;
/// Maximum repeat count accepted by [`ReproRunOfflineReq`].
pub const MAX_REPRO_REPEAT_COUNT: u8 = 10;
/// Maximum canary tokens carried in one [`ReproBundleIngestReq`].
pub const MAX_REPRO_CANARY_TOKENS: usize = 32;
/// Maximum UTF-8 byte length of one canary token.
pub const MAX_REPRO_CANARY_TOKEN_BYTES: usize = 128;
/// Maximum base64 length of an optional serialized [`crate::DeclassificationReceipt`].
pub const MAX_REPRO_DECLASS_RECEIPT_B64_BYTES: usize = 4 * 1024;

/// Canonical outcome classification for an offline `RFC-C1` incident reproducer run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReproOutcome {
    Pending,
    ReproducedRed,
    FixedGreen,
    TapeDiverged,
    TwinInfraDiverged,
    NonDeterministicFlaky,
}

impl ReproOutcome {
    /// Returns the exact SQLite `CHECK` label for this outcome.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::ReproducedRed => "ReproducedRed",
            Self::FixedGreen => "FixedGreen",
            Self::TapeDiverged => "TapeDiverged",
            Self::TwinInfraDiverged => "TwinInfraDiverged",
            Self::NonDeterministicFlaky => "NonDeterministicFlaky",
        }
    }

    /// Parses an exact SQLite `CHECK` label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Pending" => Some(Self::Pending),
            "ReproducedRed" => Some(Self::ReproducedRed),
            "FixedGreen" => Some(Self::FixedGreen),
            "TapeDiverged" => Some(Self::TapeDiverged),
            "TwinInfraDiverged" => Some(Self::TwinInfraDiverged),
            "NonDeterministicFlaky" => Some(Self::NonDeterministicFlaky),
            _ => None,
        }
    }

    /// Returns the default Developer Vocabulary label for six-surface UIs.
    pub const fn dev_label(&self) -> &'static str {
        match self {
            Self::Pending => "waiting to run",
            Self::ReproducedRed => "bug reproduced",
            Self::FixedGreen => "fix verified",
            Self::TapeDiverged => "replay mismatch",
            Self::TwinInfraDiverged => "scrub error",
            Self::NonDeterministicFlaky => "flaky replay",
        }
    }
}

/// Scrubbing posture chosen for one `IncidentBundleV1` (`RFC-C1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScrubMode {
    PseudonymizedEphemeral,
    DeclassifiedPinned,
}

impl ScrubMode {
    /// Returns the exact SQLite `CHECK` label for this scrub mode.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::PseudonymizedEphemeral => "PseudonymizedEphemeral",
            Self::DeclassifiedPinned => "DeclassifiedPinned",
        }
    }

    /// Parses an exact SQLite `CHECK` label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "PseudonymizedEphemeral" => Some(Self::PseudonymizedEphemeral),
            "DeclassifiedPinned" => Some(Self::DeclassifiedPinned),
            _ => None,
        }
    }

    /// Returns the default Developer Vocabulary label.
    pub const fn dev_label(&self) -> &'static str {
        match self {
            Self::PseudonymizedEphemeral => "privacy scrub",
            Self::DeclassifiedPinned => "approved raw slice",
        }
    }
}

/// Summary of captured vs. stubbed boundaries for one sealed reproducer bundle.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FidelityBadge {
    pub captured_boundaries: Vec<String>,
    pub stubbed_boundaries: Vec<String>,
    pub dropped_fields: u32,
    pub airgap_only: bool,
}

impl FidelityBadge {
    /// Validates boundary counts and strips forbidden control/BiDi rejection checks.
    pub fn validate(&self) -> Result<(), String> {
        if self.captured_boundaries.len() > MAX_REPRO_BOUNDARY_ITEMS {
            return Err(alloc::format!(
                "captured_boundaries exceeds {MAX_REPRO_BOUNDARY_ITEMS}"
            ));
        }
        if self.stubbed_boundaries.len() > MAX_REPRO_BOUNDARY_ITEMS {
            return Err(alloc::format!(
                "stubbed_boundaries exceeds {MAX_REPRO_BOUNDARY_ITEMS}"
            ));
        }
        for b in &self.captured_boundaries {
            validate_repro_text(b, MAX_REPRO_DIVERGENCE_TEXT_BYTES, "captured_boundary")?;
        }
        for b in &self.stubbed_boundaries {
            validate_repro_text(b, MAX_REPRO_DIVERGENCE_TEXT_BYTES, "stubbed_boundary")?;
        }
        Ok(())
    }
}

/// First divergence point observed during offline `ReplayTapeV2` replay (*"Why Did It Not Fail?"*).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DivergencePoint {
    pub turn_seq: u64,
    pub span_key: String,
    pub reason: String,
}

impl DivergencePoint {
    /// Validates text bounds and rejects control or BiDi override characters.
    pub fn validate(&self) -> Result<(), String> {
        validate_repro_text(
            &self.span_key,
            MAX_REPRO_DIVERGENCE_TEXT_BYTES,
            "divergence.span_key",
        )?;
        validate_repro_text(
            &self.reason,
            MAX_REPRO_DIVERGENCE_TEXT_BYTES,
            "divergence.reason",
        )?;
        Ok(())
    }
}

/// Ephemeral ingest request for `CMD_REPRO_BUNDLE_INGEST` (`0x0DBC`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReproBundleIngestReq {
    pub trace_id: String,
    pub repo_id: String,
    pub session_id: [u8; 16],
    pub turn_seq: u64,
    pub raw_slice_bytes: Vec<u8>,
    pub scrub_mode: ScrubMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declassification_receipt_b64: Option<String>,
    #[serde(default)]
    pub canary_tokens: Vec<String>,
}

impl ReproBundleIngestReq {
    /// Validates field bounds before quarantine slicing runs.
    pub fn validate(&self) -> Result<(), String> {
        validate_repro_text(&self.trace_id, MAX_REPRO_TRACE_ID_BYTES, "trace_id")?;
        validate_repro_text(&self.repo_id, MAX_REPRO_DIVERGENCE_TEXT_BYTES, "repo_id")?;
        if self.raw_slice_bytes.is_empty() || self.raw_slice_bytes.len() > MAX_REPRO_SLICE_BYTES {
            return Err(alloc::format!(
                "raw_slice_bytes must be 1..={MAX_REPRO_SLICE_BYTES} bytes"
            ));
        }
        if let Some(b64) = &self.declassification_receipt_b64
            && (b64.is_empty() || b64.len() > MAX_REPRO_DECLASS_RECEIPT_B64_BYTES)
        {
            return Err(alloc::format!(
                "declassification_receipt_b64 must be 1..={MAX_REPRO_DECLASS_RECEIPT_B64_BYTES} bytes"
            ));
        }
        if self.scrub_mode == ScrubMode::DeclassifiedPinned
            && self.declassification_receipt_b64.is_none()
        {
            return Err(String::from(
                "DeclassifiedPinned requires declassification_receipt_b64",
            ));
        }
        if self.canary_tokens.len() > MAX_REPRO_CANARY_TOKENS {
            return Err(alloc::format!(
                "canary_tokens exceeds {MAX_REPRO_CANARY_TOKENS}"
            ));
        }
        for tok in &self.canary_tokens {
            if tok.is_empty() || tok.len() > MAX_REPRO_CANARY_TOKEN_BYTES {
                return Err(alloc::format!(
                    "canary token must be 1..={MAX_REPRO_CANARY_TOKEN_BYTES} bytes"
                ));
            }
        }
        Ok(())
    }
}

/// Request payload for `CMD_REPRO_RUN_OFFLINE` (`0x0DBD`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReproRunOfflineReq {
    pub repro_id: [u8; 16],
    pub repeat_count: u8,
}

impl ReproRunOfflineReq {
    /// Rejects `repeat_count == 0` or `> MAX_REPRO_REPEAT_COUNT` (`10`).
    pub fn validate(&self) -> Result<(), String> {
        if self.repeat_count == 0 || self.repeat_count > MAX_REPRO_REPEAT_COUNT {
            return Err(alloc::format!(
                "repeat_count must be 1..={MAX_REPRO_REPEAT_COUNT}"
            ));
        }
        Ok(())
    }
}

/// Read response for `CMD_REPRO_INSPECT` (`0x0DBE`) and mutating repro commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReproInspectResp {
    pub repro_id: [u8; 16],
    pub trace_id: String,
    pub repo_id: String,
    pub linked_turn_id: [u8; 16],
    pub tape_cas_blake3: [u8; 32],
    pub outcome: ReproOutcome,
    pub scrub_mode: ScrubMode,
    pub fidelity: FidelityBadge,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divergence: Option<DivergencePoint>,
    pub proof_decayed: bool,
    pub created_ns: i64,
}

/// Request payload for `CMD_REPRO_SHADOW_REPLAY` (`0x0DBF`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReproShadowReplayReq {
    pub review_id: [u8; 16],
    pub repo_id: String,
    pub base_oid: [u8; 32],
    pub head_oid: [u8; 32],
    pub corpus_tape_digests: Vec<[u8; 32]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intentional_delta_mask: Option<[u8; 32]>,
}

impl ReproShadowReplayReq {
    /// Rejects oversized shadow corpus batches (`> 64` tapes) or invalid `repo_id`.
    pub fn validate(&self) -> Result<(), String> {
        validate_repro_text(&self.repo_id, MAX_REPRO_DIVERGENCE_TEXT_BYTES, "repo_id")?;
        if self.corpus_tape_digests.len() > MAX_SHADOW_CORPUS_TAPES {
            return Err(alloc::format!(
                "corpus_tape_digests exceeds {MAX_SHADOW_CORPUS_TAPES}"
            ));
        }
        Ok(())
    }
}

/// Response payload for `CMD_REPRO_SHADOW_REPLAY` (`0x0DBF`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReproShadowReplayResp {
    pub review_id: [u8; 16],
    pub identical_count: u32,
    pub diverged_count: u32,
    pub infra_error_count: u32,
    pub counterfactual_diff_digest: [u8; 32],
    pub diverged_repro_ids: Vec<[u8; 16]>,
}

/// Validates bounded text fields in `RFC-C1` DTOs against control/BiDi/invisible chars.
pub fn validate_repro_text(raw: &str, max_bytes: usize, field: &str) -> Result<(), String> {
    if raw.is_empty() || raw.len() > max_bytes {
        return Err(alloc::format!("{field} must be 1..={max_bytes} bytes"));
    }
    if raw
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c) || crate::is_bidi_override(c))
    {
        return Err(alloc::format!(
            "{field} contains forbidden control, invisible, or BiDi characters"
        ));
    }
    Ok(())
}

/// Execution provenance label for one recorded turn inside `replay_turns_v2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayExecMode {
    StubReplayed,
    ReExecutedLive,
}

impl ReplayExecMode {
    /// Returns the canonical lowercase SQLite label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::StubReplayed => "stub_replayed",
            Self::ReExecutedLive => "re_executed_live",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "stub_replayed" => Some(Self::StubReplayed),
            "re_executed_live" => Some(Self::ReExecutedLive),
            _ => None,
        }
    }
}

/// One append-only boundary replay record stored in `replay_turns_v2`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayTurnRecordV2 {
    pub turn_id: [u8; 16],
    pub session_id: [u8; 16],
    pub parent_turn_id: Option<[u8; 16]>,
    pub turn_seq: u64,
    pub exec_mode: ReplayExecMode,
    pub worktree_oid: [u8; 32],
    pub tape_cas_digest: [u8; 32],
    pub env_canon_sha256: [u8; 32],
    pub created_ns: i64,
}

/// State machine for pre-injection `shadow_outbox` entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShadowOutboxState {
    Trapped,
    Promoting,
    Promoted,
    Ambiguous,
    Discarded,
}

impl ShadowOutboxState {
    /// Returns the canonical lowercase SQLite label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Trapped => "trapped",
            Self::Promoting => "promoting",
            Self::Promoted => "promoted",
            Self::Ambiguous => "ambiguous",
            Self::Discarded => "discarded",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "trapped" => Some(Self::Trapped),
            "promoting" => Some(Self::Promoting),
            "promoted" => Some(Self::Promoted),
            "ambiguous" => Some(Self::Ambiguous),
            "discarded" => Some(Self::Discarded),
            _ => None,
        }
    }
}

/// One pre-injection external call captured in `shadow_outbox`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowOutboxEntry {
    pub outbox_id: [u8; 16],
    pub session_id: [u8; 16],
    pub branch_id: [u8; 16],
    pub idempotency_key: [u8; 32],
    pub tool_name: String,
    pub mcp_read_only_hint_ignored: bool,
    pub payload_cas_digest: [u8; 32],
    pub payload_blake3: [u8; 32],
    pub state: ShadowOutboxState,
    pub approval_receipt_id: Option<[u8; 16]>,
    pub created_ns: i64,
    pub updated_ns: i64,
}

/// Deterministic zero-LLM header kept outside compacted history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InvariantHeader {
    pub session_id: [u8; 16],
    pub epoch: u64,
    pub active_invariant_ids: Vec<String>,
    pub failed_check_ids: Vec<String>,
    pub policy_denial_ids: Vec<String>,
    pub worktree_oid: [u8; 32],
}

/// Compact zero-LLM handoff packet for cross-family model switches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextIrPacket {
    pub schema_ver: u32,
    pub invariant_header: InvariantHeader,
    pub active_goal: String,
    pub touched_files: Vec<String>,
    pub open_constraints: Vec<String>,
    pub estimated_tokens: u32,
}

/// In-memory prompt-cache prefix lease descriptor with TTL breakeven gating.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KvPrefixLeaseSpec {
    pub lease_id: [u8; 16],
    pub provider_id: String,
    pub model_id: String,
    pub prefix_sha256: [u8; 32],
    pub prefix_tokens: u32,
    pub ttl_secs: u32,
    pub write_premium_bp: u32,
    pub read_discount_bp: u32,
    pub min_cache_tokens: u32,
    pub trust_rank: TrustRank,
    pub isolated_cache_key: bool,
}

impl KvPrefixLeaseSpec {
    /// Computes ceiling breakeven hit rate in basis points: `ceil(w * 10_000 / (w + d))`.
    ///
    /// Returns `10_000` when `w + d == 0`. For `1.25x` write (`w = 2_500`) and `0.10x` read
    /// (`d = 9_000`), this returns `2_174` (`21.74%`).
    pub fn breakeven_hit_rate_bp(&self) -> u32 {
        let w = u64::from(self.write_premium_bp);
        let d = u64::from(self.read_discount_bp);
        let denom = w.saturating_add(d);
        if denom == 0 {
            return 10_000;
        }
        let num = w.saturating_mul(10_000);
        num.div_ceil(denom).min(10_000) as u32
    }

    /// Returns `true` only when cache write economics, token floor, TTL, and taint gates pass.
    pub fn should_admit_cache_write(&self, expected_hit_rate_bp: u32) -> bool {
        if self.trust_rank == TrustRank::UntrustedExternal && !self.isolated_cache_key {
            return false;
        }
        if self.ttl_secs == 0 {
            return false;
        }
        let floor = self.min_cache_tokens.clamp(1_024, 4_096);
        if self.prefix_tokens < floor {
            return false;
        }
        expected_hit_rate_bp > self.breakeven_hit_rate_bp()
    }
}

/// Lifecycle state for a local zero-gradient `VerifyLane 0` AST rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalRuleState {
    Draft,
    Active,
    Quarantined,
}

impl LocalRuleState {
    /// Returns the canonical lowercase label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Quarantined => "quarantined",
        }
    }

    /// Parses a stored label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "draft" => Some(Self::Draft),
            "active" => Some(Self::Active),
            "quarantined" => Some(Self::Quarantined),
            _ => None,
        }
    }
}

/// One deterministic AST guard stored outside the repository in `$XDG_STATE_HOME/srx/rules/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalAstRuleRecord {
    pub rule_id: String,
    pub state: LocalRuleState,
    pub trust_rank: TrustRank,
    pub source_envelope_ids: Vec<[u8; 16]>,
    pub ast_pattern: String,
    pub created_ns: i64,
    pub updated_ns: i64,
}

/// Fail-closed unverified outcome when verification cannot complete within bounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Unverified {
    MutationTimeout {
        lane: String,
        elapsed_ms: u64,
        budget_ms: u64,
    },
    MissingEvidence {
        reason: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_lease(trust_rank: TrustRank, isolated_cache_key: bool) -> KvPrefixLeaseSpec {
        KvPrefixLeaseSpec {
            lease_id: [1u8; 16],
            provider_id: String::from("anthropic"),
            model_id: String::from("claude-sonnet"),
            prefix_sha256: [2u8; 32],
            prefix_tokens: 4_096,
            ttl_secs: DEFAULT_KV_PREFIX_LEASE_TTL_SECS,
            write_premium_bp: 2_500,
            read_discount_bp: 9_000,
            min_cache_tokens: 1_024,
            trust_rank,
            isolated_cache_key,
        }
    }

    #[test]
    fn kv_prefix_lease_breakeven_and_admission_gates() {
        let lease = sample_lease(TrustRank::VerifiedArtifact, false);
        assert_eq!(lease.breakeven_hit_rate_bp(), 2_174);
        assert!(!lease.should_admit_cache_write(2_174));
        assert!(lease.should_admit_cache_write(2_175));

        let mut short_prefix = lease.clone();
        short_prefix.prefix_tokens = 1_023;
        assert!(!short_prefix.should_admit_cache_write(9_000));

        let mut zero_ttl = lease.clone();
        zero_ttl.ttl_secs = 0;
        assert!(!zero_ttl.should_admit_cache_write(9_000));

        let mut zero_rates = lease;
        zero_rates.write_premium_bp = 0;
        zero_rates.read_discount_bp = 0;
        assert_eq!(zero_rates.breakeven_hit_rate_bp(), 10_000);
        assert!(!zero_rates.should_admit_cache_write(10_000));

        let tainted = sample_lease(TrustRank::UntrustedExternal, false);
        assert!(!tainted.should_admit_cache_write(10_000));

        let tainted_isolated = sample_lease(TrustRank::UntrustedExternal, true);
        assert!(tainted_isolated.should_admit_cache_write(5_000));
    }

    #[test]
    fn enum_str_round_trips() {
        for mode in [ReplayExecMode::StubReplayed, ReplayExecMode::ReExecutedLive] {
            assert_eq!(ReplayExecMode::parse_str(mode.as_str()), Some(mode));
        }
        assert_eq!(ReplayExecMode::parse_str("invalid"), None);

        for state in [
            ShadowOutboxState::Trapped,
            ShadowOutboxState::Promoting,
            ShadowOutboxState::Promoted,
            ShadowOutboxState::Ambiguous,
            ShadowOutboxState::Discarded,
        ] {
            assert_eq!(ShadowOutboxState::parse_str(state.as_str()), Some(state));
        }
        assert_eq!(ShadowOutboxState::parse_str("invalid"), None);

        for state in [
            LocalRuleState::Draft,
            LocalRuleState::Active,
            LocalRuleState::Quarantined,
        ] {
            assert_eq!(LocalRuleState::parse_str(state.as_str()), Some(state));
        }
        assert_eq!(LocalRuleState::parse_str("invalid"), None);
    }

    #[cfg(feature = "std")]
    #[test]
    fn dtos_round_trip_and_deny_unknown_fields() {
        let header = InvariantHeader {
            session_id: [3u8; 16],
            epoch: 7,
            active_invariant_ids: alloc::vec![String::from("K-INV-22")],
            failed_check_ids: alloc::vec![],
            policy_denial_ids: alloc::vec![],
            worktree_oid: [4u8; 32],
        };
        let packet = ContextIrPacket {
            schema_ver: 1,
            invariant_header: header,
            active_goal: String::from("harden replay"),
            touched_files: alloc::vec![String::from("crates/srx-proto/src/frontier.rs")],
            open_constraints: alloc::vec![String::from("no raw secrets")],
            estimated_tokens: 256,
        };
        let raw = serde_json::to_string(&packet).unwrap_or_else(|e| panic!("encode: {e}"));
        let decoded: ContextIrPacket =
            serde_json::from_str(&raw).unwrap_or_else(|e| panic!("decode: {e}"));
        assert_eq!(decoded, packet);

        let bad_json = raw.replace("\"schema_ver\":1", "\"schema_ver\":1,\"extra\":true");
        assert!(serde_json::from_str::<ContextIrPacket>(&bad_json).is_err());

        let unverified = Unverified::MutationTimeout {
            lane: String::from("lane2"),
            elapsed_ms: 35_000,
            budget_ms: 30_000,
        };
        let u_raw = serde_json::to_string(&unverified).unwrap_or_else(|e| panic!("encode: {e}"));
        let u_dec: Unverified =
            serde_json::from_str(&u_raw).unwrap_or_else(|e| panic!("decode: {e}"));
        assert_eq!(u_dec, unverified);
    }
}
