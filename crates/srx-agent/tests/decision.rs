#![forbid(unsafe_code)]

use srx_agent::{
    Bps, DECISION_TIMEOUT_MS, DecisionAction, DecisionContext, DecisionModel,
    DecisionReceiptBatcher, DeterministicDecisionModel,
};

fn base_ctx(tree_oid: [u8; 32]) -> DecisionContext {
    DecisionContext {
        round: 1,
        max_rounds: 10,
        stalls: 0,
        max_stalls: 3,
        next_tool: None,
        current_tree_oid: tree_oid,
        verified_tree_oid: Some(tree_oid),
        verifier_receipt_id: Some("rcpt-001".to_owned()),
        completion_claimed: true,
        policy_denied: false,
        elapsed_ms: 1,
    }
}

#[test]
fn deterministic_decision_model_meets_5ms_p99_and_binds_halt_success() {
    let model = DeterministicDecisionModel;
    let oid = [0x42; 32];
    let ctx = base_ctx(oid);

    let mut samples = Vec::with_capacity(1_000);
    for _ in 0..1_000 {
        let receipt = model.decide(&ctx);
        assert_eq!(receipt.conformal_p_value_bps, None);
        assert_eq!(receipt.worktree_tree_oid, oid);
        assert_eq!(
            receipt.action,
            DecisionAction::HaltSuccess {
                verifier_receipt_id: "rcpt-001".to_owned(),
                worktree_tree_oid: oid,
            }
        );
        samples.push(receipt.latency_us);
    }
    samples.sort_unstable();
    let p99 = samples[989];
    assert!(p99 < 5_000, "decision P99 {p99} us exceeded 5000 us");
    assert_eq!(Bps::new(10_000), Some(Bps(10_000)));
    assert_eq!(Bps::new(10_001), None);
}

#[test]
fn decision_model_rejects_toctou_tree_oid_mismatch_and_missing_receipt() {
    let model = DeterministicDecisionModel;
    let oid = [0xAA; 32];
    let mut mismatch = base_ctx(oid);
    mismatch.verified_tree_oid = Some([0xBB; 32]);
    assert!(matches!(
        model.decide(&mismatch).action,
        DecisionAction::HaltAbstain { reason } if reason == "worktree_tree_oid_toctou_mismatch"
    ));

    let mut missing_rcpt = base_ctx(oid);
    missing_rcpt.verifier_receipt_id = None;
    assert!(matches!(
        model.decide(&missing_rcpt).action,
        DecisionAction::HaltAbstain { reason } if reason == "missing_verifier_receipt"
    ));

    let mut empty_rcpt = base_ctx(oid);
    empty_rcpt.verifier_receipt_id = Some("   ".to_owned());
    assert!(matches!(
        model.decide(&empty_rcpt).action,
        DecisionAction::HaltAbstain { reason } if reason == "missing_verifier_receipt"
    ));
}

#[test]
fn decision_model_enforces_timeout_policy_denial_and_sync_receipt_flush() {
    let model = DeterministicDecisionModel;
    let oid = [0x13; 32];

    let mut timeout_ctx = base_ctx(oid);
    timeout_ctx.elapsed_ms = DECISION_TIMEOUT_MS + 1;
    let timeout_receipt = model.decide(&timeout_ctx);
    assert!(matches!(
        timeout_receipt.action,
        DecisionAction::HaltAbstain { ref reason } if reason == "decision_timeout_ms_exceeded"
    ));

    let mut denied_ctx = base_ctx(oid);
    denied_ctx.policy_denied = true;
    let denied_receipt = model.decide(&denied_ctx);
    assert!(matches!(
        denied_receipt.action,
        DecisionAction::HaltFail { ref reason } if reason == "policy_denied"
    ));

    let mut batcher = DecisionReceiptBatcher::new();
    batcher.push(timeout_receipt);
    batcher.push(denied_receipt);
    let success_receipt = model.decide(&base_ctx(oid));
    batcher.push(success_receipt);
    assert_eq!(batcher.pending_len(), 3);

    let flushed = batcher.flush_sync();
    assert_eq!(flushed.len(), 3);
    assert_eq!(batcher.pending_len(), 0);
    assert_eq!(batcher.flushed_total(), 3);
}
