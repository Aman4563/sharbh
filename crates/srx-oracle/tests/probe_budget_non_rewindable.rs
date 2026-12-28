//! `Tier 1` tests for monotonic non-rewindable `srx-oracle` probe budgets (`ADR-0038` §3).

use srx_oracle::OracleError;
use srx_oracle::probe_budget::{
    MAX_ORACLE_PROBES_PER_TASK_SUITE, MonotonicProbeBudget, OracleProbeExtJcs, OracleProbeKey,
};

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
