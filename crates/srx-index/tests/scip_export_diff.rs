#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for non-truncated `SCIP` export hashing and Tier 1 conflict diffs (`ADR-0040`).

use srx_index::{
    OfflineEmbedder, SqliteSearchIndex, diff_peer_worktree_exports, export_signature_hashes,
    extract_scip_document,
};
use srx_proto::{ConflictSeverity, ConflictTier, GraphCompleteness, Oid, RepoHashAlgo};
use std::fs;
use std::sync::Arc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn signatures_over_160_bytes_are_not_truncated_and_detect_tier1_break() {
    let pad = "param_alpha: u64, param_beta: u64, param_gamma: u64, param_delta: u64, param_epsilon: u64, param_zeta: u64, param_eta: u64, param_theta: u64, param_iota: u64";
    let src_a = format!("pub fn long_api({pad}, tail: u32) -> Result<(), String> {{}}\n");
    let src_b = format!("pub fn long_api({pad}, tail: i64) -> Result<(), String> {{}}\n");
    assert!(src_a.len() > 200);

    let snap_a = export_signature_hashes("src/api.rs", &src_a);
    let snap_b = export_signature_hashes("src/api.rs", &src_b);
    assert_eq!(snap_a.completeness, GraphCompleteness::Exact);
    assert_eq!(snap_b.completeness, GraphCompleteness::Exact);
    assert_ne!(snap_a.hashes, snap_b.hashes);

    let conflicts = diff_peer_worktree_exports("wt-a", &[snap_a], "wt-b", &[snap_b]);
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].tier, ConflictTier::Tier1Scip);
    assert_eq!(conflicts[0].severity, ConflictSeverity::Warn);
    assert_eq!(conflicts[0].completeness, GraphCompleteness::Exact);
}

#[test]
fn unsupported_language_marks_unsupported_lang() {
    let snap = export_signature_hashes("src/main.zig", "pub fn main() void {}\n");
    assert!(snap.hashes.is_empty());
    assert_eq!(snap.completeness, GraphCompleteness::UnsupportedLang);
}

#[test]
fn store_load_scip_export_hashes_round_trips_persisted_symbols() -> TestResult {
    let dir = std::env::temp_dir().join(format!("srx-idx-scip-diff-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    let db_path = dir.join("srx-index.db");
    let embedder = Arc::new(OfflineEmbedder::unavailable());
    let idx = SqliteSearchIndex::open(&db_path, embedder)?;

    let src = "pub fn stable_api(a: usize, b: usize) -> usize { a + b }\n";
    let doc = extract_scip_document("src/math.rs", src);
    let expected = export_signature_hashes("src/math.rs", src);
    let oid = Oid {
        algo: RepoHashAlgo::Sha1,
        bytes: [0x11; 32],
    };
    idx.ingest_scip_documents(oid, &[doc], false)?;
    let loaded = idx.load_scip_export_hashes("src/math.rs")?;
    assert_eq!(loaded, expected);

    drop(idx);
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
