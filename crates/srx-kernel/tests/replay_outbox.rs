//! `Tier 1` tests for `ADR-0038` `shadow_outbox` guards and strict commit order.

use srx_kernel::replay_outbox::{
    CommitPhase, OUTBOX_PROMOTE_MIN_DWELL_MS, OrderedCommitTracker, ReplayOutboxError,
    begin_outbox_promotion, discard_sibling_outboxes_in_memory, execute_ordered_commit,
    finalize_outbox_promotion, is_mcp_tool_side_effecting, validate_outbox_enqueue,
};
use srx_proto::{
    ApprovalDecision, ApprovalReceipt, ContentDigest, HardwareSig, SessionId, Sha256Digest,
    ShadowOutboxEntry, ShadowOutboxState,
};
use std::cell::RefCell;

fn sample_entry(branch_id: [u8; 16], key: [u8; 32], blake3: [u8; 32]) -> ShadowOutboxEntry {
    ShadowOutboxEntry {
        outbox_id: [1u8; 16],
        session_id: [2u8; 16],
        branch_id,
        idempotency_key: key,
        tool_name: String::from("github.create_pr"),
        mcp_read_only_hint_ignored: true,
        payload_cas_digest: [4u8; 32],
        payload_blake3: blake3,
        state: ShadowOutboxState::Trapped,
        approval_receipt_id: None,
        created_ns: 1_000_000_000,
        updated_ns: 1_000_000_000,
    }
}

fn sample_receipt(
    blake3: [u8; 32],
    decision: ApprovalDecision,
    expires_ns: i64,
) -> ApprovalReceipt {
    ApprovalReceipt {
        receipt_id: [9u8; 16],
        host_node_id: [3u8; 32],
        device_id: [4u8; 16],
        session_id: SessionId([0u8; 16]),
        request_id: [5u8; 16],
        challenge_nonce: [6u8; 32],
        card_display_digest: Sha256Digest([7u8; 32]),
        action_digest: ContentDigest(blake3),
        decision,
        expires_ns,
        signature: HardwareSig::Ed25519([8u8; 64]),
    }
}

#[test]
fn ignores_untrusted_mcp_read_only_hint_and_enforces_idempotency() {
    assert!(is_mcp_tool_side_effecting(Some(true)));
    assert!(is_mcp_tool_side_effecting(Some(false)));
    assert!(is_mcp_tool_side_effecting(None));

    let entry = sample_entry([0xAA; 16], [0x10; 32], [0x20; 32]);
    assert!(validate_outbox_enqueue(&entry, &[]).is_ok());
    assert_eq!(
        validate_outbox_enqueue(&entry, &[[0x10; 32]]),
        Err(ReplayOutboxError::DuplicateIdempotencyKey)
    );

    let mut trusting = entry;
    trusting.mcp_read_only_hint_ignored = false;
    assert_eq!(
        validate_outbox_enqueue(&trusting, &[]),
        Err(ReplayOutboxError::ReadOnlyHintTrusted)
    );
}

#[test]
fn enforces_500ms_dwell_payload_blake3_and_promotion_lifecycle() {
    let blake3 = [0x55; 32];
    let entry = sample_entry([0xAA; 16], [0x10; 32], blake3);
    let approved_at_ns = 10_000_000_000i64;
    let min_dwell_ns = i64::try_from(OUTBOX_PROMOTE_MIN_DWELL_MS).unwrap_or(500) * 1_000_000;
    let receipt = sample_receipt(
        blake3,
        ApprovalDecision::ApproveOnce,
        approved_at_ns + 5_000_000_000,
    );

    // Dwell 499 ms fails closed.
    assert!(matches!(
        begin_outbox_promotion(
            &entry,
            &receipt,
            approved_at_ns,
            approved_at_ns + min_dwell_ns - 1_000_000
        ),
        Err(ReplayOutboxError::DwellTooShort {
            elapsed_ms: 499,
            min_ms: 500
        })
    ));

    // Wrong payload digest fails closed.
    let bad_receipt = sample_receipt(
        [0x99; 32],
        ApprovalDecision::ApproveOnce,
        approved_at_ns + 5_000_000_000,
    );
    assert_eq!(
        begin_outbox_promotion(
            &entry,
            &bad_receipt,
            approved_at_ns,
            approved_at_ns + min_dwell_ns
        ),
        Err(ReplayOutboxError::PayloadDigestMismatch)
    );

    // Denied decision fails closed.
    let denied = sample_receipt(
        blake3,
        ApprovalDecision::Deny,
        approved_at_ns + 5_000_000_000,
    );
    assert_eq!(
        begin_outbox_promotion(
            &entry,
            &denied,
            approved_at_ns,
            approved_at_ns + min_dwell_ns
        ),
        Err(ReplayOutboxError::ApprovalDenied)
    );

    // Expired receipt fails closed.
    assert_eq!(
        begin_outbox_promotion(
            &entry,
            &receipt,
            approved_at_ns,
            approved_at_ns + 6_000_000_000
        ),
        Err(ReplayOutboxError::ApprovalExpired)
    );

    // Valid promotion: Trapped -> Promoting -> Promoted | Ambiguous.
    let promoting = begin_outbox_promotion(
        &entry,
        &receipt,
        approved_at_ns,
        approved_at_ns + min_dwell_ns,
    )
    .unwrap_or_else(|e| panic!("expected promoting: {e}"));
    assert_eq!(promoting.state, ShadowOutboxState::Promoting);
    assert_eq!(promoting.approval_receipt_id, Some(receipt.receipt_id));

    let promoted = finalize_outbox_promotion(
        &promoting,
        ShadowOutboxState::Promoted,
        approved_at_ns + min_dwell_ns + 10,
    )
    .unwrap_or_else(|e| panic!("expected promoted: {e}"));
    assert_eq!(promoted.state, ShadowOutboxState::Promoted);

    let ambiguous = finalize_outbox_promotion(
        &promoting,
        ShadowOutboxState::Ambiguous,
        approved_at_ns + min_dwell_ns + 10,
    )
    .unwrap_or_else(|e| panic!("expected ambiguous: {e}"));
    assert_eq!(ambiguous.state, ShadowOutboxState::Ambiguous);
}

#[test]
fn discards_sibling_fork_outboxes_atomically_and_enforces_commit_order() {
    let keep = sample_entry([0x01; 16], [0x11; 32], [0x21; 32]);
    let sibling = sample_entry([0x02; 16], [0x12; 32], [0x22; 32]);
    let mut sibling_promoted = sample_entry([0x02; 16], [0x13; 32], [0x23; 32]);
    sibling_promoted.state = ShadowOutboxState::Promoted;

    let (next, discarded) =
        discard_sibling_outboxes_in_memory(&[keep, sibling, sibling_promoted], [0x01; 16], 99);
    assert_eq!(discarded, 1);
    assert_eq!(next[0].state, ShadowOutboxState::Trapped);
    assert_eq!(next[1].state, ShadowOutboxState::Discarded);
    assert_eq!(next[2].state, ShadowOutboxState::Promoted);

    let mut tracker = OrderedCommitTracker::new();
    assert!(matches!(
        tracker.record_phase(CommitPhase::KernelSqlite),
        Err(ReplayOutboxError::CommitOrderViolation { .. })
    ));

    let order = RefCell::new(Vec::new());
    let res = execute_ordered_commit(
        || {
            order.borrow_mut().push("cas");
            Ok(())
        },
        || {
            order.borrow_mut().push("kernel");
            Ok(())
        },
        || {
            order.borrow_mut().push("audit");
            Ok(())
        },
    );
    assert!(res.is_ok());
    assert_eq!(*order.borrow(), vec!["cas", "kernel", "audit"]);
}
