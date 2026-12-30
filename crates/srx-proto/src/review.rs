//! ReviewUnit, receipt, semantic conflict, eval runner, and client telemetry wire DTOs (`ADR-0040`).

use crate::frontier::ReplayExecMode;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// ReviewUnit aggregate conflict state aligned with `KERNEL_V15_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConflictState {
    Clean,
    Warn,
    Blocked,
    Unknown,
}

impl ConflictState {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Clean => "Clean",
            Self::Warn => "Warn",
            Self::Blocked => "Blocked",
            Self::Unknown => "Unknown",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Clean" => Some(Self::Clean),
            "Warn" => Some(Self::Warn),
            "Blocked" => Some(Self::Blocked),
            "Unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// Export-graph completeness indicator aligned with `KERNEL_V15_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GraphCompleteness {
    Exact,
    Partial,
    Truncated,
    UnsupportedLang,
}

impl GraphCompleteness {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Exact => "Exact",
            Self::Partial => "Partial",
            Self::Truncated => "Truncated",
            Self::UnsupportedLang => "UnsupportedLang",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Exact" => Some(Self::Exact),
            "Partial" => Some(Self::Partial),
            "Truncated" => Some(Self::Truncated),
            "UnsupportedLang" => Some(Self::UnsupportedLang),
            _ => None,
        }
    }
}

/// Provenance source for a grouped [`IntentGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IntentSource {
    DeterministicAst,
    OptInLlm,
}

/// Conflict detection tier aligned with `KERNEL_V15_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictTier {
    Tier0Merge,
    Tier1Scip,
    Tier2Refinery,
}

impl ConflictTier {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Tier0Merge => "tier0_merge",
            Self::Tier1Scip => "tier1_scip",
            Self::Tier2Refinery => "tier2_refinery",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "tier0_merge" => Some(Self::Tier0Merge),
            "tier1_scip" => Some(Self::Tier1Scip),
            "tier2_refinery" => Some(Self::Tier2Refinery),
            _ => None,
        }
    }
}

/// Conflict severity aligned with `KERNEL_V15_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConflictSeverity {
    Info,
    Warn,
    Block,
}

impl ConflictSeverity {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Warn => "Warn",
            Self::Block => "Block",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Info" => Some(Self::Info),
            "Warn" => Some(Self::Warn),
            "Block" => Some(Self::Block),
            _ => None,
        }
    }
}

/// Lifecycle state for an eval run aligned with `KERNEL_V15_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvalStatus {
    Queued,
    Running,
    PausedCap,
    Completed,
    Failed,
}

impl EvalStatus {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Running => "Running",
            Self::PausedCap => "PausedCap",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Queued" => Some(Self::Queued),
            "Running" => Some(Self::Running),
            "PausedCap" => Some(Self::PausedCap),
            "Completed" => Some(Self::Completed),
            "Failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// Secret-scrubbed command record inside [`ReceiptBlobV1`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScrubbedCmd {
    pub argv: Vec<String>,
    pub exit_code: i32,
    pub duration_ms: u64,
}

/// Aggregated test execution summary inside [`ReceiptBlobV1`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestSummary {
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
    pub duration_ms: u64,
}

/// Cross-worktree semantic conflict snapshot (`semantic_conflict_snapshots`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SemanticConflict {
    pub conflict_id: [u8; 16],
    pub worktree_a: String,
    pub worktree_b: String,
    pub tier: ConflictTier,
    pub symbol_key: String,
    pub severity: ConflictSeverity,
    pub completeness: GraphCompleteness,
    pub resolved_ns: Option<i64>,
}

/// Content-addressed verification receipt payload stored in `srxd` BLAKE3 CAS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptBlobV1 {
    pub receipt_id: [u8; 16],
    pub task_id: [u8; 16],
    pub session_id: [u8; 16],
    pub snapshot_id: [u8; 32],
    pub base_commit: [u8; 32],
    pub diff_blake3: [u8; 32],
    pub trace_ctx: Option<[u8; 24]>,
    pub commands: Vec<ScrubbedCmd>,
    pub test_summary: TestSummary,
    pub semantic_conflicts: Vec<SemanticConflict>,
    pub policy_audit_id: [u8; 16],
    pub cost_usd_micros: u64,
}

/// Deterministically grouped diff intent unit linked to tests and hunks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntentGroup {
    pub group_id: [u8; 16],
    pub module_path: String,
    pub symbol_keys: Vec<String>,
    pub hunk_ids: Vec<String>,
    pub test_paths: Vec<String>,
    pub source: IntentSource,
}

/// Summary row for one `review_units` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewUnitSummary {
    pub review_id: [u8; 16],
    pub task_id: [u8; 16],
    pub change_id: String,
    pub base_commit: [u8; 32],
    pub intent_groups_cas_blake3: [u8; 32],
    pub latest_receipt_blake3: Option<[u8; 32]>,
    pub conflict_state: ConflictState,
    pub graph_completeness: GraphCompleteness,
    pub updated_ns: i64,
}

/// Persisted dismissal record preventing repeated review noise (`review_dismissed_feedback`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DismissedFeedbackRecord {
    pub dismissal_id: [u8; 16],
    pub repo_id: String,
    pub rule_or_finding_id: String,
    pub symbol_fingerprint: [u8; 32],
    pub reason: String,
    pub actor_id: String,
    pub created_ns: i64,
}

/// Launch specification for one deterministic replay evaluation run (`CMD_EVAL_RUN_START`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvalRunSpec {
    pub eval_run_id: [u8; 16],
    pub suite_name: String,
    pub candidate_model: String,
    pub rules_sha256: [u8; 32],
    pub cap_usd_micros: u64,
    pub exec_mode: ReplayExecMode,
    pub wasm_verifier_blake3: Option<[u8; 32]>,
}

/// Final or comparative report emitted for an eval run (`CMD_EVAL_RUN_COMPARE`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvalRunReport {
    pub eval_run_id: [u8; 16],
    pub tasks_total: u32,
    pub tasks_passed: u32,
    pub conflicts_count: u32,
    pub spent_usd_micros: u64,
    pub report_cas_blake3: [u8; 32],
    pub status: EvalStatus,
}

/// Request DTO for `CMD_REVIEW_UNIT_GET`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewUnitIdReq {
    pub review_id: [u8; 16],
}

/// Request DTO for `CMD_REVIEW_UNIT_LIST`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewUnitListReq {
    pub task_id: Option<[u8; 16]>,
    pub limit: u32,
}

/// Response DTO for `CMD_REVIEW_DISMISS_FEEDBACK`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DismissAck {
    pub dismissal_id: [u8; 16],
    pub stored: bool,
}

/// Request DTO for `CMD_REVIEW_CONFLICTS_CHECK`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConflictCheckReq {
    pub worktree_a: String,
    pub worktree_b: String,
}

/// Request DTO for `CMD_RECEIPT_FETCH`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CasDigestReq {
    pub blake3_digest: [u8; 32],
}

/// Request DTO for `CMD_EVAL_RUN_STATUS`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvalRunIdReq {
    pub eval_run_id: [u8; 16],
}

/// Response DTO for `CMD_EVAL_RUN_START` and `CMD_EVAL_RUN_STATUS`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvalRunStatusResp {
    pub eval_run_id: [u8; 16],
    pub status: EvalStatus,
    pub tasks_total: u32,
    pub tasks_passed: u32,
    pub conflicts_count: u32,
    pub resume_cursor: u32,
    pub spent_usd_micros: u64,
    pub cap_usd_micros: u64,
    pub report_cas_blake3: Option<[u8; 32]>,
}

/// Request DTO for `CMD_EVAL_RUN_COMPARE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvalCompareReq {
    pub baseline_run_id: [u8; 16],
    pub candidate_run_id: [u8; 16],
}

/// Peer client telemetry payload for `CMD_CLIENT_TELEMETRY_PUSH`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientTelemetryPush {
    pub peer_id: String,
    pub ffi_panic_total: u64,
    pub gpu_reset_total: u64,
    pub fault_ring_tail: Vec<String>,
    pub recorded_ns: i64,
}

// ============================================================================
// RFC-A (`B3-Review`) proof-carrying ReviewUnit DTOs (`design/review.md`).
// ============================================================================

/// Maximum UTF-8 byte length of a `ReviewReceiptCard::trigger_sentence`.
pub const MAX_TRIGGER_SENTENCE_BYTES: usize = 256;
/// Maximum UTF-8 byte length of a `ReviewReceiptCard::claim_proven`.
pub const MAX_CLAIM_PROVEN_BYTES: usize = 256;
/// Maximum UTF-8 byte length of a `ReviewDisposition` reason string.
pub const MAX_DISPOSITION_REASON_BYTES: usize = 1024;
/// Maximum number of entries in `ReviewReceiptCard::unverified_assumptions`.
pub const MAX_ASSUMPTION_ITEMS: usize = 8;
/// Maximum UTF-8 byte length of one entry in `unverified_assumptions`.
pub const MAX_ASSUMPTION_ITEM_BYTES: usize = 160;
/// Maximum number of `EvidenceRef` entries attached to one `ProofObligation`.
pub const MAX_EVIDENCE_REFS: usize = 32;
/// Maximum number of causal milestone lines inside `CounterexampleCard::state_steps`.
pub const MAX_WALKTHROUGH_STEPS: usize = 5;
/// Maximum UTF-8 byte length of any single string field in a `WalkthroughPayload`.
pub const MAX_WALKTHROUGH_FIELD_BYTES: usize = 4096;
/// Maximum total UTF-8 byte length across all fields in a `WalkthroughPayload`.
pub const MAX_WALKTHROUGH_TOTAL_BYTES: usize = 32 * 1024;
/// Maximum UTF-8 byte length of `ReviewFreezeReq::reason`.
pub const MAX_FREEZE_REASON_BYTES: usize = 256;
/// Maximum `AcceptRisk` time-to-live in nanoseconds (`30` days).
pub const MAX_ACCEPT_RISK_TTL_NS: i64 = 30 * 86_400 * 1_000_000_000;
/// Pending human review load limit (`>= 5` pause new dispatch, `< 5` resume).
pub const MAX_PENDING_HUMAN_REVIEWS: u32 = 5;
/// Canonical `org_policy_state.org_scope` for global review auto-clear freeze state.
pub const AUTOCLEAR_GLOBAL_SCOPE_ID: &str = "autoclear:global";

pub(crate) fn validate_bounded_text(
    raw: &str,
    max_bytes: usize,
    allow_empty: bool,
    err_empty: &'static str,
    err_too_long: &'static str,
    err_chars: &'static str,
) -> Result<(), &'static str> {
    if !allow_empty && raw.trim().is_empty() {
        return Err(err_empty);
    }
    if raw.len() > max_bytes {
        return Err(err_too_long);
    }
    if raw
        .chars()
        .any(|c| (c.is_control() && c != '\n' && c != '\t') || crate::is_invisible_format(c))
    {
        return Err(err_chars);
    }
    Ok(())
}

/// Proof obligation category aligned with `KERNEL_V16_DDL` (`review_unit_proofs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ObligationKind {
    FormatOnly,
    DocsOnly,
    ScipExactRename,
    DeterministicCheck,
    FormalProof,
}

impl ObligationKind {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::FormatOnly => "FormatOnly",
            Self::DocsOnly => "DocsOnly",
            Self::ScipExactRename => "ScipExactRename",
            Self::DeterministicCheck => "DeterministicCheck",
            Self::FormalProof => "FormalProof",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "FormatOnly" => Some(Self::FormatOnly),
            "DocsOnly" => Some(Self::DocsOnly),
            "ScipExactRename" => Some(Self::ScipExactRename),
            "DeterministicCheck" => Some(Self::DeterministicCheck),
            "FormalProof" => Some(Self::FormalProof),
            _ => None,
        }
    }
}

/// Origin category for one [`EvidenceRef`] entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvidenceRefKind {
    Lane0Mechanical,
    ScipGraph,
    FormalProof,
    DeterministicWitness,
    ContractCheck,
    CounterfactualReplay,
}

impl EvidenceRefKind {
    /// Returns the canonical string label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Lane0Mechanical => "Lane0Mechanical",
            Self::ScipGraph => "ScipGraph",
            Self::FormalProof => "FormalProof",
            Self::DeterministicWitness => "DeterministicWitness",
            Self::ContractCheck => "ContractCheck",
            Self::CounterfactualReplay => "CounterfactualReplay",
        }
    }

    /// Parses a canonical string label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Lane0Mechanical" => Some(Self::Lane0Mechanical),
            "ScipGraph" => Some(Self::ScipGraph),
            "FormalProof" => Some(Self::FormalProof),
            "DeterministicWitness" => Some(Self::DeterministicWitness),
            "ContractCheck" => Some(Self::ContractCheck),
            "CounterfactualReplay" => Some(Self::CounterfactualReplay),
            _ => None,
        }
    }
}

/// Verification status of one [`EvidenceRef`] entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvidenceRefStatus {
    Passed,
    Failed,
    CounterexampleFound,
    Incomplete,
    Pending,
}

impl EvidenceRefStatus {
    /// Returns the canonical string label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Passed => "Passed",
            Self::Failed => "Failed",
            Self::CounterexampleFound => "CounterexampleFound",
            Self::Incomplete => "Incomplete",
            Self::Pending => "Pending",
        }
    }

    /// Parses a canonical string label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Passed" => Some(Self::Passed),
            "Failed" => Some(Self::Failed),
            "CounterexampleFound" => Some(Self::CounterexampleFound),
            "Incomplete" => Some(Self::Incomplete),
            "Pending" => Some(Self::Pending),
            _ => None,
        }
    }
}

/// Shared `L0` evidence pointer (`RFC-A`, `RFC-B`, `RFC-C1`, `RFC-C2`, Pillar 4).
///
/// `counterfactual_diff_digest` ships upfront because Sharbh RPC uses positional `postcard`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRef {
    pub kind: EvidenceRefKind,
    pub blake3_digest: [u8; 32],
    pub producer_tier: u8,
    pub status: EvidenceRefStatus,
    #[serde(default)]
    pub counterfactual_diff_digest: Option<[u8; 32]>,
}

/// One typed proof obligation attached to a `ReviewUnit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProofObligation {
    pub obligation_id: [u8; 16],
    pub kind: ObligationKind,
    pub scope_symbol: String,
    pub satisfied: bool,
    pub evidence_refs: Vec<EvidenceRef>,
    pub assumption_summary: String,
}

impl ProofObligation {
    /// Validates `evidence_refs` bounds and text cleanliness.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.evidence_refs.len() > MAX_EVIDENCE_REFS {
            return Err("evidence_refs exceeds MAX_EVIDENCE_REFS");
        }
        validate_bounded_text(
            &self.scope_symbol,
            MAX_TRIGGER_SENTENCE_BYTES,
            false,
            "scope_symbol must be non-empty",
            "scope_symbol exceeds MAX_TRIGGER_SENTENCE_BYTES",
            "scope_symbol contains forbidden control or invisible characters",
        )?;
        validate_bounded_text(
            &self.assumption_summary,
            MAX_TRIGGER_SENTENCE_BYTES,
            true,
            "",
            "assumption_summary exceeds MAX_TRIGGER_SENTENCE_BYTES",
            "assumption_summary contains forbidden control or invisible characters",
        )
    }
}

/// Discrete explainable review risk tier aligned with `KERNEL_V16_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ReviewTier {
    AutoVerified,
    StandardReview,
    WalkthroughRequired,
}

impl ReviewTier {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::AutoVerified => "AutoVerified",
            Self::StandardReview => "StandardReview",
            Self::WalkthroughRequired => "WalkthroughRequired",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "AutoVerified" => Some(Self::AutoVerified),
            "StandardReview" => Some(Self::StandardReview),
            "WalkthroughRequired" => Some(Self::WalkthroughRequired),
            _ => None,
        }
    }
}

/// Explicit human disposition recorded via `CMD_REVIEW_DECIDE` (`RFC-A` Phase A1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ReviewDisposition {
    FixCode,
    AcceptRisk {
        reason: String,
        expires_ns: i64,
    },
    BatchApprove,
    BreakGlass {
        reason: String,
    },
    NarrowPrecondition {
        contract_batch_id: [u8; 16],
        reason: String,
        precondition_digest: [u8; 32],
    },
}

impl ReviewDisposition {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::FixCode => "FixCode",
            Self::AcceptRisk { .. } => "AcceptRisk",
            Self::BatchApprove => "BatchApprove",
            Self::BreakGlass { .. } => "BreakGlass",
            Self::NarrowPrecondition { .. } => "NarrowPrecondition",
        }
    }

    /// Validates reason bounds and `AcceptRisk` TTL invariants.
    pub fn validate(&self, now_ns: Option<i64>) -> Result<(), &'static str> {
        match self {
            Self::FixCode | Self::BatchApprove => Ok(()),
            Self::AcceptRisk { reason, expires_ns } => {
                validate_bounded_text(
                    reason,
                    MAX_DISPOSITION_REASON_BYTES,
                    false,
                    "AcceptRisk reason must be non-empty",
                    "AcceptRisk reason exceeds MAX_DISPOSITION_REASON_BYTES",
                    "AcceptRisk reason contains forbidden control or invisible characters",
                )?;
                if let Some(now) = now_ns {
                    if *expires_ns <= now {
                        return Err("AcceptRisk expires_ns must be in the future");
                    }
                    if expires_ns.saturating_sub(now) > MAX_ACCEPT_RISK_TTL_NS {
                        return Err("AcceptRisk expires_ns exceeds 30-day maximum TTL");
                    }
                }
                Ok(())
            }
            Self::BreakGlass { reason } => validate_bounded_text(
                reason,
                MAX_DISPOSITION_REASON_BYTES,
                false,
                "BreakGlass reason must be non-empty",
                "BreakGlass reason exceeds MAX_DISPOSITION_REASON_BYTES",
                "BreakGlass reason contains forbidden control or invisible characters",
            ),
            Self::NarrowPrecondition {
                contract_batch_id,
                reason,
                precondition_digest,
            } => {
                if *contract_batch_id == [0u8; 16] {
                    return Err("NarrowPrecondition contract_batch_id must be non-zero");
                }
                if *precondition_digest == [0u8; 32] {
                    return Err("NarrowPrecondition precondition_digest must be non-zero");
                }
                validate_bounded_text(
                    reason,
                    MAX_DISPOSITION_REASON_BYTES,
                    false,
                    "NarrowPrecondition reason must be non-empty",
                    "NarrowPrecondition reason exceeds MAX_DISPOSITION_REASON_BYTES",
                    "NarrowPrecondition reason contains forbidden control or invisible characters",
                )
            }
        }
    }
}

/// Compact `1–2` line proof receipt shown for every review item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewReceiptCard {
    pub review_id: [u8; 16],
    pub tier: ReviewTier,
    pub trigger_sentence: String,
    pub claim_proven: String,
    pub unverified_assumptions: Vec<String>,
    pub batch_approval_required: bool,
    pub policy_epoch: u64,
    pub effective_frozen: bool,
}

impl ReviewReceiptCard {
    /// Validates receipt byte lengths and item counts.
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_bounded_text(
            &self.trigger_sentence,
            MAX_TRIGGER_SENTENCE_BYTES,
            false,
            "trigger_sentence must be non-empty",
            "trigger_sentence exceeds MAX_TRIGGER_SENTENCE_BYTES",
            "trigger_sentence contains forbidden control or invisible characters",
        )?;
        validate_bounded_text(
            &self.claim_proven,
            MAX_CLAIM_PROVEN_BYTES,
            true,
            "",
            "claim_proven exceeds MAX_CLAIM_PROVEN_BYTES",
            "claim_proven contains forbidden control or invisible characters",
        )?;
        if self.unverified_assumptions.len() > MAX_ASSUMPTION_ITEMS {
            return Err("unverified_assumptions exceeds MAX_ASSUMPTION_ITEMS");
        }
        for item in &self.unverified_assumptions {
            validate_bounded_text(
                item,
                MAX_ASSUMPTION_ITEM_BYTES,
                false,
                "unverified_assumptions item must be non-empty",
                "unverified_assumptions item exceeds MAX_ASSUMPTION_ITEM_BYTES",
                "unverified_assumptions item contains forbidden control or invisible characters",
            )?;
        }
        Ok(())
    }
}

/// Deterministic `< 30 s` failure walkthrough grounded in a `Bucket::Deterministic` witness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CounterexampleCard {
    pub card_id: [u8; 16],
    pub concrete_input: String,
    pub state_steps: Vec<String>,
    pub expected: String,
    pub actual: String,
    pub replay_argv: Vec<String>,
    pub anchor_digest: [u8; 32],
}

impl CounterexampleCard {
    /// Returns the summed UTF-8 byte length across all string fields.
    pub fn total_text_bytes(&self) -> usize {
        self.concrete_input
            .len()
            .saturating_add(self.expected.len())
            .saturating_add(self.actual.len())
            .saturating_add(self.state_steps.iter().map(String::len).sum::<usize>())
            .saturating_add(self.replay_argv.iter().map(String::len).sum::<usize>())
    }

    /// Validates step count, per-field caps, total byte cap, and clean characters.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.state_steps.len() > MAX_WALKTHROUGH_STEPS {
            return Err("state_steps exceeds MAX_WALKTHROUGH_STEPS (5)");
        }
        validate_bounded_text(
            &self.concrete_input,
            MAX_WALKTHROUGH_FIELD_BYTES,
            false,
            "concrete_input must be non-empty",
            "concrete_input exceeds MAX_WALKTHROUGH_FIELD_BYTES",
            "concrete_input contains forbidden control or invisible characters",
        )?;
        validate_bounded_text(
            &self.expected,
            MAX_WALKTHROUGH_FIELD_BYTES,
            true,
            "",
            "expected exceeds MAX_WALKTHROUGH_FIELD_BYTES",
            "expected contains forbidden control or invisible characters",
        )?;
        validate_bounded_text(
            &self.actual,
            MAX_WALKTHROUGH_FIELD_BYTES,
            true,
            "",
            "actual exceeds MAX_WALKTHROUGH_FIELD_BYTES",
            "actual contains forbidden control or invisible characters",
        )?;
        for step in &self.state_steps {
            validate_bounded_text(
                step,
                MAX_WALKTHROUGH_FIELD_BYTES,
                false,
                "state_steps entry must be non-empty",
                "state_steps entry exceeds MAX_WALKTHROUGH_FIELD_BYTES",
                "state_steps entry contains forbidden control or invisible characters",
            )?;
        }
        for arg in &self.replay_argv {
            validate_bounded_text(
                arg,
                MAX_WALKTHROUGH_FIELD_BYTES,
                false,
                "replay_argv entry must be non-empty",
                "replay_argv entry exceeds MAX_WALKTHROUGH_FIELD_BYTES",
                "replay_argv entry contains forbidden control or invisible characters",
            )?;
        }
        if self.total_text_bytes() > MAX_WALKTHROUGH_TOTAL_BYTES {
            return Err("CounterexampleCard exceeds MAX_WALKTHROUGH_TOTAL_BYTES");
        }
        Ok(())
    }
}

/// Inline walkthrough payload returned in `ReviewProofGetResp` (`CMD_REVIEW_PROOF_GET`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WalkthroughPayload {
    Counterexample(CounterexampleCard),
    EscalationPath {
        entry_symbol: String,
        protected_root: Option<String>,
        call_chain_summary: String,
        missing_edge_reason: String,
    },
}

impl WalkthroughPayload {
    /// Validates payload size caps and clean character invariants.
    pub fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::Counterexample(card) => card.validate(),
            Self::EscalationPath {
                entry_symbol,
                protected_root,
                call_chain_summary,
                missing_edge_reason,
            } => {
                validate_bounded_text(
                    entry_symbol,
                    MAX_WALKTHROUGH_FIELD_BYTES,
                    false,
                    "entry_symbol must be non-empty",
                    "entry_symbol exceeds MAX_WALKTHROUGH_FIELD_BYTES",
                    "entry_symbol contains forbidden control or invisible characters",
                )?;
                if let Some(root) = protected_root {
                    validate_bounded_text(
                        root,
                        MAX_WALKTHROUGH_FIELD_BYTES,
                        false,
                        "protected_root must be non-empty",
                        "protected_root exceeds MAX_WALKTHROUGH_FIELD_BYTES",
                        "protected_root contains forbidden control or invisible characters",
                    )?;
                }
                validate_bounded_text(
                    call_chain_summary,
                    MAX_WALKTHROUGH_FIELD_BYTES,
                    true,
                    "",
                    "call_chain_summary exceeds MAX_WALKTHROUGH_FIELD_BYTES",
                    "call_chain_summary contains forbidden control or invisible characters",
                )?;
                validate_bounded_text(
                    missing_edge_reason,
                    MAX_WALKTHROUGH_FIELD_BYTES,
                    false,
                    "missing_edge_reason must be non-empty",
                    "missing_edge_reason exceeds MAX_WALKTHROUGH_FIELD_BYTES",
                    "missing_edge_reason contains forbidden control or invisible characters",
                )?;
                let total = entry_symbol
                    .len()
                    .saturating_add(protected_root.as_ref().map_or(0, String::len))
                    .saturating_add(call_chain_summary.len())
                    .saturating_add(missing_edge_reason.len());
                if total > MAX_WALKTHROUGH_TOTAL_BYTES {
                    return Err("EscalationPath exceeds MAX_WALKTHROUGH_TOTAL_BYTES");
                }
                Ok(())
            }
        }
    }
}

/// Request DTO for `CMD_REVIEW_PROOF_GET` (`0x0DD9`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewProofGetReq {
    pub review_id: [u8; 16],
}

/// Response DTO for `CMD_REVIEW_PROOF_GET` (`0x0DD9`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewProofGetResp {
    pub receipt: ReviewReceiptCard,
    pub obligations: Vec<ProofObligation>,
    pub walkthrough: Option<WalkthroughPayload>,
    pub walkthrough_cas_blake3: Option<[u8; 32]>,
    pub global_epoch: u64,
    pub repo_epoch: u64,
    pub proof_bundle_blake3: [u8; 32],
    pub wave_digest: [u8; 32],
}

/// Request DTO for `CMD_REVIEW_DECIDE` (`0x0DDA`) carrying optimistic CAS preconditions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewDecideReq {
    pub review_id: [u8; 16],
    pub disposition: ReviewDisposition,
    pub expected_global_epoch: u64,
    pub expected_repo_epoch: u64,
    pub expected_tier: ReviewTier,
    pub expected_proof_bundle_blake3: [u8; 32],
    pub expected_wave_digest: [u8; 32],
}

impl ReviewDecideReq {
    /// Validates disposition fields and optional `AcceptRisk` TTL bound.
    pub fn validate(&self, now_ns: Option<i64>) -> Result<(), &'static str> {
        self.disposition.validate(now_ns)
    }
}

/// Request DTO for `CMD_REVIEW_FREEZE_AUTOCLEAR` (`0x0DDB`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewFreezeReq {
    pub scope_id: String,
    pub reason: String,
}

impl ReviewFreezeReq {
    /// Validates canonical `autoclear:` scope and bounded non-empty reason text.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.scope_id != AUTOCLEAR_GLOBAL_SCOPE_ID
            && !self
                .scope_id
                .strip_prefix("autoclear:")
                .is_some_and(|rest| !rest.is_empty() && rest.len() <= 118)
        {
            return Err("scope_id must be autoclear:global or autoclear:<repo_id>");
        }
        if self
            .scope_id
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err("scope_id contains forbidden control or invisible characters");
        }
        validate_bounded_text(
            &self.reason,
            MAX_FREEZE_REASON_BYTES,
            false,
            "freeze reason must be non-empty",
            "freeze reason exceeds MAX_FREEZE_REASON_BYTES",
            "freeze reason contains forbidden control or invisible characters",
        )
    }
}

/// Response DTO for `CMD_REVIEW_QUEUE_STATUS` (`0x0DDD`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewQueueStatusResp {
    pub repo_id: String,
    pub pending_human_count: u32,
    pub max_pending_human: u32,
    pub dispatch_paused: bool,
    pub global_epoch: u64,
    pub repo_epoch: u64,
    pub effective_frozen: bool,
    pub auto_merge_allowed: bool,
}
