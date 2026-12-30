#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Tests for `srx-verify` cross-repo skew checks, overlay guards, and `ContractCommandBackend` (`RFC-B`).

use srx_proto::{EvidenceRefKind, EvidenceRefStatus, GraphCompleteness};
use srx_verify::{
    CargoPatchOverlayGuard, ContractCommandBackend, OpenApiContractSpec, ProtoContractSpec,
    VerifierBackend, check_export_signature_skew, check_openapi_skew, check_protobuf_skew,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn openapi_and_protobuf_skew_catch_breaking_changes() {
    let base_api = OpenApiContractSpec {
        revision: "N-1".to_owned(),
        endpoints: BTreeMap::from([(
            "GET /v1/users".to_owned(),
            BTreeMap::from([
                ("id".to_owned(), ("string".to_owned(), true)),
                ("name".to_owned(), ("string".to_owned(), false)),
            ]),
        )]),
    };
    let additive_api = OpenApiContractSpec {
        revision: "N".to_owned(),
        endpoints: BTreeMap::from([(
            "GET /v1/users".to_owned(),
            BTreeMap::from([
                ("id".to_owned(), ("string".to_owned(), true)),
                ("name".to_owned(), ("string".to_owned(), false)),
                ("email".to_owned(), ("string".to_owned(), false)),
            ]),
        )]),
    };
    let ok_cells = check_openapi_skew("api", "web", &base_api, &additive_api);
    assert_eq!(ok_cells.len(), 2);
    assert!(ok_cells.iter().all(|c| c.compatible));
    assert!(
        ok_cells
            .iter()
            .all(|c| c.evidence_ref.kind == EvidenceRefKind::ContractCheck
                && c.evidence_ref.status == EvidenceRefStatus::Passed)
    );

    let breaking_api = OpenApiContractSpec {
        revision: "N".to_owned(),
        endpoints: BTreeMap::from([(
            "GET /v1/users".to_owned(),
            BTreeMap::from([
                ("id".to_owned(), ("integer".to_owned(), true)),
                ("name".to_owned(), ("string".to_owned(), true)),
            ]),
        )]),
    };
    let bad_cells = check_openapi_skew("api", "web", &base_api, &breaking_api);
    assert!(bad_cells.iter().any(|c| !c.compatible));
    assert!(
        bad_cells
            .iter()
            .any(|c| c.evidence_ref.status == EvidenceRefStatus::CounterexampleFound)
    );

    let base_proto = ProtoContractSpec {
        revision: "N-1".to_owned(),
        messages: BTreeMap::from([(
            "User".to_owned(),
            BTreeMap::from([
                (1, ("id".to_owned(), "string".to_owned())),
                (2, ("role".to_owned(), "string".to_owned())),
            ]),
        )]),
        reserved_tags: BTreeMap::new(),
        enums: BTreeMap::from([(
            "Tier".to_owned(),
            BTreeSet::from(["FREE".to_owned(), "PRO".to_owned()]),
        )]),
    };
    let bad_proto = ProtoContractSpec {
        revision: "N".to_owned(),
        messages: BTreeMap::from([(
            "User".to_owned(),
            BTreeMap::from([(1, ("user_id".to_owned(), "string".to_owned()))]),
        )]),
        reserved_tags: BTreeMap::new(),
        enums: BTreeMap::from([("Tier".to_owned(), BTreeSet::from(["FREE".to_owned()]))]),
    };
    let proto_cells = check_protobuf_skew("proto", "mandrh", &base_proto, &bad_proto);
    assert!(proto_cells.iter().any(|c| !c.compatible));

    // Truncated SCIP snapshot fails closed to Incomplete.
    let trunc = check_export_signature_skew(GraphCompleteness::Truncated, [0xAA; 32], false);
    assert_eq!(trunc.status, EvidenceRefStatus::Incomplete);
}

#[test]
fn cargo_patch_overlay_cleans_up_on_drop_and_rejects_inside_repo() -> TestResult {
    let base = std::env::temp_dir().join(format!("srx-overlay-test-{}", Uuid::now_v7()));
    let repo = base.join("repo");
    let scratch = base.join("scratch");
    fs::create_dir_all(&repo)?;
    fs::create_dir_all(&scratch)?;

    let patches = BTreeMap::from([("srx-proto".to_owned(), PathBuf::from("/tmp/cand/srx-proto"))]);
    assert!(CargoPatchOverlayGuard::create(&repo, &repo, &patches).is_err());

    let overlay_dir = {
        let guard = CargoPatchOverlayGuard::create(&scratch, &repo, &patches)?;
        assert!(guard.config_toml_path().is_file());
        let content = fs::read_to_string(guard.config_toml_path())?;
        assert!(content.contains("[patch.crates-io]"));
        assert!(content.contains("srx-proto = { path = \"/tmp/cand/srx-proto\" }"));
        guard.dir().to_path_buf()
    };
    assert!(!overlay_dir.exists(), "overlay dir must be deleted on Drop");

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn command_backend_blocks_shells_and_passes_two_halves_liveness() -> TestResult {
    let allow = BTreeSet::from(["true".to_owned(), "sh".to_owned()]);
    assert!(
        ContractCommandBackend::new(
            "bad-shell",
            "1.0",
            vec!["sh".to_owned(), "-c".to_owned(), "echo hi".to_owned()],
            allow.clone(),
            BTreeSet::new(),
            Duration::from_secs(5),
        )
        .is_err()
    );
    assert!(
        ContractCommandBackend::new(
            "not-allowed",
            "1.0",
            vec!["cargo".to_owned(), "check".to_owned()],
            allow.clone(),
            BTreeSet::new(),
            Duration::from_secs(5),
        )
        .is_err()
    );

    let backend = ContractCommandBackend::new(
        "contract-check",
        "1.0",
        vec!["true".to_owned()],
        allow,
        BTreeSet::new(),
        Duration::from_secs(5),
    )?;
    let liveness = backend.run_liveness()?;
    assert!(liveness.clean_twin_passed);
    assert!(liveness.planted_positive_caught);
    assert!(liveness.inert_code.is_none());
    Ok(())
}
