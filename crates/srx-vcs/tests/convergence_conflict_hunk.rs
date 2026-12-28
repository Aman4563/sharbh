#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Tests for deterministic hunk grouping, symbol fingerprints, and Tier 0/2 conflict guard (`ADR-0040`).

use srx_proto::{ConflictSeverity, ConflictTier, GraphCompleteness, IntentSource};
use srx_vcs::{
    ChangedFileHunks, GitVersion, MergeTreeOutcome, Tier0IntentOverlap, compute_symbol_fingerprint,
    evaluate_tier0_conflicts, group_hunks_deterministically, supports_git_merge_tree_write_tree,
    tier2_conflicts_from_merge_outcome,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn symbol_fingerprint_is_whitespace_invariant_and_path_sensitive() -> TestResult {
    let f1 = compute_symbol_fingerprint("fn", "parse_header", "crates/srx-proto/src/codec.rs")?;
    let f2 =
        compute_symbol_fingerprint(" fn ", "parse_header \t", "crates/srx-proto/src/codec.rs")?;
    assert_eq!(f1, f2);

    let other_path = compute_symbol_fingerprint("fn", "parse_header", "crates/srxd/src/lib.rs")?;
    assert_ne!(f1, other_path);
    let other_kind =
        compute_symbol_fingerprint("struct", "parse_header", "crates/srx-proto/src/codec.rs")?;
    assert_ne!(f1, other_kind);
    assert!(compute_symbol_fingerprint("  ", "foo", "src/lib.rs").is_err());
    Ok(())
}

#[test]
fn deterministic_hunk_grouping_uses_zero_llm_tokens_and_rejects_traversal() -> TestResult {
    let groups = group_hunks_deterministically(&[
        ChangedFileHunks {
            rel_path: "crates/srx-vcs/src/hunk.rs".to_owned(),
            hunk_ids: vec!["h2".to_owned(), "h1".to_owned()],
            symbol_keys: vec!["compute_symbol_fingerprint".to_owned()],
        },
        ChangedFileHunks {
            rel_path: "crates/srx-vcs/tests/convergence_conflict_hunk.rs".to_owned(),
            hunk_ids: vec!["h3".to_owned()],
            symbol_keys: Vec::new(),
        },
    ])?;
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].module_path, "crates/srx-vcs");
    assert_eq!(groups[0].source, IntentSource::DeterministicAst);
    assert_eq!(groups[0].hunk_ids, vec!["h1", "h2", "h3"]);
    assert_eq!(
        groups[0].test_paths,
        vec!["crates/srx-vcs/tests/convergence_conflict_hunk.rs"]
    );

    assert!(
        group_hunks_deterministically(&[ChangedFileHunks {
            rel_path: "../escape.rs".to_owned(),
            hunk_ids: vec!["h1".to_owned()],
            symbol_keys: Vec::new(),
        }])
        .is_err()
    );
    Ok(())
}

#[test]
fn tier0_and_tier2_conflict_evaluation_respects_git_version() {
    let v_old = GitVersion {
        major: 2,
        minor: 37,
        patch: 0,
    };
    let v_new = GitVersion {
        major: 2,
        minor: 38,
        patch: 0,
    };
    assert!(!supports_git_merge_tree_write_tree(v_old));
    assert!(supports_git_merge_tree_write_tree(v_new));

    let overlap = Tier0IntentOverlap {
        worktree_a: "wt-a".to_owned(),
        worktree_b: "wt-b".to_owned(),
        rel_paths_a: vec!["src/lib.rs".to_owned(), "src/a.rs".to_owned()],
        rel_paths_b: vec!["src/lib.rs".to_owned(), "src/b.rs".to_owned()],
    };
    let outcome = MergeTreeOutcome::Conflict {
        tree_oid: None,
        conflicting_paths: vec!["src/conflict.rs".to_owned()],
    };

    // Older git falls back to intent overlap only and marks Partial.
    let partial = evaluate_tier0_conflicts(&overlap, Some(v_old), Some(&outcome));
    assert_eq!(partial.len(), 1);
    assert_eq!(partial[0].tier, ConflictTier::Tier0Merge);
    assert_eq!(partial[0].severity, ConflictSeverity::Warn);
    assert_eq!(partial[0].completeness, GraphCompleteness::Partial);

    // Missing git also falls back to Partial.
    let missing = evaluate_tier0_conflicts(&overlap, None, None);
    assert_eq!(missing[0].completeness, GraphCompleteness::Partial);

    // git >= 2.38 + MergeTreeOutcome reports Exact and Block on merge conflicts.
    let exact = evaluate_tier0_conflicts(&overlap, Some(v_new), Some(&outcome));
    assert_eq!(exact.len(), 2);
    assert!(
        exact
            .iter()
            .all(|c| c.completeness == GraphCompleteness::Exact)
    );
    assert!(
        exact
            .iter()
            .any(|c| c.symbol_key == "src/conflict.rs" && c.severity == ConflictSeverity::Block)
    );

    // Tier 2 maps MergeTreeOutcome::Conflict directly to Tier2Refinery/Block.
    let t2 = tier2_conflicts_from_merge_outcome("wt-a", "wt-b", &outcome);
    assert_eq!(t2.len(), 1);
    assert_eq!(t2[0].tier, ConflictTier::Tier2Refinery);
    assert_eq!(t2[0].severity, ConflictSeverity::Block);
    assert_eq!(t2[0].completeness, GraphCompleteness::Exact);
}
