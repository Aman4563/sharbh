#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Wire contract tests for `RFC-C1` incident reproducers (`EXT_CAP_REPRO_V1`, `0x0DBC..=0x0DBF`).

use srx_proto::frontier::{
    DivergencePoint, FidelityBadge, MAX_REPRO_REPEAT_COUNT, MAX_REPRO_SLICE_BYTES,
    MAX_SHADOW_CORPUS_TAPES, ReproBundleIngestReq, ReproInspectResp, ReproOutcome,
    ReproRunOfflineReq, ReproShadowReplayReq, ReproShadowReplayResp, ScrubMode,
};
use srx_proto::version::{
    CapFlags, EXT_CAP_CONTRACTS_V1, EXT_CAP_REPRO_V1, EXT_CAP_REVIEW_PROOF_V1, decode_cap_ext_v2,
    encode_cap_ext_v2, rpc_kind,
};

#[test]
fn ext_cap_repro_v1_round_trips_without_touching_cap_flags() {
    let encoded = encode_cap_ext_v2(&[
        EXT_CAP_REVIEW_PROOF_V1,
        EXT_CAP_CONTRACTS_V1,
        EXT_CAP_REPRO_V1,
    ])
    .unwrap_or_else(|e| panic!("encode cap_ext_v2: {e}"));
    let decoded = decode_cap_ext_v2(&encoded).unwrap_or_else(|e| panic!("decode cap_ext_v2: {e}"));
    assert_eq!(
        decoded,
        vec![
            EXT_CAP_REVIEW_PROOF_V1,
            EXT_CAP_CONTRACTS_V1,
            EXT_CAP_REPRO_V1,
        ]
    );
    // Primary u64 CapFlags bits 52..=63 remain free (bit 51 is WORKFLOW_PARITY_V1 on main).
    let reserved_high = !0u64 << 52;
    assert_eq!(CapFlags::all().bits() & reserved_high, 0);
}

#[test]
fn repro_opcodes_occupy_frontier_tail_disjointly() {
    let ops = [
        rpc_kind::CMD_REPRO_BUNDLE_INGEST,
        rpc_kind::CMD_REPRO_RUN_OFFLINE,
        rpc_kind::CMD_REPRO_INSPECT,
        rpc_kind::CMD_REPRO_SHADOW_REPLAY,
    ];
    assert_eq!(ops, [0x0DBC, 0x0DBD, 0x0DBE, 0x0DBF]);
    for op in ops {
        assert!((rpc_kind::FRONTIER_RANGE_START..=rpc_kind::FRONTIER_RANGE_END).contains(&op));
        assert!(op > rpc_kind::CMD_RULE_QUARANTINE);
        assert!(op < rpc_kind::TEAM_SPACES_RANGE_START);
    }
}

#[test]
fn repro_dtos_enforce_bounds_and_deny_unknown_fields() {
    for outcome in [
        ReproOutcome::Pending,
        ReproOutcome::ReproducedRed,
        ReproOutcome::FixedGreen,
        ReproOutcome::TapeDiverged,
        ReproOutcome::TwinInfraDiverged,
        ReproOutcome::NonDeterministicFlaky,
    ] {
        assert_eq!(ReproOutcome::parse_str(outcome.as_str()), Some(outcome));
        assert!(!outcome.dev_label().is_empty());
    }
    assert_eq!(ReproOutcome::parse_str("SilentlyGreen"), None);

    for scrub in [
        ScrubMode::PseudonymizedEphemeral,
        ScrubMode::DeclassifiedPinned,
    ] {
        assert_eq!(ScrubMode::parse_str(scrub.as_str()), Some(scrub));
        assert!(!scrub.dev_label().is_empty());
    }

    let ok_ingest = ReproBundleIngestReq {
        trace_id: "trace-001".to_owned(),
        repo_id: "sharbh".to_owned(),
        session_id: [1u8; 16],
        turn_seq: 4,
        raw_slice_bytes: br#"{"trace_id":"trace-001"}"#.to_vec(),
        scrub_mode: ScrubMode::PseudonymizedEphemeral,
        declassification_receipt_b64: None,
        canary_tokens: vec!["CANARY_ABC".to_owned()],
    };
    assert!(ok_ingest.validate().is_ok());

    let mut missing_receipt = ok_ingest.clone();
    missing_receipt.scrub_mode = ScrubMode::DeclassifiedPinned;
    assert!(missing_receipt.validate().is_err());

    let mut bidi_trace = ok_ingest.clone();
    bidi_trace.trace_id = "bad\u{202E}trace".to_owned();
    assert!(bidi_trace.validate().is_err());

    let mut oversized = ok_ingest;
    oversized.raw_slice_bytes = vec![0u8; MAX_REPRO_SLICE_BYTES + 1];
    assert!(oversized.validate().is_err());

    assert!(
        ReproRunOfflineReq {
            repro_id: [2u8; 16],
            repeat_count: 0,
        }
        .validate()
        .is_err()
    );
    assert!(
        ReproRunOfflineReq {
            repro_id: [2u8; 16],
            repeat_count: MAX_REPRO_REPEAT_COUNT + 1,
        }
        .validate()
        .is_err()
    );
    assert!(
        ReproRunOfflineReq {
            repro_id: [2u8; 16],
            repeat_count: 3,
        }
        .validate()
        .is_ok()
    );

    let too_many_tapes = ReproShadowReplayReq {
        review_id: [3u8; 16],
        repo_id: "sharbh".to_owned(),
        base_oid: [4u8; 32],
        head_oid: [5u8; 32],
        corpus_tape_digests: vec![[6u8; 32]; MAX_SHADOW_CORPUS_TAPES + 1],
        intentional_delta_mask: None,
    };
    assert!(too_many_tapes.validate().is_err());

    let resp = ReproInspectResp {
        repro_id: [1u8; 16],
        trace_id: "trace-001".to_owned(),
        repo_id: "sharbh".to_owned(),
        linked_turn_id: [2u8; 16],
        tape_cas_blake3: [3u8; 32],
        outcome: ReproOutcome::TapeDiverged,
        scrub_mode: ScrubMode::PseudonymizedEphemeral,
        fidelity: FidelityBadge {
            captured_boundaries: vec!["http:GET /v1/pay".to_owned()],
            stubbed_boundaries: vec!["clock:utc".to_owned()],
            dropped_fields: 1,
            airgap_only: true,
        },
        divergence: Some(DivergencePoint {
            turn_seq: 4,
            span_key: "http.post.charge".to_owned(),
            reason: "request body digest mismatch".to_owned(),
        }),
        proof_decayed: false,
        created_ns: 1_700_000_000_000,
    };
    let json = serde_json::to_string(&resp).unwrap_or_else(|e| panic!("encode resp: {e}"));
    let parsed: ReproInspectResp =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("decode resp: {e}"));
    assert_eq!(parsed, resp);
    assert!(serde_json::from_str::<ReproInspectResp>(&json.replace("}", ",\"extra\":1}")).is_err());

    let shadow_resp = ReproShadowReplayResp {
        review_id: [9u8; 16],
        identical_count: 10,
        diverged_count: 1,
        infra_error_count: 0,
        counterfactual_diff_digest: [7u8; 32],
        diverged_repro_ids: vec![[8u8; 16]],
    };
    let sjson =
        serde_json::to_string(&shadow_resp).unwrap_or_else(|e| panic!("encode shadow: {e}"));
    assert_eq!(
        serde_json::from_str::<ReproShadowReplayResp>(&sjson)
            .unwrap_or_else(|e| panic!("decode shadow: {e}")),
        shadow_resp
    );
}
