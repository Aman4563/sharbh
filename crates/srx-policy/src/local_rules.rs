//! Lean `B2` zero-gradient `VerifyLane 0` local AST rule guards (`ADR-0038` §5).

use srx_proto::{LocalAstRuleRecord, LocalRuleState, TrustRank, is_invisible_or_control};
use std::path::{Component, Path};
use subtle::ConstantTimeEq;

/// Maximum UTF-8 byte length permitted for a local rule identifier.
pub const MAX_LOCAL_RULE_ID_BYTES: usize = 128;
/// Maximum UTF-8 byte length permitted for a local rule AST pattern.
pub const MAX_LOCAL_RULE_PATTERN_BYTES: usize = 4_096;
/// Maximum UTF-8 byte length permitted for a liveness detector identifier.
pub const MAX_DETECTOR_ID_BYTES: usize = 128;

/// Cryptographic digest-backed receipt for a `two-halves` liveness verification (`ADR-0038`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwoHalvesLivenessReceipt {
    pub detector_id: String,
    pub clean_control_digest: [u8; 32],
    pub planted_positive_digest: [u8; 32],
    pub clean_control_ok: bool,
    pub planted_positive_ok: bool,
    pub bucket_deterministic: bool,
}

/// Fail-closed validation and transition errors for local AST guards.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LocalRuleError {
    #[error("local rule extraction requires a trusted workspace")]
    UntrustedWorkspace,
    #[error("local rule requires at least one source receipt and trust rank")]
    EmptySources,
    #[error("untrusted source trust rank {0:?} is excluded from rule distillation")]
    UntrustedSourceRank(TrustRank),
    #[error("rule trust rank {rule_rank:?} exceeds source ceiling {ceiling:?}")]
    TrustRankExceedsCeiling {
        rule_rank: TrustRank,
        ceiling: TrustRank,
    },
    #[error("invalid local rule field: {0}")]
    InvalidField(String),
    #[error("invalid local rule state transition from {from:?} to {to:?}")]
    InvalidStateTransition {
        from: LocalRuleState,
        to: LocalRuleState,
    },
    #[error(
        "two-halves liveness check failed (clean_control_ok={clean_control_ok}, planted_positive_ok={planted_positive_ok})"
    )]
    LivenessCheckFailed {
        clean_control_ok: bool,
        planted_positive_ok: bool,
    },
    #[error("invalid two-halves liveness receipt: {0}")]
    InvalidLivenessReceipt(String),
}

fn validate_text_field(value: &str, label: &str, max_bytes: usize) -> Result<(), LocalRuleError> {
    if value.is_empty() || value.trim() != value {
        return Err(LocalRuleError::InvalidField(format!(
            "{label} must be non-empty and trimmed"
        )));
    }
    if value.len() > max_bytes {
        return Err(LocalRuleError::InvalidField(format!(
            "{label} exceeds {max_bytes} byte limit"
        )));
    }
    if value.chars().any(is_invisible_or_control) {
        return Err(LocalRuleError::InvalidField(format!(
            "{label} contains control or invisible characters"
        )));
    }
    Ok(())
}

/// Validates a draft local AST guard and returns the minimum source [`TrustRank`] ceiling.
pub fn validate_local_rule_draft(
    workspace_trusted: bool,
    source_trust_ranks: &[TrustRank],
    rule: &LocalAstRuleRecord,
) -> Result<TrustRank, LocalRuleError> {
    if !workspace_trusted {
        return Err(LocalRuleError::UntrustedWorkspace);
    }
    if source_trust_ranks.is_empty() || rule.source_envelope_ids.is_empty() {
        return Err(LocalRuleError::EmptySources);
    }
    let mut ceiling = TrustRank::OperatorSigned;
    for &rank in source_trust_ranks {
        if matches!(
            rank,
            TrustRank::UntrustedExternal | TrustRank::RepoUnverified
        ) {
            return Err(LocalRuleError::UntrustedSourceRank(rank));
        }
        if rank < ceiling {
            ceiling = rank;
        }
    }
    if rule.trust_rank > ceiling {
        return Err(LocalRuleError::TrustRankExceedsCeiling {
            rule_rank: rule.trust_rank,
            ceiling,
        });
    }
    validate_text_field(&rule.rule_id, "rule_id", MAX_LOCAL_RULE_ID_BYTES)?;
    validate_text_field(
        &rule.ast_pattern,
        "ast_pattern",
        MAX_LOCAL_RULE_PATTERN_BYTES,
    )?;
    if rule.state != LocalRuleState::Draft {
        return Err(LocalRuleError::InvalidStateTransition {
            from: rule.state,
            to: LocalRuleState::Draft,
        });
    }
    Ok(ceiling)
}

/// Promotes a `Draft` local AST rule to `Active` only after both `two-halves` checks pass.
pub fn promote_local_rule_two_halves(
    rule: &LocalAstRuleRecord,
    clean_control_ok: bool,
    planted_positive_ok: bool,
    now_ns: i64,
) -> Result<LocalAstRuleRecord, LocalRuleError> {
    if rule.state != LocalRuleState::Draft {
        return Err(LocalRuleError::InvalidStateTransition {
            from: rule.state,
            to: LocalRuleState::Active,
        });
    }
    if !clean_control_ok || !planted_positive_ok {
        return Err(LocalRuleError::LivenessCheckFailed {
            clean_control_ok,
            planted_positive_ok,
        });
    }
    Ok(LocalAstRuleRecord {
        rule_id: rule.rule_id.clone(),
        state: LocalRuleState::Active,
        trust_rank: rule.trust_rank,
        source_envelope_ids: rule.source_envelope_ids.clone(),
        ast_pattern: rule.ast_pattern.clone(),
        created_ns: rule.created_ns,
        updated_ns: now_ns,
    })
}

/// Validates a [`TwoHalvesLivenessReceipt`] against non-zero, distinct, deterministic invariants.
pub fn validate_two_halves_receipt(
    receipt: &TwoHalvesLivenessReceipt,
) -> Result<(), LocalRuleError> {
    validate_text_field(&receipt.detector_id, "detector_id", MAX_DETECTOR_ID_BYTES)?;
    if receipt.detector_id.contains("..")
        || !receipt
            .detector_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':' | '/'))
    {
        return Err(LocalRuleError::InvalidLivenessReceipt(
            "detector_id contains disallowed characters or traversal".to_owned(),
        ));
    }
    if !receipt.bucket_deterministic {
        return Err(LocalRuleError::InvalidLivenessReceipt(
            "bucket_deterministic must be true".to_owned(),
        ));
    }
    let zero = [0u8; 32];
    if bool::from(receipt.clean_control_digest.ct_eq(&zero)) {
        return Err(LocalRuleError::InvalidLivenessReceipt(
            "clean_control_digest must be non-zero".to_owned(),
        ));
    }
    if bool::from(receipt.planted_positive_digest.ct_eq(&zero)) {
        return Err(LocalRuleError::InvalidLivenessReceipt(
            "planted_positive_digest must be non-zero".to_owned(),
        ));
    }
    if bool::from(
        receipt
            .clean_control_digest
            .ct_eq(&receipt.planted_positive_digest),
    ) {
        return Err(LocalRuleError::InvalidLivenessReceipt(
            "clean_control_digest and planted_positive_digest must be distinct".to_owned(),
        ));
    }
    if !receipt.clean_control_ok || !receipt.planted_positive_ok {
        return Err(LocalRuleError::LivenessCheckFailed {
            clean_control_ok: receipt.clean_control_ok,
            planted_positive_ok: receipt.planted_positive_ok,
        });
    }
    Ok(())
}

/// Promotes a `Draft` local AST rule to `Active` only after verifying a deterministic
/// [`TwoHalvesLivenessReceipt`] with distinct non-zero fixture digests.
pub fn promote_local_rule_with_receipt(
    rule: &LocalAstRuleRecord,
    receipt: &TwoHalvesLivenessReceipt,
    now_ns: i64,
) -> Result<LocalAstRuleRecord, LocalRuleError> {
    if rule.state != LocalRuleState::Draft {
        return Err(LocalRuleError::InvalidStateTransition {
            from: rule.state,
            to: LocalRuleState::Active,
        });
    }
    validate_two_halves_receipt(receipt)?;
    promote_local_rule_two_halves(
        rule,
        receipt.clean_control_ok,
        receipt.planted_positive_ok,
        now_ns,
    )
}

/// Transitions a local AST rule immediately to `Quarantined` without mutating the input.
pub fn quarantine_local_rule(rule: &LocalAstRuleRecord, now_ns: i64) -> LocalAstRuleRecord {
    LocalAstRuleRecord {
        rule_id: rule.rule_id.clone(),
        state: LocalRuleState::Quarantined,
        trust_rank: rule.trust_rank,
        source_envelope_ids: rule.source_envelope_ids.clone(),
        ast_pattern: rule.ast_pattern.clone(),
        created_ns: rule.created_ns,
        updated_ns: now_ns,
    }
}

fn has_unsafe_path_traits(path: &Path) -> bool {
    path.as_os_str().is_empty()
        || path.components().any(|c| matches!(c, Component::ParentDir))
        || path.to_string_lossy().chars().any(is_invisible_or_control)
}

/// Returns `true` only when `local_rules_dir` is safe and strictly outside `repo_root`.
pub fn is_local_rule_storage_isolated(local_rules_dir: &Path, repo_root: &Path) -> bool {
    if has_unsafe_path_traits(local_rules_dir) || has_unsafe_path_traits(repo_root) {
        return false;
    }
    if local_rules_dir.starts_with(repo_root) {
        return false;
    }
    if let (Ok(canon_local), Ok(canon_repo)) = (
        std::fs::canonicalize(local_rules_dir),
        std::fs::canonicalize(repo_root),
    ) && canon_local.starts_with(&canon_repo)
    {
        return false;
    }
    true
}
