//! Verified execution, hybrid context engine, and local rule wire DTOs (`ADR-0038`).

use crate::TrustRank;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Default TTL matching 5-minute provider prompt-cache windows (`ADR-0038`).
pub const DEFAULT_KV_PREFIX_LEASE_TTL_SECS: u32 = 300;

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
