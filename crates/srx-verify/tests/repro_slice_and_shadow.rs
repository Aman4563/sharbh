#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `RFC-C1` causal slicing, FPP scrubbing, offline replay, and Pillar 4 diff.

use ed25519_dalek::{Signer, SigningKey};
use srx_policy::canonical_declassification_bytes;
use srx_proto::{
    ActionRisk, ContentDigest, DeclassificationReceipt, DivergencePoint, ReproOutcome, ScrubMode,
    TrustRank,
};
use srx_verify::{
    CandidateRunObservation, EphemeralFppKey, ShadowCaseResult, SliceTraceInput, VerifyError,
    compute_shadow_corpus_diff, detect_raw_dump_magic, run_repro_offline,
    slice_causal_trace_bundle,
};

fn sample_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

#[test]
fn rejects_all_raw_binary_and_db_dump_headers() {
    let cases: &[(&[u8], &str)] = &[
        (b"\x7fELF\x02\x01\x01\x00", "elf_binary_or_core"),
        (&[0xCF, 0xFA, 0xED, 0xFE, 0, 0], "macho_binary_or_core"),
        (&[0xFE, 0xED, 0xFA, 0xCF, 0, 0], "macho_binary_or_core"),
        (b"MZ\x90\x00", "pe_binary"),
        (b"MDMP\x93\xa7", "windows_minidump"),
        (b"SQLite format 3\0page", "sqlite_database_snapshot"),
        (b"PGDMP\x01\x0e", "postgres_custom_dump"),
    ];
    let sk = sample_key();
    let vk = sk.verifying_key().to_bytes();
    for (bytes, expected_kind) in cases {
        assert_eq!(detect_raw_dump_magic(bytes), Some(*expected_kind));
        let err = slice_causal_trace_bundle(&SliceTraceInput {
            trace_id: "trace-1",
            repo_id: "sharbh",
            session_id: [1u8; 16],
            branch_id: [2u8; 16],
            raw_slice_bytes: bytes,
            scrub_mode: ScrubMode::PseudonymizedEphemeral,
            declassification_receipt: None,
            receipt_verifying_key: &vk,
            now_ns: 1_000,
            source_date_epoch: 1_700_000_000,
            canary_tokens: &[],
            expected_exit_code: 1,
            worktree_oid: [3u8; 32],
        });
        assert!(matches!(err, Err(VerifyError::PolicyDenied(_))));
    }
}

#[test]
fn causal_slice_fpp_scrub_zero_leaks_and_declass_receipt_checks() {
    let sk = sample_key();
    let vk = sk.verifying_key().to_bytes();
    let raw = br#"[
      {"trace_id":"t-hit","name":"charge\u202Ecard","boundary":"http:stripe","email":"alice@secret.test","ip":"10.20.30.40","password":"CANARY_PASSWORD_99","other":"unrelated"},
      {"trace_id":"t-miss","name":"noise","secret":"SHOULD_NOT_APPEAR"}
    ]"#;
    let sealed = slice_causal_trace_bundle(&SliceTraceInput {
        trace_id: "t-hit",
        repo_id: "sharbh",
        session_id: [1u8; 16],
        branch_id: [2u8; 16],
        raw_slice_bytes: raw,
        scrub_mode: ScrubMode::PseudonymizedEphemeral,
        declassification_receipt: None,
        receipt_verifying_key: &vk,
        now_ns: 1_000,
        source_date_epoch: 1_700_000_000,
        canary_tokens: &["CANARY_PASSWORD_99", "SHOULD_NOT_APPEAR"],
        expected_exit_code: 1,
        worktree_oid: [3u8; 32],
    })
    .unwrap_or_else(|e| panic!("slice ok: {e}"));

    assert_eq!(sealed.bundle.trust_rank, TrustRank::UntrustedExternal);
    assert_eq!(sealed.bundle.span_count, 1);
    assert!(sealed.bundle.fidelity.dropped_fields >= 3);
    assert!(!sealed.bundle.distilled_summary.contains('\u{202E}'));
    let tape_json =
        serde_json::to_string(&sealed.tape).unwrap_or_else(|e| panic!("tape json: {e}"));
    assert!(!tape_json.contains("alice@secret.test"));
    assert!(!tape_json.contains("10.20.30.40"));
    assert!(!tape_json.contains("CANARY_PASSWORD_99"));
    assert!(!tape_json.contains("SHOULD_NOT_APPEAR"));

    // DeclassifiedPinned requires valid, unexpired, scope-matched receipt.
    let missing = slice_causal_trace_bundle(&SliceTraceInput {
        trace_id: "t-hit",
        repo_id: "sharbh",
        session_id: [1u8; 16],
        branch_id: [2u8; 16],
        raw_slice_bytes: raw,
        scrub_mode: ScrubMode::DeclassifiedPinned,
        declassification_receipt: None,
        receipt_verifying_key: &vk,
        now_ns: 1_000,
        source_date_epoch: 1_700_000_000,
        canary_tokens: &[],
        expected_exit_code: 1,
        worktree_oid: [3u8; 32],
    });
    assert!(matches!(missing, Err(VerifyError::PolicyDenied(_))));

    let matched_json = serde_json::to_vec(&vec![
        serde_json::from_str::<serde_json::Value>(
            r#"{"trace_id":"t-hit","name":"charge\u202Ecard","boundary":"http:stripe","email":"alice@secret.test","ip":"10.20.30.40","password":"CANARY_PASSWORD_99","other":"unrelated"}"#,
        )
        .unwrap_or_else(|e| panic!("parse: {e}")),
    ])
    .unwrap_or_else(|e| panic!("vec: {e}"));
    let digest = ContentDigest::compute(&matched_json);
    let mut receipt = DeclassificationReceipt {
        receipt_id: [0x11; 16],
        source_digest: digest,
        destination_scope: "repro:sharbh".to_owned(),
        action_risk: ActionRisk::LocalStateWrite,
        approved_by: "user:sarvex".to_owned(),
        expires_ns: 5_000,
        signature: [0u8; 64],
    };
    let sig = sk.sign(&canonical_declassification_bytes(&receipt));
    receipt.signature = sig.to_bytes();

    // Expired fails closed.
    let expired = slice_causal_trace_bundle(&SliceTraceInput {
        trace_id: "t-hit",
        repo_id: "sharbh",
        session_id: [1u8; 16],
        branch_id: [2u8; 16],
        raw_slice_bytes: raw,
        scrub_mode: ScrubMode::DeclassifiedPinned,
        declassification_receipt: Some(&receipt),
        receipt_verifying_key: &vk,
        now_ns: 9_000,
        source_date_epoch: 1_700_000_000,
        canary_tokens: &[],
        expected_exit_code: 1,
        worktree_oid: [3u8; 32],
    });
    assert!(matches!(expired, Err(VerifyError::PolicyDenied(_))));

    // Wrong repo scope fails closed.
    let wrong_scope = slice_causal_trace_bundle(&SliceTraceInput {
        trace_id: "t-hit",
        repo_id: "other-repo",
        session_id: [1u8; 16],
        branch_id: [2u8; 16],
        raw_slice_bytes: raw,
        scrub_mode: ScrubMode::DeclassifiedPinned,
        declassification_receipt: Some(&receipt),
        receipt_verifying_key: &vk,
        now_ns: 1_000,
        source_date_epoch: 1_700_000_000,
        canary_tokens: &[],
        expected_exit_code: 1,
        worktree_oid: [3u8; 32],
    });
    assert!(matches!(wrong_scope, Err(VerifyError::PolicyDenied(_))));

    // Valid receipt keeps trust_rank == 0 (UntrustedExternal).
    let ok = slice_causal_trace_bundle(&SliceTraceInput {
        trace_id: "t-hit",
        repo_id: "sharbh",
        session_id: [1u8; 16],
        branch_id: [2u8; 16],
        raw_slice_bytes: raw,
        scrub_mode: ScrubMode::DeclassifiedPinned,
        declassification_receipt: Some(&receipt),
        receipt_verifying_key: &vk,
        now_ns: 1_000,
        source_date_epoch: 1_700_000_000,
        canary_tokens: &[],
        expected_exit_code: 1,
        worktree_oid: [3u8; 32],
    })
    .unwrap_or_else(|e| panic!("declass ok: {e}"));
    assert_eq!(ok.bundle.trust_rank, TrustRank::UntrustedExternal);
    assert!(ok.bundle.declassification_receipt_id.is_some());

    // EphemeralFppKey zeroize test helper smoke check.
    let k1 = EphemeralFppKey::from_bytes([1u8; 32]);
    let k2 = EphemeralFppKey::from_bytes([2u8; 32]);
    assert_ne!(k1.as_bytes(), k2.as_bytes());
}

#[test]
fn seeded_faults_replay_deterministically_and_classify_divergences() {
    let sk = sample_key();
    let vk = sk.verifying_key().to_bytes();

    // >= 30 seeded faults reproduced identically 10x with 0 flips.
    for fault in 0u8..30 {
        let trace_id = format!("fault-{fault:02}");
        let raw = format!(r#"[{{"trace_id":"{trace_id}","name":"step-{fault}","boundary":"db"}}]"#);
        let sealed = slice_causal_trace_bundle(&SliceTraceInput {
            trace_id: &trace_id,
            repo_id: "sharbh",
            session_id: [fault; 16],
            branch_id: [fault; 16],
            raw_slice_bytes: raw.as_bytes(),
            scrub_mode: ScrubMode::PseudonymizedEphemeral,
            declassification_receipt: None,
            receipt_verifying_key: &vk,
            now_ns: 1_000,
            source_date_epoch: 1_700_000_000,
            canary_tokens: &[],
            expected_exit_code: 1,
            worktree_oid: [fault; 32],
        })
        .unwrap_or_else(|e| panic!("slice {trace_id}: {e}"));

        let res = run_repro_offline(&sealed.tape, 10, &[], |_iter, _t| {
            CandidateRunObservation::Failure {
                exit_code: 1,
                normalized_digest: [fault; 32],
            }
        })
        .unwrap_or_else(|e| panic!("run {trace_id}: {e}"));
        assert_eq!(res.outcome, ReproOutcome::ReproducedRed);
        assert_eq!(res.live_upstream_calls, 0);
        assert_eq!(res.runs_executed, 10);

        // Scrub-broken trace MUST classify TwinInfraDiverged, never FixedGreen.
        let broken = run_repro_offline(&sealed.tape, 3, &[], |_iter, _t| {
            CandidateRunObservation::InfraBroken {
                span_key: "fpp.email".to_owned(),
                reason: "pseudonymized email rejected by parser".to_owned(),
            }
        })
        .unwrap_or_else(|e| panic!("broken: {e}"));
        assert_eq!(broken.outcome, ReproOutcome::TwinInfraDiverged);
    }

    let raw = br#"[{"trace_id":"t-div","name":"charge","boundary":"http"}]"#;
    let sealed = slice_causal_trace_bundle(&SliceTraceInput {
        trace_id: "t-div",
        repo_id: "sharbh",
        session_id: [9u8; 16],
        branch_id: [9u8; 16],
        raw_slice_bytes: raw,
        scrub_mode: ScrubMode::PseudonymizedEphemeral,
        declassification_receipt: None,
        receipt_verifying_key: &vk,
        now_ns: 1_000,
        source_date_epoch: 1_700_000_000,
        canary_tokens: &[],
        expected_exit_code: 1,
        worktree_oid: [9u8; 32],
    })
    .unwrap_or_else(|e| panic!("slice t-div: {e}"));

    let green = run_repro_offline(&sealed.tape, 3, &[], |_, _| {
        CandidateRunObservation::Clean {
            normalized_digest: [0xAA; 32],
        }
    })
    .unwrap_or_else(|e| panic!("green: {e}"));
    assert_eq!(green.outcome, ReproOutcome::FixedGreen);

    let diverged = run_repro_offline(&sealed.tape, 3, &[], |_, _| {
        CandidateRunObservation::TapeMismatch(DivergencePoint {
            turn_seq: 0,
            span_key: "http.post.charge".to_owned(),
            reason: "request digest mismatch".to_owned(),
        })
    })
    .unwrap_or_else(|e| panic!("diverged: {e}"));
    assert_eq!(diverged.outcome, ReproOutcome::TapeDiverged);
    assert_eq!(
        diverged.divergence.as_ref().map(|d| d.span_key.as_str()),
        Some("http.post.charge")
    );

    let flaky = run_repro_offline(&sealed.tape, 3, &[], |iter, _| {
        if iter == 0 {
            CandidateRunObservation::Failure {
                exit_code: 1,
                normalized_digest: [1u8; 32],
            }
        } else {
            CandidateRunObservation::Clean {
                normalized_digest: [2u8; 32],
            }
        }
    })
    .unwrap_or_else(|e| panic!("flaky: {e}"));
    assert_eq!(flaky.outcome, ReproOutcome::NonDeterministicFlaky);
}

#[test]
fn shadow_corpus_diff_digest_is_order_independent_and_tracks_mask() {
    let a = ShadowCaseResult {
        repro_id: [1u8; 16],
        tape_sha256: [0x10; 32],
        base_outcome: ReproOutcome::ReproducedRed,
        head_outcome: ReproOutcome::ReproducedRed,
        norm_digest_equal: true,
    };
    let b = ShadowCaseResult {
        repro_id: [2u8; 16],
        tape_sha256: [0x20; 32],
        base_outcome: ReproOutcome::ReproducedRed,
        head_outcome: ReproOutcome::FixedGreen,
        norm_digest_equal: false,
    };
    let r1 = compute_shadow_corpus_diff([9u8; 16], &[a.clone(), b.clone()], None)
        .unwrap_or_else(|e| panic!("r1: {e}"));
    let r2 = compute_shadow_corpus_diff([9u8; 16], &[b.clone(), a.clone()], None)
        .unwrap_or_else(|e| panic!("r2: {e}"));
    assert_eq!(r1.counterfactual_diff_digest, r2.counterfactual_diff_digest);
    assert_eq!(r1.identical_count, 1);
    assert_eq!(r1.diverged_count, 1);
    assert_eq!(r1.diverged_repro_ids, vec![[2u8; 16]]);

    let masked = compute_shadow_corpus_diff([9u8; 16], &[a, b], Some([0xFF; 32]))
        .unwrap_or_else(|e| panic!("masked: {e}"));
    assert_ne!(
        r1.counterfactual_diff_digest,
        masked.counterfactual_diff_digest
    );
}
