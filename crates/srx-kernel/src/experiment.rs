//! Parallel agent experiment planning and deterministic blind-oracle ranking.
//!
//! All specs enforce bounded arm counts, unique worktree slugs, non-overflowing micro-USD
//! budgets, and strict custody invariants before selecting a winning arm.

use crate::{EgressTier, KernelError, MicroUsd, Sha384Digest};
use serde::{Deserialize, Serialize};
use srx_proto::{Bucket, Verdict};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum number of concurrent arms permitted inside one experiment.
pub const MAX_EXPERIMENT_ARMS: usize = 8;
/// Maximum byte length of experiment, suite, arm, agent, or worktree identifiers.
pub const MAX_EXPERIMENT_ID_BYTES: usize = 128;

fn validate_exp_id(label: &str, value: &str) -> Result<(), KernelError> {
    if value.trim().is_empty()
        || value != value.trim()
        || value.len() > MAX_EXPERIMENT_ID_BYTES
        || value
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(KernelError::PlanInvalid(format!(
            "{label} must be 1..={MAX_EXPERIMENT_ID_BYTES} bytes without control or invisible chars"
        )));
    }
    Ok(())
}

/// Configuration for one isolated agent arm inside an [`ExperimentSpec`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentArmSpec {
    pub arm_id: String,
    pub agent_label: String,
    pub worktree_slug: String,
    pub budget_cap: MicroUsd,
    pub max_probes: u32,
}

/// Declarative specification for a parallel blind-oracle agent experiment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentSpec {
    pub experiment_id: String,
    pub suite_id: String,
    pub arms: Vec<ExperimentArmSpec>,
    pub total_budget_cap: MicroUsd,
    pub egress_tier: EgressTier,
    pub require_deterministic_pass: bool,
}

impl ExperimentSpec {
    /// Validates arm bounds, uniqueness, identifiers, probe budgets, and micro-USD sums.
    pub fn validate(&self) -> Result<(), KernelError> {
        validate_exp_id("experiment_id", &self.experiment_id)?;
        validate_exp_id("suite_id", &self.suite_id)?;
        if !(2..=MAX_EXPERIMENT_ARMS).contains(&self.arms.len()) {
            return Err(KernelError::PlanInvalid(format!(
                "arms count must be in 2..={MAX_EXPERIMENT_ARMS}"
            )));
        }

        let mut seen_arms = BTreeSet::new();
        let mut seen_worktrees = BTreeSet::new();
        let mut budget_sum = 0u64;

        for arm in &self.arms {
            validate_exp_id("arm_id", &arm.arm_id)?;
            validate_exp_id("agent_label", &arm.agent_label)?;
            validate_exp_id("worktree_slug", &arm.worktree_slug)?;
            if arm.worktree_slug.contains('/')
                || arm.worktree_slug.contains('\\')
                || arm.worktree_slug.contains("..")
            {
                return Err(KernelError::PlanInvalid(format!(
                    "worktree_slug '{}' must not contain path separators or traversal",
                    arm.worktree_slug
                )));
            }
            if !seen_arms.insert(arm.arm_id.as_str()) {
                return Err(KernelError::PlanInvalid(format!(
                    "duplicate arm_id '{}'",
                    arm.arm_id
                )));
            }
            if !seen_worktrees.insert(arm.worktree_slug.as_str()) {
                return Err(KernelError::PlanInvalid(format!(
                    "duplicate worktree_slug '{}'",
                    arm.worktree_slug
                )));
            }
            if arm.max_probes == 0 {
                return Err(KernelError::PlanInvalid(format!(
                    "arm '{}' must allow at least one oracle probe",
                    arm.arm_id
                )));
            }
            budget_sum = budget_sum.checked_add(arm.budget_cap.0).ok_or_else(|| {
                KernelError::PlanInvalid("arm budget_cap sum overflowed u64".to_owned())
            })?;
        }

        if budget_sum > self.total_budget_cap.0 {
            return Err(KernelError::PlanInvalid(format!(
                "sum of arm budgets ({budget_sum}) exceeds total_budget_cap ({})",
                self.total_budget_cap.0
            )));
        }
        Ok(())
    }
}

/// Blind-oracle and resource outcome recorded for one experiment arm.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentArmOutcome {
    pub arm_id: String,
    pub receipt_id: [u8; 16],
    pub verdict: Verdict,
    pub bucket: Bucket,
    pub read_only_verified: bool,
    pub pre_tree_sha384: Sha384Digest,
    pub post_tree_sha384: Sha384Digest,
    pub cost_spent: MicroUsd,
    pub duration_ms: u64,
}

/// Eligible passing arm ordered inside [`ExperimentDecision::ranked_arms`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankedExperimentArm {
    pub arm_id: String,
    pub receipt_id: [u8; 16],
    pub bucket: Bucket,
    pub cost_spent: MicroUsd,
    pub duration_ms: u64,
}

/// Deterministic ranking output across all evaluated experiment arms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentDecision {
    pub experiment_id: String,
    pub winner_arm_id: Option<String>,
    pub ranked_arms: Vec<RankedExperimentArm>,
    pub disqualified_arms: BTreeMap<String, String>,
}

/// Validates and ranks arm outcomes strictly by blind-oracle pass, custody, cost, and latency.
pub fn rank_experiment_outcomes(
    spec: &ExperimentSpec,
    outcomes: &[ExperimentArmOutcome],
) -> Result<ExperimentDecision, KernelError> {
    spec.validate()?;

    let arm_caps: BTreeMap<&str, MicroUsd> = spec
        .arms
        .iter()
        .map(|a| (a.arm_id.as_str(), a.budget_cap))
        .collect();
    let mut seen_outcomes = BTreeSet::new();
    let mut ranked_arms = Vec::new();
    let mut disqualified_arms = BTreeMap::new();
    let mut eligible_cost_sum = 0u64;

    for outcome in outcomes {
        let Some(&cap) = arm_caps.get(outcome.arm_id.as_str()) else {
            return Err(KernelError::PlanInvalid(format!(
                "unknown outcome arm_id '{}'",
                outcome.arm_id
            )));
        };
        if !seen_outcomes.insert(outcome.arm_id.as_str()) {
            return Err(KernelError::PlanInvalid(format!(
                "duplicate outcome arm_id '{}'",
                outcome.arm_id
            )));
        }

        if !outcome.read_only_verified {
            disqualified_arms.insert(
                outcome.arm_id.clone(),
                "read_only_custody_violated".to_owned(),
            );
            continue;
        }
        if outcome.pre_tree_sha384 != outcome.post_tree_sha384 {
            disqualified_arms.insert(
                outcome.arm_id.clone(),
                "tree_mutated_during_probe".to_owned(),
            );
            continue;
        }
        if outcome.cost_spent.0 > cap.0 {
            disqualified_arms.insert(outcome.arm_id.clone(), "budget_exceeded".to_owned());
            continue;
        }
        if outcome.verdict != Verdict::Pass {
            disqualified_arms.insert(outcome.arm_id.clone(), "verdict_not_passed".to_owned());
            continue;
        }
        if spec.require_deterministic_pass && outcome.bucket != Bucket::Deterministic {
            disqualified_arms.insert(
                outcome.arm_id.clone(),
                "non_deterministic_bucket".to_owned(),
            );
            continue;
        }

        eligible_cost_sum = eligible_cost_sum
            .checked_add(outcome.cost_spent.0)
            .ok_or_else(|| {
                KernelError::PlanInvalid("eligible outcome cost_spent overflowed u64".to_owned())
            })?;
        ranked_arms.push(RankedExperimentArm {
            arm_id: outcome.arm_id.clone(),
            receipt_id: outcome.receipt_id,
            bucket: outcome.bucket,
            cost_spent: outcome.cost_spent,
            duration_ms: outcome.duration_ms,
        });
    }

    if eligible_cost_sum > spec.total_budget_cap.0 {
        return Err(KernelError::PlanInvalid(format!(
            "total eligible cost ({eligible_cost_sum}) exceeds total_budget_cap ({})",
            spec.total_budget_cap.0
        )));
    }

    ranked_arms.sort_by(|a, b| {
        (
            a.bucket != Bucket::Deterministic,
            a.cost_spent.0,
            a.duration_ms,
            a.arm_id.as_str(),
        )
            .cmp(&(
                b.bucket != Bucket::Deterministic,
                b.cost_spent.0,
                b.duration_ms,
                b.arm_id.as_str(),
            ))
    });

    let winner_arm_id = ranked_arms.first().map(|a| a.arm_id.clone());
    Ok(ExperimentDecision {
        experiment_id: spec.experiment_id.clone(),
        winner_arm_id,
        ranked_arms,
        disqualified_arms,
    })
}
