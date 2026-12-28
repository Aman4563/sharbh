//! Concurrent blind-oracle evaluation for isolated parallel agent experiment arms.

use crate::types::is_valid_identifier;
use crate::{
    AuditorView, AuthorView, HoldoutProbe, LocalOracleBarrier, OracleBarrier, OracleError,
    OracleStore,
};
use srx_proto::{Bucket, Verdict};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

/// Maximum number of candidate arms evaluated concurrently inside one batch.
pub const MAX_PARALLEL_ORACLE_ARMS: usize = 8;

/// One isolated candidate arm submitted for blind-oracle evaluation.
#[derive(Clone, Debug)]
pub struct ExperimentCandidate {
    pub arm_id: String,
    pub target_root: PathBuf,
    pub view: AuthorView,
}

/// Evaluation outcome recorded for one candidate arm.
#[derive(Clone, Debug)]
pub struct ArmEvaluation {
    pub arm_id: String,
    pub result: Result<AuditorView, OracleError>,
}

/// Aggregated deterministic report returned after all experiment arms finish.
#[derive(Clone, Debug)]
pub struct ParallelExperimentReport {
    pub evaluations: Vec<ArmEvaluation>,
    pub winner_arm_id: Option<String>,
}

/// Evaluates `1..=MAX_PARALLEL_ORACLE_ARMS` isolated candidate trees concurrently via
/// [`LocalOracleBarrier`] against one shared [`OracleStore`].
pub fn evaluate_experiment_arms<P, F>(
    candidates: Vec<ExperimentCandidate>,
    store: Arc<OracleStore>,
    make_probe: F,
) -> Result<ParallelExperimentReport, OracleError>
where
    P: HoldoutProbe,
    F: Fn(&str) -> P + Send + Sync,
{
    if candidates.is_empty() || candidates.len() > MAX_PARALLEL_ORACLE_ARMS {
        return Err(OracleError::IsolationCheckFailed {
            reason: format!(
                "parallel experiment arm count must be in 1..={MAX_PARALLEL_ORACLE_ARMS}"
            ),
        });
    }

    let mut seen_arms = BTreeSet::new();
    let mut seen_runs = BTreeSet::new();
    let mut seen_roots = BTreeSet::new();

    for cand in &candidates {
        if !is_valid_identifier(&cand.arm_id) {
            return Err(OracleError::BarrierSchemaViolation);
        }
        if !seen_arms.insert(cand.arm_id.as_str()) {
            return Err(OracleError::IsolationCheckFailed {
                reason: format!("duplicate arm_id '{}' in experiment batch", cand.arm_id),
            });
        }
        if cand.view.run_id == [0u8; 16] || !seen_runs.insert(cand.view.run_id) {
            return Err(OracleError::IsolationCheckFailed {
                reason: format!("duplicate or zero run_id for arm '{}'", cand.arm_id),
            });
        }
        let canon = std::fs::canonicalize(&cand.target_root).map_err(|e| {
            OracleError::IsolationCheckFailed {
                reason: format!("canonicalize target_root for '{}': {e}", cand.arm_id),
            }
        })?;
        if !seen_roots.insert(canon) {
            return Err(OracleError::IsolationCheckFailed {
                reason: format!(
                    "duplicate target_root detected for arm '{}' (arms must stay isolated)",
                    cand.arm_id
                ),
            });
        }
    }

    let mut evaluations: Vec<ArmEvaluation> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(candidates.len());
        for cand in candidates {
            let store_ref = Arc::clone(&store);
            let probe_factory = &make_probe;
            handles.push(scope.spawn(move || {
                let probe = probe_factory(&cand.arm_id);
                let barrier = LocalOracleBarrier::new(cand.target_root, store_ref, probe);
                let result = barrier.evaluate(cand.view);
                ArmEvaluation {
                    arm_id: cand.arm_id,
                    result,
                }
            }));
        }
        handles
            .into_iter()
            .map(|h| {
                h.join().unwrap_or_else(|_| ArmEvaluation {
                    arm_id: String::new(),
                    result: Err(OracleError::IsolationCheckFailed {
                        reason: "oracle arm worker thread panicked".to_owned(),
                    }),
                })
            })
            .collect()
    });

    evaluations.sort_by(|a, b| a.arm_id.cmp(&b.arm_id));

    let winner_arm_id = evaluations
        .iter()
        .filter_map(|ev| match &ev.result {
            Ok(av)
                if av.envelope.verdict == Verdict::Pass
                    && av.read_only_verified
                    && av.pre_tree_sha384 == av.post_tree_sha384 =>
            {
                Some((av.bucket != Bucket::Deterministic, ev.arm_id.as_str()))
            }
            _ => None,
        })
        .min()
        .map(|(_, arm_id)| arm_id.to_owned());

    Ok(ParallelExperimentReport {
        evaluations,
        winner_arm_id,
    })
}
