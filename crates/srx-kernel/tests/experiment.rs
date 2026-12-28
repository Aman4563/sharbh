use srx_kernel::{
    ExperimentArmOutcome, ExperimentArmSpec, ExperimentSpec, MicroUsd, rank_experiment_outcomes,
};
use srx_proto::{Bucket, EgressTier, Sha384Digest, Verdict};

fn valid_spec(require_deterministic_pass: bool) -> ExperimentSpec {
    ExperimentSpec {
        experiment_id: "exp-1".to_owned(),
        suite_id: "suite-holdout".to_owned(),
        arms: vec![
            ExperimentArmSpec {
                arm_id: "arm-a".to_owned(),
                agent_label: "agent-a".to_owned(),
                worktree_slug: "wt-a".to_owned(),
                budget_cap: MicroUsd(500),
                max_probes: 2,
            },
            ExperimentArmSpec {
                arm_id: "arm-b".to_owned(),
                agent_label: "agent-b".to_owned(),
                worktree_slug: "wt-b".to_owned(),
                budget_cap: MicroUsd(500),
                max_probes: 2,
            },
            ExperimentArmSpec {
                arm_id: "arm-c".to_owned(),
                agent_label: "agent-c".to_owned(),
                worktree_slug: "wt-c".to_owned(),
                budget_cap: MicroUsd(500),
                max_probes: 2,
            },
            ExperimentArmSpec {
                arm_id: "arm-d".to_owned(),
                agent_label: "agent-d".to_owned(),
                worktree_slug: "wt-d".to_owned(),
                budget_cap: MicroUsd(500),
                max_probes: 2,
            },
        ],
        total_budget_cap: MicroUsd(2_000),
        egress_tier: EgressTier::AirgapLocal,
        require_deterministic_pass,
    }
}

#[test]
fn experiment_spec_validates_bounds_duplicates_budgets_and_bidi() {
    let mut too_few = valid_spec(true);
    too_few.arms.truncate(1);
    assert!(too_few.validate().is_err());

    let mut dup_wt = valid_spec(true);
    dup_wt.arms[1].worktree_slug = dup_wt.arms[0].worktree_slug.clone();
    assert!(dup_wt.validate().is_err());

    let mut dup_arm = valid_spec(true);
    dup_arm.arms[1].arm_id = dup_arm.arms[0].arm_id.clone();
    assert!(dup_arm.validate().is_err());

    let mut over_budget = valid_spec(true);
    over_budget.total_budget_cap = MicroUsd(1_999);
    assert!(over_budget.validate().is_err());

    let mut overflow = valid_spec(true);
    overflow.arms[0].budget_cap = MicroUsd(u64::MAX);
    assert!(overflow.validate().is_err());

    let mut bidi = valid_spec(true);
    bidi.experiment_id = "exp\u{202E}1".to_owned();
    assert!(bidi.validate().is_err());
}

#[test]
fn rank_experiment_outcomes_prefers_deterministic_cheaper_faster_clean_arm() {
    let sha = Sha384Digest([0x11u8; 48]);
    let other_sha = Sha384Digest([0x22u8; 48]);
    let spec = valid_spec(false);
    let outcomes = vec![
        ExperimentArmOutcome {
            arm_id: "arm-a".to_owned(),
            receipt_id: [1u8; 16],
            verdict: Verdict::Pass,
            bucket: Bucket::NonDeterministic,
            read_only_verified: true,
            pre_tree_sha384: sha,
            post_tree_sha384: sha,
            cost_spent: MicroUsd(10),
            duration_ms: 10,
        },
        ExperimentArmOutcome {
            arm_id: "arm-b".to_owned(),
            receipt_id: [2u8; 16],
            verdict: Verdict::Pass,
            bucket: Bucket::Deterministic,
            read_only_verified: true,
            pre_tree_sha384: sha,
            post_tree_sha384: sha,
            cost_spent: MicroUsd(300),
            duration_ms: 50,
        },
        ExperimentArmOutcome {
            arm_id: "arm-c".to_owned(),
            receipt_id: [3u8; 16],
            verdict: Verdict::Pass,
            bucket: Bucket::Deterministic,
            read_only_verified: true,
            pre_tree_sha384: sha,
            post_tree_sha384: sha,
            cost_spent: MicroUsd(200),
            duration_ms: 90,
        },
        ExperimentArmOutcome {
            arm_id: "arm-d".to_owned(),
            receipt_id: [4u8; 16],
            verdict: Verdict::Pass,
            bucket: Bucket::Deterministic,
            read_only_verified: true,
            pre_tree_sha384: sha,
            post_tree_sha384: other_sha,
            cost_spent: MicroUsd(1),
            duration_ms: 1,
        },
    ];

    let decision =
        rank_experiment_outcomes(&spec, &outcomes).unwrap_or_else(|e| panic!("rank: {e}"));
    assert_eq!(decision.winner_arm_id.as_deref(), Some("arm-c"));
    assert_eq!(
        decision
            .ranked_arms
            .iter()
            .map(|r| r.arm_id.as_str())
            .collect::<Vec<_>>(),
        vec!["arm-c", "arm-b", "arm-a"]
    );
    assert_eq!(
        decision.disqualified_arms.get("arm-d").map(String::as_str),
        Some("tree_mutated_during_probe")
    );

    // Zero passing arms yield winner_arm_id = None.
    let failing = vec![
        ExperimentArmOutcome {
            arm_id: "arm-a".to_owned(),
            receipt_id: [5u8; 16],
            verdict: Verdict::Fail,
            bucket: Bucket::Deterministic,
            read_only_verified: true,
            pre_tree_sha384: sha,
            post_tree_sha384: sha,
            cost_spent: MicroUsd(10),
            duration_ms: 10,
        },
        ExperimentArmOutcome {
            arm_id: "arm-b".to_owned(),
            receipt_id: [6u8; 16],
            verdict: Verdict::Pass,
            bucket: Bucket::Deterministic,
            read_only_verified: true,
            pre_tree_sha384: sha,
            post_tree_sha384: sha,
            cost_spent: MicroUsd(600),
            duration_ms: 10,
        },
    ];
    let strict_spec = valid_spec(true);
    let none_dec =
        rank_experiment_outcomes(&strict_spec, &failing).unwrap_or_else(|e| panic!("rank: {e}"));
    assert_eq!(none_dec.winner_arm_id, None);
    assert_eq!(
        none_dec.disqualified_arms.get("arm-a").map(String::as_str),
        Some("verdict_not_passed")
    );
    assert_eq!(
        none_dec.disqualified_arms.get("arm-b").map(String::as_str),
        Some("budget_exceeded")
    );
}
