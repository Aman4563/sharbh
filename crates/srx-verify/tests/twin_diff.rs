//! Snapshot diff and `TwinInfraDiverged` tests for `srx_verify::twin` (`RFC-C2`).

use srx_proto::{EvidenceRefStatus, TwinDiffVerdict};
use srx_verify::{TwinSnapshotSummary, build_twin_snapshot_diff};
use std::collections::BTreeMap;

fn snap(
    skeleton: [u8; 32],
    state: [u8; 32],
    reproduced_failure: bool,
    infra_diverged: bool,
    k: (&str, &str),
) -> TwinSnapshotSummary {
    let mut observed_keys = BTreeMap::new();
    observed_keys.insert(k.0.to_owned(), k.1.to_owned());
    TwinSnapshotSummary {
        skeleton_blake3: skeleton,
        state_digest: state,
        reproduced_failure,
        infra_diverged,
        observed_keys,
    }
}

#[test]
fn twin_diff_classifies_fixed_red_decayed_and_infra_diverged() -> Result<(), Box<dyn std::error::Error>> {
    let skel = [1u8; 32];
    let base_fail = snap(skel, [2u8; 32], true, false, ("fs.order", "bad"));
    let cand_fix = snap(skel, [3u8; 32], false, false, ("fs.order", "ok"));
    let r1 = build_twin_snapshot_diff(&base_fail, &cand_fix)?;
    let r2 = build_twin_snapshot_diff(&base_fail, &cand_fix)?;
    assert_eq!(r1.verdict, TwinDiffVerdict::FixedGreen);
    assert_eq!(r1.evidence_ref.status, EvidenceRefStatus::Passed);
    assert_eq!(r1.counterfactual_diff_digest, r2.counterfactual_diff_digest);
    assert_eq!(r1.evidence_ref.counterfactual_diff_digest, Some(r1.counterfactual_diff_digest));
    assert_eq!(r1.changed_keys, vec!["fs.order".to_owned()]);

    // Host/hypervisor fault MUST classify as TwinInfraDiverged, never FixedGreen.
    let cand_infra = snap(skel, [3u8; 32], false, true, ("fs.order", "ok"));
    let ri = build_twin_snapshot_diff(&base_fail, &cand_infra)?;
    assert_eq!(ri.verdict, TwinDiffVerdict::TwinInfraDiverged);
    assert_eq!(ri.evidence_ref.status, EvidenceRefStatus::Incomplete);

    // Still reproducing failure -> ReproducedRed.
    let cand_red = snap(skel, [4u8; 32], true, false, ("fs.order", "bad"));
    let rr = build_twin_snapshot_diff(&base_fail, &cand_red)?;
    assert_eq!(rr.verdict, TwinDiffVerdict::ReproducedRed);
    assert_eq!(rr.evidence_ref.status, EvidenceRefStatus::CounterexampleFound);

    // Non-failing base drifted relative to candidate -> ProofDecayed.
    let base_ok = snap(skel, [5u8; 32], false, false, ("fs.order", "old"));
    let rd = build_twin_snapshot_diff(&base_ok, &cand_fix)?;
    assert_eq!(rd.verdict, TwinDiffVerdict::ProofDecayed);
    assert!(rd.proof_decayed);
    assert_eq!(rd.evidence_ref.status, EvidenceRefStatus::Incomplete);

    // Mismatched skeleton digest fails closed.
    let other_skel = snap([9u8; 32], [3u8; 32], false, false, ("fs.order", "ok"));
    assert!(build_twin_snapshot_diff(&base_fail, &other_skel).is_err());
    Ok(())
}
