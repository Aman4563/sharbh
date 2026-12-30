//! Cross-repo contract batch, skew matrix, and Expand-Migrate-Contract DAG wire DTOs (`RFC-B`).

use crate::review::{EvidenceRef, validate_bounded_text};
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Maximum number of repositories in one cross-repo contract batch.
pub const MAX_CONTRACT_REPOS: usize = 16;

/// Maximum number of dependency edges across repositories in one batch.
pub const MAX_CONTRACT_STAGE_EDGES: usize = 64;

/// Maximum UTF-8 byte length of a contract repo or target name.
pub const MAX_CONTRACT_TARGET_NAME_BYTES: usize = 128;

/// Maximum UTF-8 byte length of a contract batch summary.
pub const MAX_CONTRACT_SUMMARY_BYTES: usize = 512;

/// Maximum UTF-8 byte length of an ephemeral Cargo `[patch]` overlay TOML document.
pub const MAX_CONTRACT_OVERLAY_TOML_BYTES: usize = 16 * 1024;

/// Maximum number of argv elements in a generic `VerifierBackend` command.
pub const MAX_CONTRACT_COMMAND_ARGS: usize = 32;

/// Maximum UTF-8 byte length of one argv element.
pub const MAX_CONTRACT_ARG_BYTES: usize = 512;

/// Maximum UTF-8 byte length of a revert or disposition reason string.
pub const MAX_CONTRACT_REASON_BYTES: usize = 1024;

/// Maximum UTF-8 byte length of a repository relative path.
pub const MAX_CONTRACT_REL_PATH_BYTES: usize = 256;

/// Maximum UTF-8 byte length of a Git target branch name.
pub const MAX_CONTRACT_BRANCH_BYTES: usize = 256;

/// Required prefix for contract staging references.
pub const CONTRACT_STAGING_REF_PREFIX: &str = "refs/heads/srx-contract/";

/// Blast-radius label when no repository in the batch has landed.
pub const BLAST_RADIUS_REVERSIBLE: &str = "Unmerged PR Set [Reversible]";

/// Blast-radius label when at least one repository in the batch has landed.
pub const BLAST_RADIUS_COMPENSATING: &str =
    "Merged/Deployed/Schema [Compensating Action Required — Non-Atomic]";

/// Priority contract verification target aligned with `KERNEL_V17_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContractTargetKind {
    OpenApi,
    Protobuf,
    CargoPatchOverlay,
    GenericCommand,
}

impl ContractTargetKind {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::OpenApi => "OpenApi",
            Self::Protobuf => "Protobuf",
            Self::CargoPatchOverlay => "CargoPatchOverlay",
            Self::GenericCommand => "GenericCommand",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "OpenApi" => Some(Self::OpenApi),
            "Protobuf" => Some(Self::Protobuf),
            "CargoPatchOverlay" => Some(Self::CargoPatchOverlay),
            "GenericCommand" => Some(Self::GenericCommand),
            _ => None,
        }
    }
}

/// Stage in the 3-stage `Expand -> Migrate -> Contract` rollout DAG aligned with `KERNEL_V17_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContractStage {
    Expand,
    Migrate,
    Contract,
}

impl ContractStage {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Expand => "Expand",
            Self::Migrate => "Migrate",
            Self::Contract => "Contract",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Expand" => Some(Self::Expand),
            "Migrate" => Some(Self::Migrate),
            "Contract" => Some(Self::Contract),
            _ => None,
        }
    }
}

/// Lifecycle state of a contract batch aligned with `KERNEL_V17_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContractBatchState {
    Draft,
    Verifying,
    Verified,
    Expanding,
    Migrating,
    Contracting,
    Landed,
    Blocked,
    Reverting,
    Reverted,
    Compensated,
}

impl ContractBatchState {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Verifying => "Verifying",
            Self::Verified => "Verified",
            Self::Expanding => "Expanding",
            Self::Migrating => "Migrating",
            Self::Contracting => "Contracting",
            Self::Landed => "Landed",
            Self::Blocked => "Blocked",
            Self::Reverting => "Reverting",
            Self::Reverted => "Reverted",
            Self::Compensated => "Compensated",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Draft" => Some(Self::Draft),
            "Verifying" => Some(Self::Verifying),
            "Verified" => Some(Self::Verified),
            "Expanding" => Some(Self::Expanding),
            "Migrating" => Some(Self::Migrating),
            "Contracting" => Some(Self::Contracting),
            "Landed" => Some(Self::Landed),
            "Blocked" => Some(Self::Blocked),
            "Reverting" => Some(Self::Reverting),
            "Reverted" => Some(Self::Reverted),
            "Compensated" => Some(Self::Compensated),
            _ => None,
        }
    }
}

/// Per-repository state inside one contract batch aligned with `KERNEL_V17_DDL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContractRepoState {
    Pending,
    OverlayPassed,
    OverlayFailed,
    StagingReady,
    Landed,
    ConflictWaiting,
    RevertReady,
    Reverted,
    Compensated,
}

impl ContractRepoState {
    /// Returns the canonical SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::OverlayPassed => "OverlayPassed",
            Self::OverlayFailed => "OverlayFailed",
            Self::StagingReady => "StagingReady",
            Self::Landed => "Landed",
            Self::ConflictWaiting => "ConflictWaiting",
            Self::RevertReady => "RevertReady",
            Self::Reverted => "Reverted",
            Self::Compensated => "Compensated",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "Pending" => Some(Self::Pending),
            "OverlayPassed" => Some(Self::OverlayPassed),
            "OverlayFailed" => Some(Self::OverlayFailed),
            "StagingReady" => Some(Self::StagingReady),
            "Landed" => Some(Self::Landed),
            "ConflictWaiting" => Some(Self::ConflictWaiting),
            "RevertReady" => Some(Self::RevertReady),
            "Reverted" => Some(Self::Reverted),
            "Compensated" => Some(Self::Compensated),
            _ => None,
        }
    }
}

fn validate_contract_id(
    raw: &str,
    max_bytes: usize,
    label: &'static str,
) -> Result<(), &'static str> {
    if raw.is_empty() || raw.len() > max_bytes {
        return Err(label);
    }
    if raw
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err("identifier contains forbidden control or invisible characters");
    }
    Ok(())
}

/// Validates a relative repository path against traversal, absolute prefixes, and control chars.
pub fn validate_contract_rel_path(raw: &str) -> Result<(), &'static str> {
    validate_contract_id(
        raw,
        MAX_CONTRACT_REL_PATH_BYTES,
        "repo_rel_path must be 1..=256 bytes",
    )?;
    if raw.starts_with('/') || raw.starts_with('\\') || raw.contains('\\') {
        return Err("repo_rel_path must be a relative POSIX path");
    }
    if raw
        .split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err("repo_rel_path must not contain traversal or empty segments");
    }
    Ok(())
}

/// Validates a Git branch name against whitespace, control chars, traversal, and ref syntax traps.
pub fn validate_contract_branch_name(raw: &str) -> Result<(), &'static str> {
    validate_contract_id(
        raw,
        MAX_CONTRACT_BRANCH_BYTES,
        "target_branch must be 1..=256 bytes",
    )?;
    if raw.starts_with('-')
        || raw.starts_with('/')
        || raw.ends_with('/')
        || raw.ends_with('.')
        || raw.ends_with(".lock")
        || raw.contains("..")
        || raw.contains("@{")
        || raw.contains("//")
        || raw
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '~' | '^' | ':' | '?' | '*' | '[' | '\\'))
    {
        return Err("target_branch contains invalid Git reference characters");
    }
    Ok(())
}

/// Validates a W3C lowercase `traceparent` header (`00-<32hex>-<16hex>-<2hex>`).
pub fn validate_w3c_traceparent(raw: &str) -> Result<(), &'static str> {
    let bytes = raw.as_bytes();
    if bytes.len() != 55 {
        return Err("traceparent must be exactly 55 bytes");
    }
    if bytes[0] != b'0'
        || bytes[1] != b'0'
        || bytes[2] != b'-'
        || bytes[35] != b'-'
        || bytes[52] != b'-'
    {
        return Err("traceparent must match 00-<32hex>-<16hex>-<2hex>");
    }
    let is_lower_hex = |slice: &[u8]| {
        slice
            .iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
    };
    if !is_lower_hex(&bytes[3..35])
        || !is_lower_hex(&bytes[36..52])
        || !is_lower_hex(&bytes[53..55])
    {
        return Err("traceparent segments must be lowercase hexadecimal");
    }
    Ok(())
}

/// Validates a contract staging ref (`refs/heads/srx-contract/...`).
pub fn validate_contract_staging_ref(raw: &str) -> Result<(), &'static str> {
    let Some(suffix) = raw.strip_prefix(CONTRACT_STAGING_REF_PREFIX) else {
        return Err("staging_ref must start with refs/heads/srx-contract/");
    };
    if suffix.is_empty() {
        return Err("staging_ref suffix must be non-empty");
    }
    validate_contract_branch_name(raw)
}

/// Draft specification for one repository participating in a contract batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractRepoDraft {
    pub repo_id: String,
    pub repo_rel_path: String,
    pub target_branch: String,
    pub stage: ContractStage,
    pub oid_algo: u8,
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub command_argv: Option<Vec<String>>,
}

impl ContractRepoDraft {
    /// Validates repository identifier, paths, branch, OID algorithm, and command argv.
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_contract_id(
            &self.repo_id,
            MAX_CONTRACT_TARGET_NAME_BYTES,
            "repo_id must be 1..=128 bytes",
        )?;
        validate_contract_rel_path(&self.repo_rel_path)?;
        validate_contract_branch_name(&self.target_branch)?;
        if !matches!(self.oid_algo, 1 | 2) {
            return Err("oid_algo must be 1 (SHA-1) or 2 (SHA-256)");
        }
        if self.depends_on.len() > MAX_CONTRACT_REPOS {
            return Err("repo depends_on exceeds MAX_CONTRACT_REPOS");
        }
        let mut seen = BTreeSet::new();
        for dep in &self.depends_on {
            validate_contract_id(
                dep,
                MAX_CONTRACT_TARGET_NAME_BYTES,
                "depends_on repo_id must be 1..=128 bytes",
            )?;
            if dep == &self.repo_id {
                return Err("repo cannot depend on itself");
            }
            if !seen.insert(dep.as_str()) {
                return Err("duplicate depends_on entry");
            }
        }
        if let Some(argv) = &self.command_argv {
            if argv.is_empty() || argv.len() > MAX_CONTRACT_COMMAND_ARGS {
                return Err("command_argv must contain 1..=MAX_CONTRACT_COMMAND_ARGS entries");
            }
            for arg in argv {
                if arg.is_empty() || arg.len() > MAX_CONTRACT_ARG_BYTES {
                    return Err("command_argv element must be 1..=MAX_CONTRACT_ARG_BYTES bytes");
                }
                if arg
                    .chars()
                    .any(|c| c.is_control() || crate::is_invisible_format(c))
                {
                    return Err(
                        "command_argv element contains forbidden control or invisible characters",
                    );
                }
            }
        }
        Ok(())
    }
}

/// One `N-1`/`N+1` compatibility check cell in a cross-repo skew matrix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkewMatrixCell {
    pub producer_repo: String,
    pub consumer_repo: String,
    pub producer_rev: String,
    pub consumer_rev: String,
    pub compatible: bool,
    pub evidence_ref: EvidenceRef,
}

impl SkewMatrixCell {
    /// Validates repository labels and revision identifiers.
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_contract_id(
            &self.producer_repo,
            MAX_CONTRACT_TARGET_NAME_BYTES,
            "producer_repo must be 1..=128 bytes",
        )?;
        validate_contract_id(
            &self.consumer_repo,
            MAX_CONTRACT_TARGET_NAME_BYTES,
            "consumer_repo must be 1..=128 bytes",
        )?;
        validate_contract_id(
            &self.producer_rev,
            MAX_CONTRACT_TARGET_NAME_BYTES,
            "producer_rev must be 1..=128 bytes",
        )?;
        validate_contract_id(
            &self.consumer_rev,
            MAX_CONTRACT_TARGET_NAME_BYTES,
            "consumer_rev must be 1..=128 bytes",
        )?;
        Ok(())
    }
}

/// Compact summary of one persisted cross-repo contract batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchSummary {
    pub batch_id: [u8; 16],
    pub project_id: [u8; 16],
    pub contract_tx_id: [u8; 16],
    pub target_kind: ContractTargetKind,
    pub stage: ContractStage,
    pub state: ContractBatchState,
    pub repo_count: u16,
    pub skew_ok: bool,
    pub revert_verified: bool,
    pub manifest_cas_blake3: [u8; 32],
    pub updated_ns: i64,
}

/// Persisted per-repository entry inside one contract batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractRepoEntry {
    pub batch_id: [u8; 16],
    pub repo_id: String,
    pub repo_rel_path: String,
    pub target_branch: String,
    pub stage: ContractStage,
    pub state: ContractRepoState,
    pub staging_ref: String,
    pub expected_tip_oid: Option<[u8; 32]>,
    pub revert_commit_oid: Option<[u8; 32]>,
    pub verifier_digest: Option<[u8; 32]>,
    pub depends_on: Vec<String>,
    pub updated_ns: i64,
}

/// Request DTO for `CMD_CONTRACT_BATCH_CREATE` (`0x0DE5`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchCreateReq {
    pub idempotency_key: [u8; 16],
    pub project_id: [u8; 16],
    pub target_kind: ContractTargetKind,
    pub repos: Vec<ContractRepoDraft>,
    pub summary: String,
}

impl ContractBatchCreateReq {
    /// Validates repository count, DAG edge budget, uniqueness, and summary text.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.idempotency_key == [0u8; 16] {
            return Err("idempotency_key must be non-zero");
        }
        if self.project_id == [0u8; 16] {
            return Err("project_id must be non-zero");
        }
        if self.repos.is_empty() || self.repos.len() > MAX_CONTRACT_REPOS {
            return Err("repos must contain 1..=MAX_CONTRACT_REPOS entries");
        }
        validate_bounded_text(
            &self.summary,
            MAX_CONTRACT_SUMMARY_BYTES,
            false,
            "summary must be non-empty",
            "summary exceeds MAX_CONTRACT_SUMMARY_BYTES",
            "summary contains forbidden control or invisible characters",
        )?;
        let mut ids = BTreeSet::new();
        let mut edge_count = 0usize;
        for repo in &self.repos {
            repo.validate()?;
            if !ids.insert(repo.repo_id.as_str()) {
                return Err("duplicate repo_id in contract batch");
            }
            edge_count = edge_count.saturating_add(repo.depends_on.len());
            if edge_count > MAX_CONTRACT_STAGE_EDGES {
                return Err("contract batch edges exceed MAX_CONTRACT_STAGE_EDGES");
            }
        }
        for repo in &self.repos {
            for dep in &repo.depends_on {
                if !ids.contains(dep.as_str()) {
                    return Err("depends_on references unknown repo_id");
                }
            }
        }
        Ok(())
    }
}

/// Request DTO for `CMD_CONTRACT_BATCH_GET` (`0x0DE6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchGetReq {
    pub batch_id: [u8; 16],
}

/// Response DTO for `CMD_CONTRACT_BATCH_GET` (`0x0DE6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchGetResp {
    pub summary: ContractBatchSummary,
    pub repos: Vec<ContractRepoEntry>,
    pub skew_matrix: Vec<SkewMatrixCell>,
    pub traceparent: String,
}

/// Request DTO for `CMD_CONTRACT_BATCH_LIST` (`0x0DE7`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchListReq {
    #[serde(default)]
    pub project_id: Option<[u8; 16]>,
    #[serde(default)]
    pub stage: Option<ContractStage>,
    pub limit: u32,
}

impl ContractBatchListReq {
    /// Validates the page size bound.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.limit == 0 || self.limit > 256 {
            return Err("limit must be 1..=256");
        }
        Ok(())
    }
}

/// Response DTO for `CMD_CONTRACT_BATCH_LIST` (`0x0DE7`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchListResp {
    pub batches: Vec<ContractBatchSummary>,
}

/// Request DTO for `CMD_CONTRACT_BATCH_VERIFY` (`0x0DE8`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchVerifyReq {
    pub batch_id: [u8; 16],
    pub dry_run: bool,
    pub expected_manifest_blake3: [u8; 32],
}

/// Request DTO for `CMD_CONTRACT_BATCH_ADVANCE` (`0x0DE9`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchAdvanceReq {
    pub batch_id: [u8; 16],
    pub target_stage: ContractStage,
    pub expected_state: ContractBatchState,
    pub expected_manifest_blake3: [u8; 32],
    pub human_confirmed: bool,
}

/// Request DTO for `CMD_CONTRACT_BATCH_REVERT` (`0x0DEA`, `Lane::Control`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchRevertReq {
    pub batch_id: [u8; 16],
    pub plan_only: bool,
    pub reason: String,
    pub expected_state: ContractBatchState,
}

impl ContractBatchRevertReq {
    /// Validates bounded non-empty revert reason text.
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_bounded_text(
            &self.reason,
            MAX_CONTRACT_REASON_BYTES,
            false,
            "revert reason must be non-empty",
            "revert reason exceeds MAX_CONTRACT_REASON_BYTES",
            "revert reason contains forbidden control or invisible characters",
        )
    }
}

/// Response DTO for `CMD_CONTRACT_BATCH_REVERT` (`0x0DEA`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractBatchRevertResp {
    pub batch_id: [u8; 16],
    pub blast_radius_label: String,
    pub revert_order: Vec<String>,
    pub audit_event_id: [u8; 16],
    pub state: ContractBatchState,
}
