use srx_proto::{
    Bucket, EvidenceRef, EvidenceRefKind, EvidenceRefStatus, EvidenceTier, GraphCompleteness,
    MAX_WALKTHROUGH_FIELD_BYTES, MAX_WALKTHROUGH_STEPS, MAX_WALKTHROUGH_TOTAL_BYTES,
    ObligationKind, ProofObligation, ReviewTier, WalkthroughPayload,
};
use srx_verify::{
    CounterexampleWitnessInput, EscalationPathInput, VerifyError, WalkthroughInput,
    WalkthroughOracleView, WitnessSource, build_review_receipt_card, build_walkthrough_payload,
    can_bucket_satisfy_obligation, can_evidence_auto_clear, evaluate_review_tier,
};

fn ev(kind: EvidenceRefKind, status: EvidenceRefStatus, producer_tier: u8) -> EvidenceRef {
    EvidenceRef {
        kind,
        blake3_digest: [0x11; 32],
        producer_tier,
        status,
        counterfactual_diff_digest: None,
    }
}

fn ob(
    kind: ObligationKind,
    satisfied: bool,
    evidence_refs: Vec<EvidenceRef>,
    assumption_summary: &str,
) -> ProofObligation {
    ProofObligation {
        obligation_id: [0x22; 16],
        kind,
        scope_symbol: "scip:crates/srx-lint/src/lib.rs#format_line".to_owned(),
        satisfied,
        evidence_refs,
        assumption_summary: assumption_summary.to_owned(),
    }
}

#[test]
fn auto_verified_accepts_lane0_and_formal_proof_on_exact_graph() {
    for (kind, ev_kind) in [
        (ObligationKind::FormatOnly, EvidenceRefKind::Lane0Mechanical),
        (ObligationKind::DocsOnly, EvidenceRefKind::Lane0Mechanical),
        (ObligationKind::ScipExactRename, EvidenceRefKind::ScipGraph),
        (ObligationKind::FormalProof, EvidenceRefKind::FormalProof),
    ] {
        let obligations = [ob(
            kind,
            true,
            vec![ev(ev_kind, EvidenceRefStatus::Passed, 0)],
            "",
        )];
        let (tier, trigger) = evaluate_review_tier(
            &obligations,
            &[],
            false,
            GraphCompleteness::Exact,
            false,
            false,
        );
        assert_eq!(tier, ReviewTier::AutoVerified, "failed for {kind:?}");
        assert!(!trigger.is_empty());
    }
}

#[test]
fn deterministic_check_and_dynamic_test_never_auto_clear() {
    assert!(!can_evidence_auto_clear(
        Bucket::Deterministic,
        EvidenceTier::DynamicTest,
        ObligationKind::FormatOnly
    ));
    assert!(!can_evidence_auto_clear(
        Bucket::Deterministic,
        EvidenceTier::FormalProof,
        ObligationKind::DeterministicCheck
    ));
    assert!(!can_evidence_auto_clear(
        Bucket::NonDeterministic,
        EvidenceTier::FormalProof,
        ObligationKind::FormalProof
    ));
    assert!(can_evidence_auto_clear(
        Bucket::Deterministic,
        EvidenceTier::FormalProof,
        ObligationKind::FormalProof
    ));
    assert!(can_evidence_auto_clear(
        Bucket::Deterministic,
        EvidenceTier::BoundedProof,
        ObligationKind::ScipExactRename
    ));
    assert!(!can_bucket_satisfy_obligation(
        Bucket::NonDeterministic,
        EvidenceTier::Heuristic
    ));
    assert!(can_bucket_satisfy_obligation(
        Bucket::Deterministic,
        EvidenceTier::DynamicTest
    ));

    let obligations = [ob(
        ObligationKind::DeterministicCheck,
        true,
        vec![ev(
            EvidenceRefKind::DeterministicWitness,
            EvidenceRefStatus::Passed,
            1,
        )],
        "Covers nominal inputs only.",
    )];
    let (tier, _) = evaluate_review_tier(
        &obligations,
        &[],
        false,
        GraphCompleteness::Exact,
        false,
        false,
    );
    assert_eq!(tier, ReviewTier::StandardReview);
}

#[test]
fn empty_obligations_and_severity_order_escalate_to_walkthrough_required() {
    let (tier, msg) =
        evaluate_review_tier(&[], &[], false, GraphCompleteness::Exact, false, false);
    assert_eq!(tier, ReviewTier::WalkthroughRequired);
    assert!(msg.contains("No proof obligations"));

    let ce_ob = [ob(
        ObligationKind::FormalProof,
        false,
        vec![ev(
            EvidenceRefKind::DeterministicWitness,
            EvidenceRefStatus::CounterexampleFound,
            1,
        )],
        "",
    )];
    let hits = vec!["crates/srx-policy/src/engine.rs".to_owned()];
    let (tier, msg) = evaluate_review_tier(
        &ce_ob,
        &hits,
        true,
        GraphCompleteness::Partial,
        true,
        true,
    );
    assert_eq!(tier, ReviewTier::WalkthroughRequired);
    assert!(msg.contains("counterexample"));

    let clean_ob = [ob(
        ObligationKind::FormatOnly,
        true,
        vec![ev(
            EvidenceRefKind::Lane0Mechanical,
            EvidenceRefStatus::Passed,
            0,
        )],
        "",
    )];
    let (_, msg) = evaluate_review_tier(
        &clean_ob,
        &hits,
        false,
        GraphCompleteness::Partial,
        true,
        true,
    );
    assert!(msg.contains("assertions"));

    let (_, msg) = evaluate_review_tier(
        &clean_ob,
        &hits,
        true,
        GraphCompleteness::Partial,
        false,
        true,
    );
    assert!(msg.contains("unsafe leaf"));

    let (_, msg) = evaluate_review_tier(
        &clean_ob,
        &hits,
        false,
        GraphCompleteness::Partial,
        false,
        true,
    );
    assert!(msg.contains("crates/srx-policy/src/engine.rs"));

    for (c, expected_sub) in [
        (GraphCompleteness::Partial, "partial"),
        (GraphCompleteness::Truncated, "limits"),
        (GraphCompleteness::UnsupportedLang, "SCIP"),
    ] {
        let (t, m) = evaluate_review_tier(&clean_ob, &[], false, c, false, true);
        assert_eq!(t, ReviewTier::WalkthroughRequired);
        assert!(m.contains(expected_sub), "got {m:?} for {c:?}");
    }

    let (t, m) = evaluate_review_tier(
        &clean_ob,
        &[],
        false,
        GraphCompleteness::Exact,
        false,
        true,
    );
    assert_eq!(t, ReviewTier::WalkthroughRequired);
    assert!(m.contains("symbol cone"));

    let failed_ob = [ob(
        ObligationKind::FormatOnly,
        false,
        vec![ev(
            EvidenceRefKind::Lane0Mechanical,
            EvidenceRefStatus::Failed,
            0,
        )],
        "",
    )];
    let (t, m) = evaluate_review_tier(
        &failed_ob,
        &[],
        false,
        GraphCompleteness::Exact,
        false,
        false,
    );
    assert_eq!(t, ReviewTier::WalkthroughRequired);
    assert!(m.contains("failed"));
}

#[test]
fn walkthrough_rejects_nondeterministic_and_bidi_and_redacts_secrets() {
    let secret = "ghp_0123456789abcdefghijklmnopqrstuvwxyz";
    let nondet = WalkthroughInput::Counterexample(CounterexampleWitnessInput {
        card_id: [1; 16],
        bucket: Bucket::NonDeterministic,
        source: WitnessSource::Proptest,
        oracle_view: WalkthroughOracleView::AuthorView,
        opaque_failure_class: None,
        concrete_input: "x = 1".to_owned(),
        state_steps: vec!["step 1".to_owned()],
        expected: "true".to_owned(),
        actual: "false".to_owned(),
        replay_argv: vec!["srx".to_owned()],
        anchor_digest: [2; 32],
    });
    assert!(matches!(
        build_walkthrough_payload(&nondet),
        Err(VerifyError::PolicyDenied(_))
    ));

    let bidi = WalkthroughInput::Counterexample(CounterexampleWitnessInput {
        card_id: [1; 16],
        bucket: Bucket::Deterministic,
        source: WitnessSource::Cvc5,
        oracle_view: WalkthroughOracleView::AuthorView,
        opaque_failure_class: None,
        concrete_input: "bad\u{202E}input".to_owned(),
        state_steps: vec!["step 1".to_owned()],
        expected: "ok".to_owned(),
        actual: "err".to_owned(),
        replay_argv: vec!["srx".to_owned()],
        anchor_digest: [2; 32],
    });
    assert!(matches!(
        build_walkthrough_payload(&bidi),
        Err(VerifyError::InvalidInput(_))
    ));

    let steps: Vec<String> = (0..10).map(|i| format!("milestone {i}")).collect();
    let author = WalkthroughInput::Counterexample(CounterexampleWitnessInput {
        card_id: [3; 16],
        bucket: Bucket::Deterministic,
        source: WitnessSource::Miri,
        oracle_view: WalkthroughOracleView::AuthorView,
        opaque_failure_class: None,
        concrete_input: format!("token={secret}"),
        state_steps: steps,
        expected: "expected ok".to_owned(),
        actual: format!("leaked={secret}"),
        replay_argv: vec!["cargo".to_owned(), "test".to_owned()],
        anchor_digest: [4; 32],
    });
    let payload = build_walkthrough_payload(&author).unwrap_or_else(|e| panic!("author build: {e}"));
    match payload {
        WalkthroughPayload::Counterexample(card) => {
            assert_eq!(card.state_steps.len(), MAX_WALKTHROUGH_STEPS);
            assert_eq!(card.state_steps[0], "milestone 0");
            assert_eq!(card.state_steps[4], "milestone 9");
            assert!(!card.concrete_input.contains(secret));
            assert!(!card.actual.contains(secret));
            assert!(card.total_text_bytes() <= MAX_WALKTHROUGH_TOTAL_BYTES);
        }
        WalkthroughPayload::EscalationPath { .. } => panic!("expected Counterexample"),
    }
}

#[test]
fn holdout_blind_strips_raw_witness_and_bounds_oversized_fields() {
    let holdout = WalkthroughInput::Counterexample(CounterexampleWitnessInput {
        card_id: [5; 16],
        bucket: Bucket::Deterministic,
        source: WitnessSource::TpbtToken,
        oracle_view: WalkthroughOracleView::HoldoutBlind,
        opaque_failure_class: Some("invariant_breach_alpha".to_owned()),
        concrete_input: "SECRET_HOLDOUT_INPUT_9876".to_owned(),
        state_steps: vec!["SECRET_HOLDOUT_STEP_1234".to_owned()],
        expected: "SECRET_HOLDOUT_EXPECTED".to_owned(),
        actual: "SECRET_HOLDOUT_ACTUAL".to_owned(),
        replay_argv: vec!["--holdout-secret".to_owned()],
        anchor_digest: [6; 32],
    });
    let payload =
        build_walkthrough_payload(&holdout).unwrap_or_else(|e| panic!("holdout build: {e}"));
    let rendered = serde_json::to_string(&payload).unwrap_or_else(|e| panic!("json: {e}"));
    assert!(!rendered.contains("SECRET_HOLDOUT"));
    assert!(rendered.contains("invariant_breach_alpha"));
    if let WalkthroughPayload::Counterexample(card) = payload {
        assert!(card.replay_argv.is_empty());
    } else {
        panic!("expected Counterexample");
    }

    let huge = "a".repeat(MAX_WALKTHROUGH_FIELD_BYTES * 3);
    let huge_input = WalkthroughInput::Counterexample(CounterexampleWitnessInput {
        card_id: [7; 16],
        bucket: Bucket::Deterministic,
        source: WitnessSource::Proptest,
        oracle_view: WalkthroughOracleView::AuthorView,
        opaque_failure_class: None,
        concrete_input: huge.clone(),
        state_steps: vec![huge.clone(); 8],
        expected: huge.clone(),
        actual: huge.clone(),
        replay_argv: vec![huge; 4],
        anchor_digest: [8; 32],
    });
    let huge_payload =
        build_walkthrough_payload(&huge_input).unwrap_or_else(|e| panic!("huge build: {e}"));
    if let WalkthroughPayload::Counterexample(card) = huge_payload {
        assert!(card.concrete_input.len() <= MAX_WALKTHROUGH_FIELD_BYTES);
        assert_eq!(card.state_steps.len(), MAX_WALKTHROUGH_STEPS);
        assert!(card.total_text_bytes() <= MAX_WALKTHROUGH_TOTAL_BYTES);
    } else {
        panic!("expected Counterexample");
    }

    let esc = WalkthroughInput::Escalation(EscalationPathInput {
        entry_symbol: "scip:a.rs#entry".to_owned(),
        protected_root: Some("crates/srx-policy/src/engine.rs".to_owned()),
        call_chain: vec!["a::f".to_owned(), "srx_policy::eval".to_owned()],
        missing_edge_reason: "Reverse graph hit protected root.".to_owned(),
    });
    let esc_payload = build_walkthrough_payload(&esc).unwrap_or_else(|e| panic!("esc build: {e}"));
    assert!(matches!(
        esc_payload,
        WalkthroughPayload::EscalationPath { .. }
    ));
}

#[test]
fn receipt_card_marks_shadow_soak_batch_and_freezes_autoclear() {
    let obligations = [ob(
        ObligationKind::DocsOnly,
        true,
        vec![ev(
            EvidenceRefKind::Lane0Mechanical,
            EvidenceRefStatus::Passed,
            0,
        )],
        "Markdown links checked offline.",
    )];
    let soak_card = build_review_receipt_card(
        [9; 16],
        &obligations,
        &[],
        false,
        GraphCompleteness::Exact,
        false,
        false,
        4,
        false,
        true,
    )
    .unwrap_or_else(|e| panic!("soak card: {e}"));
    assert_eq!(soak_card.tier, ReviewTier::AutoVerified);
    assert!(soak_card.batch_approval_required);
    assert_eq!(soak_card.unverified_assumptions.len(), 1);

    let frozen_card = build_review_receipt_card(
        [9; 16],
        &obligations,
        &[],
        false,
        GraphCompleteness::Exact,
        false,
        false,
        5,
        true,
        true,
    )
    .unwrap_or_else(|e| panic!("frozen card: {e}"));
    assert_eq!(frozen_card.tier, ReviewTier::WalkthroughRequired);
    assert!(frozen_card.effective_frozen);
    assert!(!frozen_card.batch_approval_required);
    assert!(frozen_card.trigger_sentence.contains("frozen"));
}
