//! Fixtures shared by the usable-ADE gate tests.
#![allow(dead_code)]

use srx_xtask::evidence::{self, EvidenceSource};
use srx_xtask::release::{USABLE_ADE_CORE_CRATES, USABLE_ADE_GA_EXTRA_CRATES};
use std::fs;
use std::path::Path;
use std::process::Command;

/// Payload that a passing run of `source` prints.
pub fn passing_payload(source: &EvidenceSource) -> String {
    match source {
        EvidenceSource::Test { name, .. } => format!("running 1 test\ntest {name} ... ok\n"),
        EvidenceSource::Drive("def005") => r#"{"all_passed":true}"#.to_owned(),
        EvidenceSource::Drive(_) => r#"{"passed":true}"#.to_owned(),
        EvidenceSource::BenchProof => {
            r#"{"schema":"sharbh.attack-proof/v1","passed":true,"entries":[{"canary_leaked_bytes":0,"passed":true}]}"#
                .to_owned()
        }
        EvidenceSource::BenchCuj1 => {
            r#"{"schema":"sharbh.cuj1-ademark/v1","passed":true}"#.to_owned()
        }
    }
}

/// Writes a workspace that holds every usable-ADE crate.
pub fn seed_usable_ade_crates(dir: &Path) {
    let crates = || {
        USABLE_ADE_CORE_CRATES
            .iter()
            .chain(USABLE_ADE_GA_EXTRA_CRATES.iter())
    };
    let members: Vec<String> = crates().map(|c| format!("    \"{c}\",")).collect();
    let root = format!(
        "[workspace]\nmembers = [\n{}\n]\n\n[workspace.package]\nversion = \"0.0.1\"\n",
        members.join("\n")
    );
    fs::write(dir.join("Cargo.toml"), root).unwrap_or_else(|e| panic!("{e}"));
    for c in crates() {
        let name = c.trim_start_matches("crates/");
        fs::create_dir_all(dir.join(c)).unwrap_or_else(|e| panic!("{e}"));
        fs::write(
            dir.join(c).join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion.workspace = true\n"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    }
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .status()
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    assert!(status.success(), "git {args:?} failed");
}

/// Commits the fixture repository and records passing receipts at its `HEAD`.
pub fn commit_and_collect(dir: &Path, ga: bool) {
    fs::write(dir.join(".gitignore"), "target/\n").unwrap_or_else(|e| panic!("{e}"));
    git(dir, &["init", "--quiet"]);
    git(dir, &["add", "."]);
    git(dir, &["commit", "--quiet", "--allow-empty", "-m", "seed"]);
    let commit = evidence::head_commit(dir).unwrap_or_else(|e| panic!("{e}"));
    evidence::collect(
        &evidence::evidence_dir(dir),
        &commit,
        &evidence::required(ga),
        &mut |source| Ok(passing_payload(source)),
    )
    .unwrap_or_else(|e| panic!("{e}"));
}
