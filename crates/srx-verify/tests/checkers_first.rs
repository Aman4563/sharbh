#![forbid(unsafe_code)]

//! Tier 1 tests for `RFC-H1` `Lane 0` `Checkers-First` enforcement matrix.

use srx_lint::SteGlossary;
use srx_proto::{ChangeId, DeliveryMode, Oid, RepoHashAlgo, TaskKind, VerifyLane};
use srx_verify::{
    SteLintBackend, VerifyError, VerifyRequest, VerifyScheduler, enforce_lane0_checkers_first,
    requires_checkers_first,
};
use std::fs;
use uuid::Uuid;

fn make_req(
    root: &str,
    delivery_mode: DeliveryMode,
    task_kind: TaskKind,
    changed_paths: Vec<String>,
) -> VerifyRequest {
    VerifyRequest {
        change_id: ChangeId([1u8; 16]),
        tree_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [2u8; 32],
        },
        lane: VerifyLane::Lane0,
        worktree_root: root.to_owned(),
        changed_paths,
        eval_utc: "2026-12-31T00:00:00Z".to_owned(),
        timeout_ms: 5_000,
        rlimit: None,
        delivery_mode,
        task_kind,
    }
}

#[test]
fn checkers_first_matrix_and_scratch_to_verified_upgrade() {
    let protected = vec!["crates/srx-policy/policies/baseline.cedar".to_owned()];
    let regular_rs = vec!["crates/srx-kit/src/focus.rs".to_owned()];
    let docs_md = vec!["design/attention.md".to_owned()];

    // Verified + protected + any TaskKind => required.
    for kind in [
        TaskKind::Feature,
        TaskKind::Refactor,
        TaskKind::Bugfix,
        TaskKind::Regression,
    ] {
        assert_eq!(
            requires_checkers_first(DeliveryMode::Verified, kind, &protected),
            (true, DeliveryMode::Verified)
        );
        let req = make_req(".", DeliveryMode::Verified, kind, protected.clone());
        assert!(matches!(
            enforce_lane0_checkers_first(&req),
            Err(VerifyError::CheckersFirstMissing { uncovered_paths })
                if uncovered_paths == protected
        ));
    }

    // Verified + non-protected + Bugfix/Regression => required.
    for kind in [TaskKind::Bugfix, TaskKind::Regression] {
        assert_eq!(
            requires_checkers_first(DeliveryMode::Verified, kind, &regular_rs),
            (true, DeliveryMode::Verified)
        );
        let req = make_req(".", DeliveryMode::Verified, kind, regular_rs.clone());
        assert!(matches!(
            enforce_lane0_checkers_first(&req),
            Err(VerifyError::CheckersFirstMissing { uncovered_paths })
                if uncovered_paths == regular_rs
        ));
        let md_req = make_req(".", DeliveryMode::Verified, kind, docs_md.clone());
        assert_eq!(
            enforce_lane0_checkers_first(&md_req),
            Ok(DeliveryMode::Verified)
        );
    }

    // Verified + non-protected + Feature/Refactor => not required.
    for kind in [TaskKind::Feature, TaskKind::Refactor] {
        assert_eq!(
            requires_checkers_first(DeliveryMode::Verified, kind, &regular_rs),
            (false, DeliveryMode::Verified)
        );
        let req = make_req(".", DeliveryMode::Verified, kind, regular_rs.clone());
        assert_eq!(
            enforce_lane0_checkers_first(&req),
            Ok(DeliveryMode::Verified)
        );
    }

    // Scratch + protected => upgrades effective mode to Verified and requires Checkers-First.
    assert_eq!(
        requires_checkers_first(DeliveryMode::Scratch, TaskKind::Feature, &protected),
        (true, DeliveryMode::Verified)
    );
    let scratch_prot = make_req(
        ".",
        DeliveryMode::Scratch,
        TaskKind::Feature,
        protected.clone(),
    );
    assert!(matches!(
        enforce_lane0_checkers_first(&scratch_prot),
        Err(VerifyError::CheckersFirstMissing { uncovered_paths })
            if uncovered_paths == protected
    ));

    // Scratch + non-protected + any TaskKind => not required.
    for kind in [
        TaskKind::Feature,
        TaskKind::Refactor,
        TaskKind::Bugfix,
        TaskKind::Regression,
    ] {
        assert_eq!(
            requires_checkers_first(DeliveryMode::Scratch, kind, &regular_rs),
            (false, DeliveryMode::Scratch)
        );
        let req = make_req(".", DeliveryMode::Scratch, kind, regular_rs.clone());
        assert_eq!(
            enforce_lane0_checkers_first(&req),
            Ok(DeliveryMode::Scratch)
        );
    }

    // Empty changed_paths is trivially covered.
    let empty_req = make_req(".", DeliveryMode::Verified, TaskKind::Bugfix, Vec::new());
    assert_eq!(
        enforce_lane0_checkers_first(&empty_req),
        Ok(DeliveryMode::Verified)
    );
}

#[test]
fn scheduler_enforces_checkers_first_on_lane0_before_execution()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("srx-verify-cf-{}", Uuid::now_v7()));
    fs::create_dir_all(dir.join("crates/srx-policy/policies"))?;
    let cedar_rel = "crates/srx-policy/policies/baseline.cedar".to_owned();
    fs::write(dir.join(&cedar_rel), "permit(principal, action, resource);")?;
    let md_rel = "README.md".to_owned();
    fs::write(dir.join(&md_rel), "Run cargo test.\n")?;

    let mut scheduler = VerifyScheduler::new();
    let backend = SteLintBackend::new(SteGlossary::default());

    let bad = make_req(
        &dir.to_string_lossy(),
        DeliveryMode::Scratch,
        TaskKind::Feature,
        vec![cedar_rel.clone()],
    );
    let err = scheduler.run_backend(&backend, &bad, [0u8; 32], [0u8; 32], 1_000);
    assert!(matches!(
        err,
        Err(VerifyError::CheckersFirstMissing { uncovered_paths })
            if uncovered_paths == vec![cedar_rel]
    ));

    let good = make_req(
        &dir.to_string_lossy(),
        DeliveryMode::Verified,
        TaskKind::Bugfix,
        vec![md_rel],
    );
    let report = scheduler.run_backend(&backend, &good, [0u8; 32], [0u8; 32], 1_000)?;
    assert!(report.envelope.is_pass());

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
