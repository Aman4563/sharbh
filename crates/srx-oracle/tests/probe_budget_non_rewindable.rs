//! `Tier 1` tests for monotonic non-rewindable `srx-oracle` probe budgets (`ADR-0038` §3).

use srx_oracle::probe_budget::{
    MAX_ORACLE_PROBES_PER_TASK_SUITE, MonotonicProbeBudget, OracleProbeExtJcs, OracleProbeKey,
};
use srx_oracle::{
    AuthorView, EvalUtc, HoldoutProbe, LocalOracleBarrier, OracleError, OracleStore, ProbeLiveness,
    ProbeRunOutcome, walk_tree_custody,
};
use srx_proto::{
    Bucket, ChangeId, ContentDigest, EvidenceTier, Oid, ProtoVersion, RepoHashAlgo, Sha256Digest,
    Verdict, VerificationEnvelope, VerificationStatus,
};
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

fn sample_key(suite_id: &str) -> OracleProbeKey {
    OracleProbeKey {
        campaign_id: [0x11; 16],
        task_id: String::from("task-alpha"),
        suite_id: String::from(suite_id),
    }
}

#[test]
fn enforces_monotonic_cap_of_three_and_emits_non_rewindable_ext_jcs() {
    assert_eq!(MAX_ORACLE_PROBES_PER_TASK_SUITE, 3);
    let mut budget = MonotonicProbeBudget::new();
    let key = sample_key("holdout-v1");

    for expected_seq in 1..=3 {
        let (seq, ext) = budget
            .reserve_next(key.clone())
            .unwrap_or_else(|e| panic!("expected probe {expected_seq}: {e}"));
        assert_eq!(seq, expected_seq);
        assert!(ext.non_rewindable);
        assert_eq!(ext.task_id, "task-alpha");
        let raw = ext
            .to_ext_jcs_json()
            .unwrap_or_else(|e| panic!("serialize ext_jcs: {e}"));
        let decoded: OracleProbeExtJcs =
            serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse ext_jcs: {e}"));
        assert_eq!(decoded, ext);
    }

    assert!(matches!(
        budget.reserve_next(key.clone()),
        Err(OracleError::ProbeBudgetExhausted { .. })
    ));
    assert!(budget.refund_probe(&key).is_err());
    assert_eq!(budget.consumed(&key), 3);
}

#[test]
fn rehydrate_max_blocks_branch_fork_and_crash_resets() {
    let mut budget = MonotonicProbeBudget::new();
    let key = sample_key("holdout-v2");
    budget.rehydrate_max(key.clone(), 2);
    // Attempting to rehydrate a lower stale snapshot from a forked branch cannot lower the count.
    budget.rehydrate_max(key.clone(), 0);
    budget.rehydrate_max(key.clone(), 1);
    assert_eq!(budget.consumed(&key), 2);

    let (seq, _) = budget
        .reserve_next(key.clone())
        .unwrap_or_else(|e| panic!("expected final probe 3: {e}"));
    assert_eq!(seq, 3);
    assert!(matches!(
        budget.reserve_next(key),
        Err(OracleError::ProbeBudgetExhausted { .. })
    ));
}

#[test]
fn rejects_empty_identifiers_or_nil_campaign() {
    let mut budget = MonotonicProbeBudget::new();
    let bad = OracleProbeKey {
        campaign_id: [0u8; 16],
        task_id: String::from("task-alpha"),
        suite_id: String::from("holdout-v1"),
    };
    assert!(matches!(
        budget.reserve_next(bad),
        Err(OracleError::BarrierSchemaViolation)
    ));
}

struct OkProbe;

impl HoldoutProbe for OkProbe {
    fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
        Ok(ProbeLiveness {
            detector_id: "nr-probe".to_owned(),
            detector_version: "1.0.0".to_owned(),
            clean_control_ok: true,
            planted_positive_ok: true,
        })
    }

    fn run_probe(
        &self,
        _target_root: &Path,
        view: &AuthorView,
    ) -> Result<ProbeRunOutcome, OracleError> {
        Ok(ProbeRunOutcome {
            bucket: Bucket::Deterministic,
            envelope: VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: *Uuid::now_v7().as_bytes(),
                change_id: ChangeId([0u8; 16]),
                tree_oid: Oid {
                    algo: RepoHashAlgo::Sha256,
                    bytes: [0u8; 32],
                },
                pre_tree_sha384: view.candidate_tree_sha384,
                post_tree_sha384: view.candidate_tree_sha384,
                bucket: Bucket::Deterministic,
                tier: EvidenceTier::DynamicTest,
                status: VerificationStatus::Verified,
                verdict: Verdict::Pass,
                verifier_id: "srx-oracle".to_owned(),
                tool_version: "0.0.1".to_owned(),
                eval_utc: view.eval_utc.0.clone(),
                duration_ms: 1,
                evidence_digest: ContentDigest([0u8; 32]),
                read_only_verified: true,
                summary: "ok".to_owned(),
            },
        })
    }
}

#[test]
fn local_oracle_barrier_enforces_non_rewindable_cap_across_restarts_and_emits_ext_jcs() {
    let dir = std::env::temp_dir().join(format!("srx-oracle-wave2b-{}", Uuid::now_v7()));
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    std::fs::write(ws.join("lib.rs"), b"pub fn ok() {}\n")
        .unwrap_or_else(|e| panic!("write lib.rs: {e}"));
    let (tree_sha, _) = walk_tree_custody(&ws).unwrap_or_else(|e| panic!("custody: {e}"));
    let db_path = dir.join("srx-oracle.db");
    let campaign_id = [0x11; 16];

    let mk_view = |task: &str| AuthorView {
        run_id: *Uuid::now_v7().as_bytes(),
        task_id: task.to_owned(),
        candidate_bundle_sha256: Sha256Digest([0x22; 32]),
        candidate_tree_sha384: tree_sha,
        eval_utc: EvalUtc("2026-12-28T00:00:00Z".to_owned()),
        requested_suite_id: "suite-nr".to_owned(),
    };

    // max_probes = 10 proves MonotonicProbeBudget enforces <= 3 independently of max_probes.
    let store = Arc::new(OracleStore::open(&db_path, 100).unwrap_or_else(|e| panic!("open1: {e}")));
    store
        .register_budget("suite-nr", campaign_id, [0x33; 32], 10, 100)
        .unwrap_or_else(|e| panic!("register: {e}"));
    let barrier = LocalOracleBarrier::new(ws.clone(), Arc::clone(&store), OkProbe);

    for expected_seq in 1..=3 {
        let (_view, ext_json) = barrier
            .evaluate_with_ext_jcs(mk_view("task-alpha"))
            .unwrap_or_else(|e| panic!("eval {expected_seq}: {e}"));
        let ext: OracleProbeExtJcs =
            serde_json::from_str(&ext_json).unwrap_or_else(|e| panic!("parse ext_jcs: {e}"));
        assert_eq!(ext.task_id, "task-alpha");
        assert_eq!(ext.probe_seq, expected_seq);
        assert!(ext.non_rewindable);
    }

    let key = OracleProbeKey {
        campaign_id,
        task_id: "task-alpha".to_owned(),
        suite_id: "suite-nr".to_owned(),
    };
    assert_eq!(
        barrier.last_probe_ext_jcs(&key).map(|e| e.probe_seq),
        Some(3)
    );
    drop(barrier);
    drop(store);

    // Reopen on-disk store in a fresh barrier (simulating restart or branch fork).
    let reopened =
        Arc::new(OracleStore::open(&db_path, 200).unwrap_or_else(|e| panic!("open2: {e}")));
    let restarted_barrier = LocalOracleBarrier::new(ws, reopened, OkProbe);
    assert!(matches!(
        restarted_barrier.evaluate_with_ext_jcs(mk_view("task-alpha")),
        Err(OracleError::ProbeBudgetExhausted { suite_id }) if suite_id == "suite-nr"
    ));
    // Renaming task_id cannot rewind or bypass persisted suite consumption.
    assert!(matches!(
        restarted_barrier.evaluate_with_ext_jcs(mk_view("task-beta")),
        Err(OracleError::ProbeBudgetExhausted { suite_id }) if suite_id == "suite-nr"
    ));

    let _ = std::fs::remove_dir_all(&dir);
}
