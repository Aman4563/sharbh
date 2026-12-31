//! Deterministic counterfactual snapshot diff builder for `RFC-C2` runtime twins.

use crate::VerifyError;
use srx_proto::{EvidenceRef, EvidenceRefKind, EvidenceRefStatus, TwinDiffVerdict};
use std::collections::{BTreeMap, BTreeSet};

/// Summarized outcome of one runtime twin run for a fixed scrubbed `OTLP` skeleton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwinSnapshotSummary {
    pub skeleton_blake3: [u8; 32],
    pub state_digest: [u8; 32],
    pub reproduced_failure: bool,
    pub infra_diverged: bool,
    pub observed_keys: BTreeMap<String, String>,
}

/// Result produced by [`build_twin_snapshot_diff`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwinSnapshotDiffReport {
    pub verdict: TwinDiffVerdict,
    pub counterfactual_diff_digest: [u8; 32],
    pub proof_decayed: bool,
    pub changed_keys: Vec<String>,
    pub evidence_ref: EvidenceRef,
}

/// Compares base and candidate runtime twin snapshots for one scrubbed `OTLP` skeleton.
///
/// Any host, hypervisor, or driver failure (`infra_diverged == true`) classifies strictly as
/// [`TwinDiffVerdict::TwinInfraDiverged`] and [`EvidenceRefStatus::Incomplete`] — never `FixedGreen`.
pub fn build_twin_snapshot_diff(
    base: &TwinSnapshotSummary,
    candidate: &TwinSnapshotSummary,
) -> Result<TwinSnapshotDiffReport, VerifyError> {
    if base.skeleton_blake3 == [0u8; 32] || candidate.skeleton_blake3 == [0u8; 32] {
        return Err(VerifyError::InvalidInput(
            "twin skeleton_blake3 must be non-zero".to_owned(),
        ));
    }
    if base.skeleton_blake3 != candidate.skeleton_blake3 {
        return Err(VerifyError::InvalidInput(
            "base and candidate twin skeleton_blake3 digests must match".to_owned(),
        ));
    }

    let mut all_keys: BTreeSet<&str> = BTreeSet::new();
    for k in base.observed_keys.keys() {
        all_keys.insert(k.as_str());
    }
    for k in candidate.observed_keys.keys() {
        all_keys.insert(k.as_str());
    }
    let mut changed_keys = Vec::new();
    for k in all_keys {
        if base.observed_keys.get(k) != candidate.observed_keys.get(k) {
            changed_keys.push(k.to_owned());
        }
    }

    let mut hasher = blake3::Hasher::new();
    hasher.update(b"srx.twin.diff.v1\0");
    hasher.update(&base.skeleton_blake3);
    hasher.update(&base.state_digest);
    hasher.update(&candidate.state_digest);
    for k in &changed_keys {
        hasher.update(&(k.len() as u32).to_be_bytes());
        hasher.update(k.as_bytes());
    }
    let counterfactual_diff_digest = *hasher.finalize().as_bytes();

    let (verdict, proof_decayed, status) = if base.infra_diverged || candidate.infra_diverged {
        (
            TwinDiffVerdict::TwinInfraDiverged,
            false,
            EvidenceRefStatus::Incomplete,
        )
    } else if base.reproduced_failure && !candidate.reproduced_failure {
        (
            TwinDiffVerdict::FixedGreen,
            false,
            EvidenceRefStatus::Passed,
        )
    } else if candidate.reproduced_failure {
        (
            TwinDiffVerdict::ReproducedRed,
            false,
            EvidenceRefStatus::CounterexampleFound,
        )
    } else if base.state_digest != candidate.state_digest || !changed_keys.is_empty() {
        (
            TwinDiffVerdict::ProofDecayed,
            true,
            EvidenceRefStatus::Incomplete,
        )
    } else {
        (
            TwinDiffVerdict::Identical,
            false,
            EvidenceRefStatus::Passed,
        )
    };

    let evidence_ref = EvidenceRef {
        kind: EvidenceRefKind::DeterministicWitness,
        blake3_digest: counterfactual_diff_digest,
        producer_tier: 1,
        status,
        counterfactual_diff_digest: Some(counterfactual_diff_digest),
    };

    Ok(TwinSnapshotDiffReport {
        verdict,
        counterfactual_diff_digest,
        proof_decayed,
        changed_keys,
        evidence_ref,
    })
}
