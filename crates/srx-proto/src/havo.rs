//! Lexicographic HAVO, taste prior, and unweighted future-cost badge wire DTOs (`RFC-H1`).

use crate::review::{GraphCompleteness, ObligationKind, ReviewProofGetResp, ReviewTier};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Maximum number of taste priors returned by one `CMD_TASTE_PRIOR_LIST` call.
pub const MAX_TASTE_LIST: usize = 256;

/// Maximum UTF-8 byte length of a `decision_key` in `taste_priors`.
pub const MAX_TASTE_KEY_BYTES: usize = 128;

/// Maximum UTF-8 byte length of a `default_value` in `taste_priors`.
pub const MAX_TASTE_VALUE_BYTES: usize = 128;

/// Maximum number of persisted `taste_priors` rows per repository.
pub const MAX_TASTE_PRIORS_PER_REPO: usize = 1_024;

/// Maximum number of `havo_attention_rollups` rows scanned by `query_havo_summary`.
pub const MAX_HAVO_SUMMARY_ROWS: usize = 50_000;

/// Session delivery posture controlling `Lane 0` `Checkers-First` enforcement (`RFC-H1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DeliveryMode {
    Scratch,
    #[default]
    Verified,
}

impl DeliveryMode {
    /// Returns the canonical label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Scratch => "Scratch",
            Self::Verified => "Verified",
        }
    }

    /// Parses a canonical label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Scratch" | "scratch" => Some(Self::Scratch),
            "Verified" | "verified" => Some(Self::Verified),
            _ => None,
        }
    }
}

/// Logical task category governing `Checkers-First` enforcement (`RFC-H1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TaskKind {
    #[default]
    Feature,
    Refactor,
    Bugfix,
    Regression,
}

impl TaskKind {
    /// Returns the canonical label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Feature => "Feature",
            Self::Refactor => "Refactor",
            Self::Bugfix => "Bugfix",
            Self::Regression => "Regression",
        }
    }

    /// Parses a canonical label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Feature" | "feature" => Some(Self::Feature),
            "Refactor" | "refactor" => Some(Self::Refactor),
            "Bugfix" | "bugfix" => Some(Self::Bugfix),
            "Regression" | "regression" => Some(Self::Regression),
            _ => None,
        }
    }
}

/// Surface that originated a `HAVO` attention sample (`KERNEL_V21_DDL`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HavoSurface {
    Cli,
    Tui,
    Desktop,
    WebZeroJs,
}

impl HavoSurface {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Cli => "Cli",
            Self::Tui => "Tui",
            Self::Desktop => "Desktop",
            Self::WebZeroJs => "WebZeroJs",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Cli" => Some(Self::Cli),
            "Tui" => Some(Self::Tui),
            "Desktop" => Some(Self::Desktop),
            "WebZeroJs" => Some(Self::WebZeroJs),
            _ => None,
        }
    }
}

/// Reversibility classification governing silent defaults vs. prompt batching (`RFC-H1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Reversibility {
    Reversible,
    HardToReverse,
}

impl Reversibility {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Reversible => "Reversible",
            Self::HardToReverse => "HardToReverse",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Reversible" => Some(Self::Reversible),
            "HardToReverse" => Some(Self::HardToReverse),
            _ => None,
        }
    }

    /// Returns the more restrictive classification of `self` and `other`.
    pub const fn max_restrictive(self, other: Self) -> Self {
        match (self, other) {
            (Self::Reversible, Self::Reversible) => Self::Reversible,
            _ => Self::HardToReverse,
        }
    }
}

/// Recorded human feedback event kind on a `taste_priors` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TasteEventKind {
    Accept,
    Reject,
    UndoToast,
}

impl TasteEventKind {
    /// Returns the canonical label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Accept => "Accept",
            Self::Reject => "Reject",
            Self::UndoToast => "UndoToast",
        }
    }

    /// Parses a canonical label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Accept" => Some(Self::Accept),
            "Reject" => Some(Self::Reject),
            "UndoToast" => Some(Self::UndoToast),
            _ => None,
        }
    }
}

/// Administrative mutation action on repository `taste_priors` (`0x0DF4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TasteMutateAction {
    PinRule,
    Forget,
    ResetAll,
}

impl TasteMutateAction {
    /// Returns the canonical label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::PinRule => "PinRule",
            Self::Forget => "Forget",
            Self::ResetAll => "ResetAll",
        }
    }

    /// Parses a canonical label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "PinRule" => Some(Self::PinRule),
            "Forget" => Some(Self::Forget),
            "ResetAll" => Some(Self::ResetAll),
            _ => None,
        }
    }
}

/// Override disposition recorded on a `havo_attention_rollups` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum OverrideKind {
    #[default]
    None,
    AcceptRisk,
    BreakGlass,
    Unfreeze,
}

impl OverrideKind {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::None => "None",
            Self::AcceptRisk => "AcceptRisk",
            Self::BreakGlass => "BreakGlass",
            Self::Unfreeze => "Unfreeze",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "None" => Some(Self::None),
            "AcceptRisk" => Some(Self::AcceptRisk),
            "BreakGlass" => Some(Self::BreakGlass),
            "Unfreeze" => Some(Self::Unfreeze),
            _ => None,
        }
    }
}

/// Severity of a post-merge escaped defect recorded via `CMD_HAVO_ESCAPE_RECORD` (`0x0DF5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EscapeSeverity {
    P0,
    P1,
}

impl EscapeSeverity {
    /// Returns the canonical label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::P0 => "P0",
            Self::P1 => "P1",
        }
    }

    /// Parses a canonical label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "P0" => Some(Self::P0),
            "P1" => Some(Self::P1),
            _ => None,
        }
    }
}

/// Request DTO for `CMD_HAVO_SUMMARY_GET` (`0x0DF0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HavoSummaryReq {
    pub repo_id: String,
    pub window_days: u16,
}

/// Response DTO for `CMD_HAVO_SUMMARY_GET` (`0x0DF0`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HavoSummaryResp {
    pub median_active_review_ms: Option<u64>,
    pub mean_interrupts: Option<f64>,
    pub median_interrupts: Option<u64>,
    pub interactive_coverage_ratio: f64,
    pub web_zero_js_count: u64,
    pub policy_approvals_shown: u64,
    pub p03_bypasses: u64,
    pub probabilistic_overrides: u64,
    pub p0_p1_escapes: u64,
    pub truncated: bool,
}

/// Request DTO for `CMD_HAVO_SAMPLE_REPORT` (`0x0DF1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HavoSampleReportReq {
    pub source_event_id: [u8; 16],
    pub task_id: [u8; 16],
    pub change_id: [u8; 16],
    pub session_id: [u8; 16],
    pub review_id: Option<[u8; 16]>,
    pub repo_id: String,
    pub surface: HavoSurface,
    pub obligation_kind: ObligationKind,
    pub tier: ReviewTier,
    pub active_review_ms: u64,
    pub human_wait_ms: u64,
    pub prompt_interrupts: u16,
    pub policy_approvals_shown: u16,
    pub assumptions_overridden: u16,
    pub override_kind: OverrideKind,
    pub cost_micro_usd: u64,
    pub verified_outcome_digest: Option<[u8; 32]>,
}

/// Response DTO for `CMD_HAVO_SAMPLE_REPORT` (`0x0DF1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HavoSampleReportResp {
    pub deduped: bool,
}

/// Request DTO for `CMD_HAVO_ESCAPE_RECORD` (`0x0DF5`, `Admin` only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HavoEscapeRecordReq {
    pub source_event_id: [u8; 16],
    pub repo_id: String,
    pub review_id: [u8; 16],
    pub severity: EscapeSeverity,
    pub reason: String,
    pub escape_incident_id: String,
}

/// Response DTO for `CMD_HAVO_ESCAPE_RECORD` (`0x0DF5`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HavoEscapeRecordResp {
    pub deduped: bool,
    pub breaker_tripped: bool,
}

/// Materialized `taste_priors` row returned by `CMD_TASTE_PRIOR_LIST` (`0x0DF2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TastePriorV1 {
    pub decision_key: String,
    pub default_value: String,
    pub reversibility: Reversibility,
    pub accept_count: u64,
    pub reject_count: u64,
    pub pinned_rule_id: Option<String>,
    pub forgotten_ns: Option<i64>,
    pub reset_epoch: u64,
    pub updated_ns: i64,
}

/// Request DTO for `CMD_TASTE_PRIOR_LIST` (`0x0DF2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TastePriorListReq {
    pub repo_root_hash: [u8; 32],
    pub include_forgotten: bool,
    pub limit: u16,
}

/// Response DTO for `CMD_TASTE_PRIOR_LIST` (`0x0DF2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TastePriorListResp {
    pub reset_epoch: u64,
    pub items: Vec<TastePriorV1>,
}

/// Request DTO for `CMD_TASTE_EVENT_RECORD` (`0x0DF3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TasteEventRecordReq {
    pub repo_root_hash: [u8; 32],
    pub source_event_id: [u8; 16],
    pub session_id: [u8; 16],
    pub decision_key: String,
    pub default_value: String,
    pub obligation_kind: Option<ObligationKind>,
    pub ast_category_ref: Option<[u8; 32]>,
    pub kind: TasteEventKind,
    pub expected_reset_epoch: u64,
}

/// Response DTO for `CMD_TASTE_EVENT_RECORD` (`0x0DF3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TasteEventRecordResp {
    pub deduped: bool,
    pub accept_count: u64,
    pub reject_count: u64,
    pub reset_epoch: u64,
}

/// Request DTO for `CMD_TASTE_PRIOR_MUTATE` (`0x0DF4`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TastePriorMutateReq {
    pub repo_root_hash: [u8; 32],
    pub decision_key: Option<String>,
    pub pinned_rule_id: Option<String>,
    pub action: TasteMutateAction,
    pub expected_reset_epoch: u64,
}

/// Response DTO for `CMD_TASTE_PRIOR_MUTATE` (`0x0DF4`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TastePriorMutateResp {
    pub reset_epoch: u64,
    pub audit_event_id: [u8; 16],
}

/// Unweighted future-cost badges computed once inside the `RFC-A` proof producer (`RFC-H1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FutureCostBadgesV1 {
    pub reverse_fan_out: u32,
    pub reverse_truncated: bool,
    pub graph_completeness: GraphCompleteness,
    pub churn_30d: Option<u32>,
}

/// Extended `CMD_REVIEW_PROOF_GET` (`0x0DD9`) response negotiated via `EXT_CAP_HAVO_V1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewProofGetV2Resp {
    pub v1: ReviewProofGetResp,
    pub future_cost: Option<FutureCostBadgesV1>,
}
