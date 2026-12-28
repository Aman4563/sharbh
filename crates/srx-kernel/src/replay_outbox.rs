//! `B1` shadow outbox coordinator and strict commit ordering (`ADR-0038` §2–§3).

use crate::{CheckpointCoordinator, CheckpointId, HolisticCheckpoint, KernelError};
use srx_proto::{ApprovalDecision, ApprovalReceipt, ShadowOutboxEntry, ShadowOutboxState};

/// Minimum human dwell interval before a trapped outbox entry may promote (`ADR-0038` §3).
pub const OUTBOX_PROMOTE_MIN_DWELL_MS: u64 = 500;
const NS_PER_MS: i64 = 1_000_000;

/// Fail-closed errors returned by the `shadow_outbox` coordinator.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReplayOutboxError {
    #[error("outbox entry must ignore untrusted MCP readOnlyHint")]
    ReadOnlyHintTrusted,
    #[error("duplicate idempotency_key inside session")]
    DuplicateIdempotencyKey,
    #[error("invalid shadow_outbox state transition from {from:?} to {to:?}")]
    InvalidStateTransition {
        from: ShadowOutboxState,
        to: ShadowOutboxState,
    },
    #[error("approval receipt is required before promoting a trapped outbox entry")]
    MissingApprovalReceipt,
    #[error("approval receipt decision is not Approved")]
    ApprovalDenied,
    #[error("approval receipt payload_blake3 does not match queued entry")]
    PayloadDigestMismatch,
    #[error("approval receipt expired before promotion")]
    ApprovalExpired,
    #[error("human dwell elapsed {elapsed_ms} ms is below {min_ms} ms minimum")]
    DwellTooShort { elapsed_ms: u64, min_ms: u64 },
    #[error("strict commit order violated: expected {expected:?}, got {actual:?}")]
    CommitOrderViolation {
        expected: CommitPhase,
        actual: CommitPhase,
    },
    #[error("commit step failed during {phase:?}: {detail}")]
    CommitStepFailed { phase: CommitPhase, detail: String },
}

/// Strict three-phase commit ordering (`ADR-0038` §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommitPhase {
    ScrubbedCasBlob = 1,
    KernelSqlite = 2,
    AuditSqliteExtJcs = 3,
}

/// Records and enforces strict three-phase commit order:
/// 1. scrubbed CAS blob -> 2. `srx-kernel.db` -> 3. `srx-audit.db` v1 (`ext_jcs`).
#[derive(Debug, Default)]
pub struct OrderedCommitTracker {
    next_expected: Option<CommitPhase>,
}

impl OrderedCommitTracker {
    /// Creates a new tracker expecting [`CommitPhase::ScrubbedCasBlob`] first.
    pub const fn new() -> Self {
        Self {
            next_expected: Some(CommitPhase::ScrubbedCasBlob),
        }
    }

    /// Validates that `phase` executes in strict sequence and advances the tracker.
    pub fn record_phase(&mut self, phase: CommitPhase) -> Result<(), ReplayOutboxError> {
        let expected = self
            .next_expected
            .ok_or(ReplayOutboxError::CommitOrderViolation {
                expected: CommitPhase::AuditSqliteExtJcs,
                actual: phase,
            })?;
        if phase != expected {
            return Err(ReplayOutboxError::CommitOrderViolation {
                expected,
                actual: phase,
            });
        }
        self.next_expected = match phase {
            CommitPhase::ScrubbedCasBlob => Some(CommitPhase::KernelSqlite),
            CommitPhase::KernelSqlite => Some(CommitPhase::AuditSqliteExtJcs),
            CommitPhase::AuditSqliteExtJcs => None,
        };
        Ok(())
    }

    /// Returns `true` when all three commit phases completed in order.
    pub const fn is_complete(&self) -> bool {
        self.next_expected.is_none()
    }
}

/// Unconditionally ignores untrusted MCP `readOnlyHint` and classifies every external
/// or mutating tool call fail-closed as side-effecting (`ADR-0038` §3).
pub const fn is_mcp_tool_side_effecting(_untrusted_read_only_hint: Option<bool>) -> bool {
    true
}

/// Fail-closed outbox routing decision for an MCP tool invocation (`ADR-0038` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolOutboxPolicy {
    /// Route the call into `shadow_outbox` and ignore any untrusted `readOnlyHint`.
    TrapInShadowOutbox { mcp_read_only_hint_ignored: bool },
    /// Allow direct read-only execution without trapping.
    DirectReadOnly,
}

/// Classifies an MCP tool call using [`is_mcp_tool_side_effecting`].
///
/// Untrusted `readOnlyHint` values never bypass `shadow_outbox`.
pub const fn classify_mcp_tool_outbox_policy(
    untrusted_read_only_hint: Option<bool>,
) -> McpToolOutboxPolicy {
    if is_mcp_tool_side_effecting(untrusted_read_only_hint) {
        McpToolOutboxPolicy::TrapInShadowOutbox {
            mcp_read_only_hint_ignored: true,
        }
    } else {
        McpToolOutboxPolicy::DirectReadOnly
    }
}

/// Marks a checkpoint `Degraded` when a `PTC` LIFO rollback unwind fails.
///
/// Accepts the unwind outcome across the control-plane boundary so `srx-wasm` keeps zero
/// dependency on `srx-kernel`.
pub fn apply_ptc_rollback_degraded<C: CheckpointCoordinator>(
    coord: &C,
    checkpoint_id: CheckpointId,
    unwind_result: Result<(), &str>,
    now_ns: i64,
) -> Result<Option<HolisticCheckpoint>, KernelError> {
    match unwind_result {
        Ok(()) => Ok(None),
        Err(detail) => {
            let reason = format!("ptc lifo unwind failed: {detail}");
            let degraded = coord.mark_degraded(checkpoint_id, &reason, now_ns)?;
            Ok(Some(degraded))
        }
    }
}

/// Validates a trapped entry on enqueue: enforces `mcp_read_only_hint_ignored == true`,
/// `state == Trapped`, and per-session `idempotency_key` uniqueness.
pub fn validate_outbox_enqueue(
    entry: &ShadowOutboxEntry,
    existing_keys_in_session: &[[u8; 32]],
) -> Result<(), ReplayOutboxError> {
    if !entry.mcp_read_only_hint_ignored {
        return Err(ReplayOutboxError::ReadOnlyHintTrusted);
    }
    if entry.state != ShadowOutboxState::Trapped {
        return Err(ReplayOutboxError::InvalidStateTransition {
            from: entry.state,
            to: ShadowOutboxState::Trapped,
        });
    }
    if existing_keys_in_session.contains(&entry.idempotency_key) {
        return Err(ReplayOutboxError::DuplicateIdempotencyKey);
    }
    Ok(())
}

/// Transitions a `Trapped` entry into `Promoting` after verifying a per-entry
/// [`ApprovalReceipt`] (`decision == Approved`, `payload_blake3` digest match,
/// non-expired, and `>= 500 ms` human dwell).
pub fn begin_outbox_promotion(
    entry: &ShadowOutboxEntry,
    receipt: &ApprovalReceipt,
    approved_at_ns: i64,
    now_ns: i64,
) -> Result<ShadowOutboxEntry, ReplayOutboxError> {
    if !entry.mcp_read_only_hint_ignored {
        return Err(ReplayOutboxError::ReadOnlyHintTrusted);
    }
    if entry.state != ShadowOutboxState::Trapped {
        return Err(ReplayOutboxError::InvalidStateTransition {
            from: entry.state,
            to: ShadowOutboxState::Promoting,
        });
    }
    if receipt.decision != ApprovalDecision::ApproveOnce {
        return Err(ReplayOutboxError::ApprovalDenied);
    }
    if receipt.action_digest.0 != entry.payload_blake3 {
        return Err(ReplayOutboxError::PayloadDigestMismatch);
    }
    if now_ns > receipt.expires_ns {
        return Err(ReplayOutboxError::ApprovalExpired);
    }
    let elapsed_ns = now_ns.saturating_sub(approved_at_ns).max(0);
    let elapsed_ms = u64::try_from(elapsed_ns / NS_PER_MS).unwrap_or(0);
    if elapsed_ms < OUTBOX_PROMOTE_MIN_DWELL_MS {
        return Err(ReplayOutboxError::DwellTooShort {
            elapsed_ms,
            min_ms: OUTBOX_PROMOTE_MIN_DWELL_MS,
        });
    }
    let mut updated = entry.clone();
    updated.state = ShadowOutboxState::Promoting;
    updated.approval_receipt_id = Some(receipt.receipt_id);
    updated.updated_ns = now_ns;
    Ok(updated)
}

/// Finalizes a `Promoting` entry into either `Promoted` or `Ambiguous`.
pub fn finalize_outbox_promotion(
    entry: &ShadowOutboxEntry,
    target: ShadowOutboxState,
    now_ns: i64,
) -> Result<ShadowOutboxEntry, ReplayOutboxError> {
    if entry.state != ShadowOutboxState::Promoting {
        return Err(ReplayOutboxError::InvalidStateTransition {
            from: entry.state,
            to: target,
        });
    }
    if entry.approval_receipt_id.is_none() {
        return Err(ReplayOutboxError::MissingApprovalReceipt);
    }
    if !matches!(
        target,
        ShadowOutboxState::Promoted | ShadowOutboxState::Ambiguous
    ) {
        return Err(ReplayOutboxError::InvalidStateTransition {
            from: entry.state,
            to: target,
        });
    }
    let mut updated = entry.clone();
    updated.state = target;
    updated.updated_ns = now_ns;
    Ok(updated)
}

/// Atomically discards every `Trapped` entry belonging to sibling branches (`branch_id != keep_branch_id`).
/// Returns `(next_entries, discarded_count)`.
pub fn discard_sibling_outboxes_in_memory(
    entries: &[ShadowOutboxEntry],
    keep_branch_id: [u8; 16],
    now_ns: i64,
) -> (Vec<ShadowOutboxEntry>, usize) {
    let mut out = Vec::with_capacity(entries.len());
    let mut discarded = 0usize;
    for entry in entries {
        if entry.branch_id != keep_branch_id && entry.state == ShadowOutboxState::Trapped {
            let mut next = entry.clone();
            next.state = ShadowOutboxState::Discarded;
            next.updated_ns = now_ns;
            out.push(next);
            discarded = discarded.saturating_add(1);
        } else {
            out.push(entry.clone());
        }
    }
    (out, discarded)
}

/// Runs the strict three-phase commit closure sequence (`CAS -> kernel.db -> audit.db ext_jcs`).
pub fn execute_ordered_commit<F1, F2, F3>(
    write_scrubbed_cas: F1,
    commit_kernel_db: F2,
    append_audit_ext_jcs: F3,
) -> Result<(), ReplayOutboxError>
where
    F1: FnOnce() -> Result<(), String>,
    F2: FnOnce() -> Result<(), String>,
    F3: FnOnce() -> Result<(), String>,
{
    let mut tracker = OrderedCommitTracker::new();
    tracker.record_phase(CommitPhase::ScrubbedCasBlob)?;
    write_scrubbed_cas().map_err(|detail| ReplayOutboxError::CommitStepFailed {
        phase: CommitPhase::ScrubbedCasBlob,
        detail,
    })?;
    tracker.record_phase(CommitPhase::KernelSqlite)?;
    commit_kernel_db().map_err(|detail| ReplayOutboxError::CommitStepFailed {
        phase: CommitPhase::KernelSqlite,
        detail,
    })?;
    tracker.record_phase(CommitPhase::AuditSqliteExtJcs)?;
    append_audit_ext_jcs().map_err(|detail| ReplayOutboxError::CommitStepFailed {
        phase: CommitPhase::AuditSqliteExtJcs,
        detail,
    })?;
    Ok(())
}
