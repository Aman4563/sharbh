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
