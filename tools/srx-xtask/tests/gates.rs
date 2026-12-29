//! Repository invariants for the release workflow and packager binary sets.

use srx_xtask::package::{V01_CLI_BINS, V01_DESKTOP_BINS};
use std::fs;
use std::path::Path;

const STAGES: [&str; 7] = ["0A", "0B", "0C", "0F", "L2", "L3", "L4"];

fn repo_file(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn backticked(cell: &str) -> impl Iterator<Item = &str> {
    cell.split('`').skip(1).step_by(2)
}

/// Stage index of each name in the crate partition table (`design/roadmap.md` Section 3).
fn stage_of(roadmap: &str, name: &str) -> Option<usize> {
    roadmap
        .lines()
        .filter(|line| line.starts_with("| **`v"))
        .find_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let stage = backticked(cells.get(2)?).next()?;
            backticked(cells.get(4)?)
                .any(|n| n == name)
                .then(|| STAGES.iter().position(|s| *s == stage))?
        })
}

fn roadmap_counts(roadmap: &str, set: &str) -> Vec<usize> {
    let prefix = format!("| `{set}` |");
    let row = roadmap
        .lines()
        .find(|line| line.starts_with(&prefix))
        .unwrap_or_else(|| panic!("design/roadmap.md has no binary count row for {set}"));
    row[prefix.len()..]
        .trim_end_matches('|')
        .split('|')
        .map(|c| {
            c.trim()
                .trim_matches('`')
                .parse()
                .unwrap_or_else(|e| panic!("bad count '{c}' for {set}: {e}"))
        })
        .collect()
}

#[test]
fn packager_binary_sets_match_the_roadmap_counts_at_every_checkpoint() {
    let roadmap = repo_file("design/roadmap.md");
    for (set, bins) in [
        ("V01_CLI_BINS", V01_CLI_BINS),
        ("V01_DESKTOP_BINS", V01_DESKTOP_BINS),
    ] {
        let stages: Vec<usize> = bins
            .iter()
            .map(|bin| {
                stage_of(&roadmap, bin)
                    .unwrap_or_else(|| panic!("{bin} is not in the roadmap crate table"))
            })
            .collect();
        let cumulative: Vec<usize> = (0..STAGES.len())
            .map(|i| stages.iter().filter(|s| **s <= i).count())
            .collect();
        assert_eq!(roadmap_counts(&roadmap, set), cumulative, "{set}");
    }
}

#[test]
fn release_workflow_runs_the_full_readiness_gate() {
    let workflow = repo_file(".github/workflows/release.yml");
    assert!(
        workflow.contains("cargo xtask release readiness --version"),
        "release.yml must call the readiness gate"
    );
    assert!(
        !workflow.contains("--skip-tests"),
        "release.yml must not skip the test run"
    );
}
