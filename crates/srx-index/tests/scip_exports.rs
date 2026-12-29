#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for non-truncated `SCIP` export hashing and Tier 1 conflict checks (`ADR-0040`).

use srx_index::{
    MAX_SCIP_SIGNATURE_BYTES, diff_peer_worktree_exports, export_signature_hashes,
    normalize_signature_span,
};
use srx_proto::{ConflictTier, GraphCompleteness};

#[test]
fn normalize_signature_span_preserves_long_spans_without_160b_truncation() {
    let long_sig = format!("pub fn f({}) -> usize", "a: usize, ".repeat(50));
    assert!(long_sig.len() > 400);
    let (norm, truncated) = normalize_signature_span(&long_sig);
    assert!(!truncated);
    assert!(norm.len() > 400);

    let oversize = "x".repeat(MAX_SCIP_SIGNATURE_BYTES + 128);
    let (capped, is_trunc) = normalize_signature_span(&oversize);
    assert!(is_trunc);
    assert_eq!(capped.len(), MAX_SCIP_SIGNATURE_BYTES);
}

#[test]
fn diff_peer_worktree_exports_detects_signature_drift_and_propagates_completeness() {
    let base_src = "pub fn compute(x: u32) -> u32 { x + 1 }\n";
    let reformatted_src = "pub fn   compute(x: u32)   ->   u32 {   x + 1   }\n";
    let changed_src = "pub fn compute(x: u64) -> u64 { x + 1 }\n";

    let snap_base = export_signature_hashes("src/lib.rs", base_src);
    let snap_refmt = export_signature_hashes("src/lib.rs", reformatted_src);
    let snap_changed = export_signature_hashes("src/lib.rs", changed_src);
    assert_eq!(snap_base.completeness, GraphCompleteness::Exact);
    assert_eq!(snap_changed.completeness, GraphCompleteness::Exact);

    // Formatting-only edit emits zero Tier 1 conflicts.
    assert!(
        diff_peer_worktree_exports(
            "wt-a",
            std::slice::from_ref(&snap_base),
            "wt-b",
            &[snap_refmt]
        )
        .is_empty()
    );

    // Public signature change emits a Tier1Scip conflict with Exact completeness.
    let conflicts = diff_peer_worktree_exports("wt-a", &[snap_base], "wt-b", &[snap_changed]);
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].tier, ConflictTier::Tier1Scip);
    assert_eq!(conflicts[0].completeness, GraphCompleteness::Exact);

    // Unsupported language extension reports UnsupportedLang.
    let snap_zig = export_signature_hashes("src/main.zig", "pub fn main() void {}\n");
    assert_eq!(snap_zig.completeness, GraphCompleteness::UnsupportedLang);
    assert!(snap_zig.hashes.is_empty());
}
