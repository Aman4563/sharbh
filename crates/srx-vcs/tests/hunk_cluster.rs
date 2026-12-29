#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for deterministic hunk grouping, symbol fingerprints, and Tier 0/2 guards (`ADR-0040`).

use srx_proto::{ConflictSeverity, ConflictTier, GraphCompleteness, IntentSource};
use srx_vcs::{
    ChangedFileHunks, GitVersion, MergeTreeOutcome, Tier0IntentOverlap, compute_symbol_fingerprint,
    evaluate_tier0_conflicts, group_hunks_deterministically, supports_git_merge_tree_write_tree,
    tier2_conflicts_from_merge_outcome,
};

#[test]
fn group_hunks_clusters_source_and_test_files_deterministically()
-> Result<(), Box<dyn std::error::Error>> {
    let inputs = vec![
        ChangedFileHunks {
            rel_path: "crates/srx-vcs/tests/hunk_cluster.rs".to_owned(),
            hunk_ids: vec!["h2".to_owned()],
            symbol_keys: vec!["test_cluster".to_owned()],
        },
        ChangedFileHunks {
            rel_path: "crates/srx-index/src/scip.rs".to_owned(),
            hunk_ids: vec!["h3".to_owned()],
            symbol_keys: vec!["export_signature_hashes".to_owned()],
        },
        ChangedFileHunks {
            rel_path: "crates/srx-vcs/src/hunk.rs".to_owned(),
            hunk_ids: vec!["h1".to_owned()],
            symbol_keys: vec!["group_hunks_deterministically".to_owned()],
        },
    ];

    let groups = group_hunks_deterministically(&inputs)?;
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].module_path, "crates/srx-index");
    assert_eq!(groups[0].source, IntentSource::DeterministicAst);
    assert!(groups[0].test_paths.is_empty());

    assert_eq!(groups[1].module_path, "crates/srx-vcs");
    assert_eq!(groups[1].source, IntentSource::DeterministicAst);
    assert_eq!(
        groups[1].test_paths,
        vec!["crates/srx-vcs/tests/hunk_cluster.rs"]
    );
    assert_eq!(groups[1].hunk_ids, vec!["h1", "h2"]);

    // Order-independent determinism.
    let mut reversed = inputs;
    reversed.reverse();
    assert_eq!(groups, group_hunks_deterministically(&reversed)?);
    Ok(())
}

#[test]
fn symbol_fingerprint_ignores_whitespace_and_tracks_identity()
-> Result<(), Box<dyn std::error::Error>> {
    let fp1 = compute_symbol_fingerprint("fn", "compute_hash", "crates/srx-vcs/src/hunk.rs")?;
    let fp2 = compute_symbol_fingerprint("f n", "compute_ hash", "crates/srx-vcs/src/hunk.rs")?;
    assert_eq!(fp1, fp2);

    let fp_other_name =
        compute_symbol_fingerprint("fn", "compute_digest", "crates/srx-vcs/src/hunk.rs")?;
    let fp_other_path =
        compute_symbol_fingerprint("fn", "compute_hash", "crates/srx-vcs/src/lib.rs")?;
    assert_ne!(fp1, fp_other_name);
    assert_ne!(fp1, fp_other_path);
    Ok(())
}

#[test]
fn tier0_and_tier2_conflict_guards_respect_git_version_and_fallback() {
    assert!(!supports_git_merge_tree_write_tree(GitVersion {
        major: 2,
        minor: 37,
        patch: 9,
    }));
    assert!(supports_git_merge_tree_write_tree(GitVersion {
        major: 2,
        minor: 38,
        patch: 0,
    }));

    let overlap = Tier0IntentOverlap {
        worktree_a: "wt-a".to_owned(),
        worktree_b: "wt-b".to_owned(),
        rel_paths_a: vec!["src/shared.rs".to_owned(), "src/only_a.rs".to_owned()],
        rel_paths_b: vec!["src/shared.rs".to_owned(), "src/only_b.rs".to_owned()],
    };

    // Older git falls back to file_edit_intents with GraphCompleteness::Partial.
    let old_git_conflicts = evaluate_tier0_conflicts(
        &overlap,
        Some(GitVersion {
            major: 2,
            minor: 35,
            patch: 0,
        }),
        None,
    );
    assert_eq!(old_git_conflicts.len(), 1);
    assert_eq!(old_git_conflicts[0].tier, ConflictTier::Tier0Merge);
    assert_eq!(old_git_conflicts[0].severity, ConflictSeverity::Warn);
    assert_eq!(
        old_git_conflicts[0].completeness,
        GraphCompleteness::Partial
    );

    // Modern git with MergeTreeOutcome::Conflict upgrades conflicting path to Block + Exact.
    let outcome = MergeTreeOutcome::Conflict {
        tree_oid: None,
        conflicting_paths: vec!["src/shared.rs".to_owned()],
    };
    let modern_conflicts = evaluate_tier0_conflicts(
        &overlap,
        Some(GitVersion {
            major: 2,
            minor: 43,
            patch: 0,
        }),
        Some(&outcome),
    );
    assert_eq!(modern_conflicts.len(), 1);
    assert_eq!(modern_conflicts[0].severity, ConflictSeverity::Block);
    assert_eq!(modern_conflicts[0].completeness, GraphCompleteness::Exact);

    // Tier 2 helper maps MergeTreeOutcome::Conflict to Tier2Refinery Block records.
    let tier2 = tier2_conflicts_from_merge_outcome("wt-a", "wt-b", &outcome);
    assert_eq!(tier2.len(), 1);
    assert_eq!(tier2[0].tier, ConflictTier::Tier2Refinery);
    assert_eq!(tier2[0].severity, ConflictSeverity::Block);
    assert_eq!(tier2[0].completeness, GraphCompleteness::Exact);
}
