#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Wire contract tests for `ADR-0040` `EXT_TAG_CAP_EXT_V2`, review, eval, and SDLC DTOs.

use srx_proto::{
    AUTOCLEAR_GLOBAL_SCOPE_ID, CAP_EXT_V2_MAX_BYTES, CAP_EXT_V2_MAX_TOKENS, ConflictSeverity,
    ConflictState, ConflictTier, ContractBatchAdvanceReq, ContractBatchCreateReq, ContractBatchGetReq, ContractBatchGetResp,
    ContractBatchListReq, ContractBatchListResp, ContractBatchRevertReq, ContractBatchRevertResp,
    ContractBatchState, ContractBatchSummary, ContractBatchVerifyReq, ContractRepoDraft,
    ContractRepoEntry, ContractRepoState, ContractStage, ContractTargetKind, CounterexampleCard,
    DismissedFeedbackRecord, EXT_CAP_CONTRACTS_V1, EXT_CAP_REVIEW_PROOF_V1, EXT_TAG_ASSURANCE_CARD,
    EXT_TAG_CAP_EXT_V2, EvalRunReport,
    EvalRunSpec, EvalStatus, EvidenceRef, EvidenceRefKind, EvidenceRefStatus, GraphCompleteness,
    IntentGroup, IntentSource, MAX_ACCEPT_RISK_TTL_NS, MAX_PENDING_HUMAN_REVIEWS,
    MAX_WALKTHROUGH_STEPS, ObligationKind, ProofObligation, ReceiptBlobV1, ReplayExecMode,
    ReviewDecideReq, ReviewDisposition, ReviewFreezeReq, ReviewProofGetReq, ReviewProofGetResp,
    ReviewQueueStatusResp, ReviewReceiptCard, ReviewTier, ReviewUnitSummary, ScrubbedCmd,
    SdlcProviderKind, SdlcSyncCursor, SdlcWebhookEnvelope, SemanticConflict, SyncModeKind,
    TestSummary, WalkthroughPayload, decode_cap_ext_v2, encode_cap_ext_v2, rpc_kind,
};

#[test]
fn cap_ext_v2_round_trip_and_bounds() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(EXT_TAG_CAP_EXT_V2, 0x0009);
    assert_ne!(EXT_TAG_CAP_EXT_V2, EXT_TAG_ASSURANCE_CARD);

    let encoded = encode_cap_ext_v2(&["review_v1", "sdlc_v1", "eval_wasm_v1"])?;
    assert_eq!(
        decode_cap_ext_v2(&encoded)?,
        vec![
            "review_v1".to_owned(),
            "sdlc_v1".to_owned(),
            "eval_wasm_v1".to_owned()
        ]
    );

    assert_eq!(
        decode_cap_ext_v2(&encode_cap_ext_v2(&[])?)?,
        Vec::<String>::new()
    );

    // Rejects >64 tokens.
    let too_many: Vec<&str> = vec!["a"; CAP_EXT_V2_MAX_TOKENS + 1];
    assert!(encode_cap_ext_v2(&too_many).is_err());

    // Rejects >4 KiB total encoded length.
    let big = "x".repeat(CAP_EXT_V2_MAX_BYTES);
    assert!(encode_cap_ext_v2(&[big.as_str()]).is_err());

    // Rejects empty and control-containing tokens.
    assert!(encode_cap_ext_v2(&[""]).is_err());
    assert!(encode_cap_ext_v2(&["bad\ntoken"]).is_err());

    // Rejects trailing bytes.
    let mut trailing = encoded;
    trailing.push(0x00);
    assert!(decode_cap_ext_v2(&trailing).is_err());

    // Rejects truncated input.
    assert!(decode_cap_ext_v2(&[0x01]).is_err());
    Ok(())
}

#[test]
fn convergence_opcode_ranges_are_disjoint() {
    const {
        assert!(rpc_kind::MANDRH_RANGE_START == 0x0D90);
        assert!(rpc_kind::MANDRH_RANGE_END == 0x0D9F);
        assert!(rpc_kind::REVIEW_RANGE_START == 0x0DD0);
        assert!(rpc_kind::REVIEW_RANGE_END == 0x0DDF);
        assert!(rpc_kind::SDLC_RANGE_START == 0x0DE0);
        assert!(rpc_kind::SDLC_RANGE_END == 0x0DEF);
        assert!(rpc_kind::MANDRH_RANGE_END < rpc_kind::VIEWPORT_RANGE_START);
        assert!(rpc_kind::TEAM_SPACES_RANGE_END < rpc_kind::REVIEW_RANGE_START);
        assert!(rpc_kind::REVIEW_RANGE_END < rpc_kind::SDLC_RANGE_START);
        assert!(rpc_kind::SDLC_RANGE_END < 0x0DF0);
        assert!(0x0DFF < rpc_kind::DRIVE_RANGE_START);
        assert!(rpc_kind::CMD_REVIEW_PROOF_GET == 0x0DD9);
        assert!(rpc_kind::CMD_REVIEW_DECIDE == 0x0DDA);
        assert!(rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR == 0x0DDB);
        assert!(rpc_kind::CMD_REVIEW_QUEUE_STATUS == 0x0DDD);
        // 0x0DDC stays unassigned.
        assert!(rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR + 2 == rpc_kind::CMD_REVIEW_QUEUE_STATUS);
    };
}

#[test]
fn review_proof_cap_token_and_dtos_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(EXT_CAP_REVIEW_PROOF_V1, "review_proof_v1");
    let encoded = encode_cap_ext_v2(&["review_v1", EXT_CAP_REVIEW_PROOF_V1])?;
    assert!(decode_cap_ext_v2(&encoded)?.contains(&EXT_CAP_REVIEW_PROOF_V1.to_owned()));

    let evidence = EvidenceRef {
        kind: EvidenceRefKind::Lane0Mechanical,
        blake3_digest: [0xAB; 32],
        producer_tier: 0,
        status: EvidenceRefStatus::Passed,
        counterfactual_diff_digest: Some([0xCD; 32]),
    };
    let obligation = ProofObligation {
        obligation_id: [0x01; 16],
        kind: ObligationKind::ScipExactRename,
        scope_symbol: "srx_proto::review::ReviewTier".to_owned(),
        satisfied: true,
        evidence_refs: vec![evidence],
        assumption_summary: "Exact SCIP graph".to_owned(),
    };
    obligation.validate()?;

    let receipt = ReviewReceiptCard {
        review_id: [0x02; 16],
        tier: ReviewTier::AutoVerified,
        trigger_sentence: "Mechanical rename across 14 files.".to_owned(),
        claim_proven: "Behavior preserved across exact callers.".to_owned(),
        unverified_assumptions: vec!["No dynamic reflection".to_owned()],
        batch_approval_required: true,
        policy_epoch: 1,
        effective_frozen: false,
    };
    receipt.validate()?;

    let card = CounterexampleCard {
        card_id: [0x03; 16],
        concrete_input: "limit=0".to_owned(),
        state_steps: vec!["step 1".to_owned(), "step 2".to_owned()],
        expected: "Err(InvalidLimit)".to_owned(),
        actual: "Ok(0)".to_owned(),
        replay_argv: vec!["srx".to_owned(), "review".to_owned()],
        anchor_digest: [0xEF; 32],
    };
    let walkthrough = WalkthroughPayload::Counterexample(card.clone());
    walkthrough.validate()?;

    // Rejects >5 causal milestone steps.
    let mut bad_card = card;
    bad_card.state_steps = vec!["s".to_owned(); MAX_WALKTHROUGH_STEPS + 1];
    assert!(bad_card.validate().is_err());

    let get_req = ReviewProofGetReq {
        review_id: [0x02; 16],
    };
    let get_resp = ReviewProofGetResp {
        receipt,
        obligations: vec![obligation],
        walkthrough: Some(walkthrough),
        walkthrough_cas_blake3: Some([0x44; 32]),
        global_epoch: 1,
        repo_epoch: 2,
        proof_bundle_blake3: [0x55; 32],
        wave_digest: [0x66; 32],
    };
    let decide_req = ReviewDecideReq {
        review_id: [0x02; 16],
        disposition: ReviewDisposition::AcceptRisk {
            reason: "Bounded fallback approved".to_owned(),
            expires_ns: 1_000 + MAX_ACCEPT_RISK_TTL_NS,
        },
        expected_global_epoch: 1,
        expected_repo_epoch: 2,
        expected_tier: ReviewTier::WalkthroughRequired,
        expected_proof_bundle_blake3: [0x55; 32],
        expected_wave_digest: [0x66; 32],
    };
    decide_req.validate(Some(1_000))?;
    assert!(decide_req.validate(Some(0)).is_err()); // TTL > 30d

    let freeze_req = ReviewFreezeReq {
        scope_id: AUTOCLEAR_GLOBAL_SCOPE_ID.to_owned(),
        reason: "INC-42".to_owned(),
    };
    freeze_req.validate()?;
    assert!(
        ReviewFreezeReq {
            scope_id: "invalid:scope".to_owned(),
            reason: "INC-42".to_owned(),
        }
        .validate()
        .is_err()
    );

    let queue_resp = ReviewQueueStatusResp {
        repo_id: "sharbh".to_owned(),
        pending_human_count: MAX_PENDING_HUMAN_REVIEWS,
        max_pending_human: MAX_PENDING_HUMAN_REVIEWS,
        dispatch_paused: true,
        global_epoch: 1,
        repo_epoch: 2,
        effective_frozen: true,
        auto_merge_allowed: false,
    };

    assert_eq!(
        serde_json::from_str::<ReviewProofGetReq>(&serde_json::to_string(&get_req)?)?,
        get_req
    );
    assert_eq!(
        postcard::from_bytes::<ReviewProofGetResp>(&postcard::to_allocvec(&get_resp)?)?,
        get_resp
    );
    assert_eq!(
        postcard::from_bytes::<ReviewDecideReq>(&postcard::to_allocvec(&decide_req)?)?,
        decide_req
    );
    assert_eq!(
        postcard::from_bytes::<ReviewFreezeReq>(&postcard::to_allocvec(&freeze_req)?)?,
        freeze_req
    );
    assert_eq!(
        postcard::from_bytes::<ReviewQueueStatusResp>(&postcard::to_allocvec(&queue_resp)?)?,
        queue_resp
    );
    Ok(())
}

#[test]
fn review_eval_and_sdlc_dtos_round_trip_json_and_postcard() -> Result<(), Box<dyn std::error::Error>>
{
    let conflict = SemanticConflict {
        conflict_id: [0x01; 16],
        worktree_a: "wt-a".to_owned(),
        worktree_b: "wt-b".to_owned(),
        tier: ConflictTier::Tier1Scip,
        symbol_key: "srx_proto::review::ReviewUnitSummary".to_owned(),
        severity: ConflictSeverity::Warn,
        completeness: GraphCompleteness::Exact,
        resolved_ns: None,
    };
    let receipt = ReceiptBlobV1 {
        receipt_id: [0x10; 16],
        task_id: [0x11; 16],
        session_id: [0x12; 16],
        snapshot_id: [0x13; 32],
        base_commit: [0x14; 32],
        diff_blake3: [0x15; 32],
        trace_ctx: Some([0x16; 24]),
        commands: vec![ScrubbedCmd {
            argv: vec!["cargo".to_owned(), "test".to_owned()],
            exit_code: 0,
            duration_ms: 42,
        }],
        test_summary: TestSummary {
            passed: 5,
            failed: 0,
            skipped: 0,
            duration_ms: 42,
        },
        semantic_conflicts: vec![conflict.clone()],
        policy_audit_id: [0x17; 16],
        cost_usd_micros: 1_250,
    };
    let unit = ReviewUnitSummary {
        review_id: [0x20; 16],
        task_id: [0x11; 16],
        change_id: "chg-1".to_owned(),
        base_commit: [0x14; 32],
        intent_groups_cas_blake3: [0x21; 32],
        latest_receipt_blake3: Some([0x22; 32]),
        conflict_state: ConflictState::Clean,
        graph_completeness: GraphCompleteness::Exact,
        updated_ns: 99,
    };
    let group = IntentGroup {
        group_id: [0x30; 16],
        module_path: "crates/srx-proto/src/review.rs".to_owned(),
        symbol_keys: vec!["ReviewUnitSummary".to_owned()],
        hunk_ids: vec!["h1".to_owned()],
        test_paths: vec!["crates/srx-proto/tests/convergence_wire.rs".to_owned()],
        source: IntentSource::DeterministicAst,
    };
    let dismissal = DismissedFeedbackRecord {
        dismissal_id: [0x40; 16],
        repo_id: "Tantrh/sharbh".to_owned(),
        rule_or_finding_id: "rule-1".to_owned(),
        symbol_fingerprint: [0x41; 32],
        reason: "intentional".to_owned(),
        actor_id: "sarvex".to_owned(),
        created_ns: 123,
    };
    let eval_spec = EvalRunSpec {
        eval_run_id: [0x50; 16],
        suite_name: "smoke".to_owned(),
        candidate_model: "local-7b".to_owned(),
        rules_sha256: [0x51; 32],
        cap_usd_micros: 10_000_000,
        exec_mode: ReplayExecMode::StubReplayed,
        wasm_verifier_blake3: Some([0x52; 32]),
    };
    let eval_report = EvalRunReport {
        eval_run_id: [0x50; 16],
        tasks_total: 10,
        tasks_passed: 9,
        conflicts_count: 1,
        spent_usd_micros: 450_000,
        report_cas_blake3: [0x53; 32],
        status: EvalStatus::Completed,
    };
    let env = SdlcWebhookEnvelope {
        provider: SdlcProviderKind::Linear,
        delivery_id: "del-1".to_owned(),
        origin_trace_id: [0x60; 16],
        hop_count: 1,
        trust_rank: 0,
        payload_sha256: [0x61; 32],
        body_cas_blake3: [0x62; 32],
        received_ns: 777,
    };
    let cursor = SdlcSyncCursor {
        provider: SdlcProviderKind::Jira,
        external_id: "SRX-42".to_owned(),
        correlation_id: "corr-42".to_owned(),
        last_event_sha256: [0x63; 32],
        updated_ns: 888,
    };

    assert_eq!(
        serde_json::from_str::<ReceiptBlobV1>(&serde_json::to_string(&receipt)?)?,
        receipt
    );
    assert_eq!(
        postcard::from_bytes::<ReceiptBlobV1>(&postcard::to_allocvec(&receipt)?)?,
        receipt
    );
    assert_eq!(
        serde_json::from_str::<ReviewUnitSummary>(&serde_json::to_string(&unit)?)?,
        unit
    );
    assert_eq!(
        postcard::from_bytes::<ReviewUnitSummary>(&postcard::to_allocvec(&unit)?)?,
        unit
    );
    assert_eq!(
        serde_json::from_str::<IntentGroup>(&serde_json::to_string(&group)?)?,
        group
    );
    assert_eq!(
        postcard::from_bytes::<IntentGroup>(&postcard::to_allocvec(&group)?)?,
        group
    );
    assert_eq!(
        serde_json::from_str::<SemanticConflict>(&serde_json::to_string(&conflict)?)?,
        conflict
    );
    assert_eq!(
        postcard::from_bytes::<SemanticConflict>(&postcard::to_allocvec(&conflict)?)?,
        conflict
    );
    assert_eq!(
        serde_json::from_str::<DismissedFeedbackRecord>(&serde_json::to_string(&dismissal)?)?,
        dismissal
    );
    assert_eq!(
        postcard::from_bytes::<DismissedFeedbackRecord>(&postcard::to_allocvec(&dismissal)?)?,
        dismissal
    );
    assert_eq!(
        serde_json::from_str::<EvalRunSpec>(&serde_json::to_string(&eval_spec)?)?,
        eval_spec
    );
    assert_eq!(
        postcard::from_bytes::<EvalRunSpec>(&postcard::to_allocvec(&eval_spec)?)?,
        eval_spec
    );
    assert_eq!(
        serde_json::from_str::<EvalRunReport>(&serde_json::to_string(&eval_report)?)?,
        eval_report
    );
    assert_eq!(
        postcard::from_bytes::<EvalRunReport>(&postcard::to_allocvec(&eval_report)?)?,
        eval_report
    );
    assert_eq!(
        serde_json::from_str::<SdlcWebhookEnvelope>(&serde_json::to_string(&env)?)?,
        env
    );
    assert_eq!(
        postcard::from_bytes::<SdlcWebhookEnvelope>(&postcard::to_allocvec(&env)?)?,
        env
    );
    assert_eq!(
        serde_json::from_str::<SdlcSyncCursor>(&serde_json::to_string(&cursor)?)?,
        cursor
    );
    assert_eq!(
        postcard::from_bytes::<SdlcSyncCursor>(&postcard::to_allocvec(&cursor)?)?,
        cursor
    );
    assert_eq!(
        SyncModeKind::parse_str(SyncModeKind::LocalSolo.as_str()),
        Some(SyncModeKind::LocalSolo)
    );
    assert_eq!(
        SdlcProviderKind::parse_str(SdlcProviderKind::Datadog.as_str()),
        Some(SdlcProviderKind::Datadog)
    );

    // deny_unknown_fields must fail closed on extra fields.
    let mut bad_unit = serde_json::to_value(&unit)?;
    bad_unit["extra"] = serde_json::json!(true);
    assert!(serde_json::from_value::<ReviewUnitSummary>(bad_unit).is_err());

    let mut bad_eval = serde_json::to_value(&eval_spec)?;
    bad_eval["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<EvalRunSpec>(bad_eval).is_err());

    let mut bad_env = serde_json::to_value(&env)?;
    bad_env["extra"] = serde_json::json!("nope");
    assert!(serde_json::from_value::<SdlcWebhookEnvelope>(bad_env).is_err());

    Ok(())
}

#[test]
fn contracts_opcode_range_cap_token_and_dtos_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    const {
        assert!(rpc_kind::CMD_CONTRACT_BATCH_CREATE == 0x0DE5);
        assert!(rpc_kind::CMD_CONTRACT_BATCH_GET == 0x0DE6);
        assert!(rpc_kind::CMD_CONTRACT_BATCH_LIST == 0x0DE7);
        assert!(rpc_kind::CMD_CONTRACT_BATCH_VERIFY == 0x0DE8);
        assert!(rpc_kind::CMD_CONTRACT_BATCH_ADVANCE == 0x0DE9);
        assert!(rpc_kind::CMD_CONTRACT_BATCH_REVERT == 0x0DEA);
        assert!(rpc_kind::CMD_CONTRACT_BATCH_CREATE > rpc_kind::CMD_SDLC_CURSOR_RESET);
        assert!(rpc_kind::CMD_CONTRACT_BATCH_REVERT < rpc_kind::SDLC_RANGE_END);
    };

    assert_eq!(EXT_CAP_CONTRACTS_V1, "contracts_v1");
    let encoded = encode_cap_ext_v2(&[EXT_CAP_REVIEW_PROOF_V1, EXT_CAP_CONTRACTS_V1])?;
    assert!(decode_cap_ext_v2(&encoded)?.contains(&EXT_CAP_CONTRACTS_V1.to_owned()));

    let draft_a = ContractRepoDraft {
        repo_id: "sharbh".to_owned(),
        repo_rel_path: "crates/srx-proto".to_owned(),
        target_branch: "main".to_owned(),
        stage: ContractStage::Expand,
        oid_algo: 1,
        depends_on: vec![],
        command_argv: None,
    };
    let draft_b = ContractRepoDraft {
        repo_id: "mandrh".to_owned(),
        repo_rel_path: "mandrh-core".to_owned(),
        target_branch: "main".to_owned(),
        stage: ContractStage::Migrate,
        oid_algo: 1,
        depends_on: vec!["sharbh".to_owned()],
        command_argv: Some(vec!["cargo".to_owned(), "check".to_owned()]),
    };
    let create_req = ContractBatchCreateReq {
        idempotency_key: [0x11; 16],
        project_id: [0x22; 16],
        target_kind: ContractTargetKind::CargoPatchOverlay,
        repos: vec![draft_a, draft_b],
        summary: "Align srx-proto DTOs".to_owned(),
    };
    create_req.validate()?;
    assert_eq!(
        postcard::from_bytes::<ContractBatchCreateReq>(&postcard::to_allocvec(&create_req)?)?,
        create_req
    );

    let mut bad_path = create_req.clone();
    bad_path.repos[0].repo_rel_path = "../escape".to_owned();
    assert!(bad_path.validate().is_err());

    let mut bad_dep = create_req;
    bad_dep.repos[1].depends_on = vec!["unknown".to_owned()];
    assert!(bad_dep.validate().is_err());

    let summary = ContractBatchSummary {
        batch_id: [0x33; 16],
        project_id: [0x22; 16],
        contract_tx_id: [0x44; 16],
        target_kind: ContractTargetKind::OpenApi,
        stage: ContractStage::Expand,
        state: ContractBatchState::Draft,
        repo_count: 1,
        skew_ok: false,
        revert_verified: false,
        manifest_cas_blake3: [0x55; 32],
        updated_ns: 1_000,
    };
    let entry = ContractRepoEntry {
        batch_id: [0x33; 16],
        repo_id: "sharbh".to_owned(),
        repo_rel_path: "crates/srx-proto".to_owned(),
        target_branch: "main".to_owned(),
        stage: ContractStage::Expand,
        state: ContractRepoState::Pending,
        staging_ref: "refs/heads/srx-contract/33333333333333333333333333333333".to_owned(),
        expected_tip_oid: None,
        revert_commit_oid: None,
        verifier_digest: None,
        depends_on: vec![],
        updated_ns: 1_000,
    };
    let get_resp = ContractBatchGetResp {
        summary: summary.clone(),
        repos: vec![entry],
        skew_matrix: vec![],
        traceparent: "00-0123456789abcdef0123456789abcdef-0123456789abcdef-01".to_owned(),
    };
    assert_eq!(
        postcard::from_bytes::<ContractBatchGetResp>(&postcard::to_allocvec(&get_resp)?)?,
        get_resp
    );

    let get_req = ContractBatchGetReq {
        batch_id: [0x33; 16],
    };
    let list_req = ContractBatchListReq {
        project_id: Some([0x22; 16]),
        stage: Some(ContractStage::Expand),
        limit: 10,
    };
    list_req.validate()?;
    let list_resp = ContractBatchListResp {
        batches: vec![summary],
    };
    let verify_req = ContractBatchVerifyReq {
        batch_id: [0x33; 16],
        dry_run: true,
        expected_manifest_blake3: [0x55; 32],
    };
    let adv_req = ContractBatchAdvanceReq {
        batch_id: [0x33; 16],
        target_stage: ContractStage::Expand,
        expected_state: ContractBatchState::Verified,
        expected_manifest_blake3: [0x55; 32],
        human_confirmed: true,
    };
    let rev_req = ContractBatchRevertReq {
        batch_id: [0x33; 16],
        plan_only: true,
        reason: "Skew check failed in consumer".to_owned(),
        expected_state: ContractBatchState::Migrating,
    };
    rev_req.validate()?;
    let rev_resp = ContractBatchRevertResp {
        batch_id: [0x33; 16],
        blast_radius_label: "Unmerged PR Set [Reversible]".to_owned(),
        revert_order: vec!["mandrh".to_owned(), "sharbh".to_owned()],
        audit_event_id: [0x77; 16],
        state: ContractBatchState::Reverted,
    };

    assert_eq!(
        postcard::from_bytes::<ContractBatchGetReq>(&postcard::to_allocvec(&get_req)?)?,
        get_req
    );
    assert_eq!(
        postcard::from_bytes::<ContractBatchListResp>(&postcard::to_allocvec(&list_resp)?)?,
        list_resp
    );
    assert_eq!(
        postcard::from_bytes::<ContractBatchVerifyReq>(&postcard::to_allocvec(&verify_req)?)?,
        verify_req
    );
    assert_eq!(
        postcard::from_bytes::<ContractBatchAdvanceReq>(&postcard::to_allocvec(&adv_req)?)?,
        adv_req
    );
    assert_eq!(
        postcard::from_bytes::<ContractBatchRevertResp>(&postcard::to_allocvec(&rev_resp)?)?,
        rev_resp
    );

    let narrow = ReviewDisposition::NarrowPrecondition {
        contract_batch_id: [0x33; 16],
        reason: "Drop optional v0 field after Migrate".to_owned(),
        precondition_digest: [0x88; 32],
    };
    assert_eq!(narrow.as_str(), "NarrowPrecondition");
    narrow.validate(None)?;
    assert!(
        ReviewDisposition::NarrowPrecondition {
            contract_batch_id: [0u8; 16],
            reason: "bad".to_owned(),
            precondition_digest: [0x88; 32],
        }
        .validate(None)
        .is_err()
    );
    assert!(
        ReviewDisposition::NarrowPrecondition {
            contract_batch_id: [0x33; 16],
            reason: "  ".to_owned(),
            precondition_digest: [0x88; 32],
        }
        .validate(None)
        .is_err()
    );
    assert!(
        ReviewDisposition::NarrowPrecondition {
            contract_batch_id: [0x33; 16],
            reason: "bad\u{202E}bidi".to_owned(),
            precondition_digest: [0x88; 32],
        }
        .validate(None)
        .is_err()
    );
    Ok(())
}
