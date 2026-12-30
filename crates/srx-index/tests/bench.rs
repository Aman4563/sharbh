//! Scoring rules of the retrieval benchmark runner (#1525).
//!
//! The 55-task corpus is not here: ADR-0023 keeps benchmark corpora in the neutral repository.

use srx_index::bench::{BenchCorpus, BenchError, BenchReport, run_bench};
use std::path::PathBuf;

const HEADER: &str = "schema = \"sharbh.adebench/v1\"\nlimit = 5\n";
const HISTORY: &str = r#"history = [
  { key = "a", at = "2026-01-01", text = "The gateway port is 80." },
  { key = "a", at = "2026-02-01", text = "The gateway port is 443." },
]
"#;

fn text(tasks: &str) -> String {
    format!("{HEADER}{HISTORY}tasks = [{tasks}]\n")
}

fn run(tasks: &str) -> BenchReport {
    let corpus = BenchCorpus::parse(&text(tasks)).unwrap_or_else(|e| panic!("corpus: {e}"));
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("runtime: {e}"))
        .block_on(run_bench(&corpus))
        .unwrap_or_else(|e| panic!("bench: {e}"))
}

fn temp_file(tag: &str, content: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("srx-bench-{tag}-{}.toml", std::process::id()));
    std::fs::write(&path, content).unwrap_or_else(|e| panic!("write: {e}"));
    path
}

#[test]
fn scoring_matches_whole_tokens_and_rejects_retired_values() {
    let report = run(
        r#"{ id = "1", category = "updates", query = "gateway port", expect = ["443"], absent = ["80"] },
           { id = "2", category = "door", query = "gateway port", expect = ["44"] },
           { id = "3", category = "time", query = "gateway port", expect = ["Port is 443"] },
           { id = "4", category = "abstention", query = "gateway" },
           { id = "5", category = "abstention", query = "Quillfeather" }"#,
    );
    let passed: Vec<bool> = report.tasks.iter().map(|t| t.passed).collect();
    assert_eq!(passed, [true, false, true, false, true]);
    assert_eq!((report.total, report.max), (3, 5));
    assert_eq!(
        (
            report.door_pts,
            report.updates_pts,
            report.time_pts,
            report.abstention_pts
        ),
        (0, 1, 1, 1)
    );
    assert!(!report.used_llm_judge);
    assert_eq!(
        report.summary(),
        "adebench rubric: 3/5 (door 0/1, updates 1/1, time 1/1, abstention 1/2)\nfailed: 2 4"
    );
}

#[test]
fn corpus_rejects_malformed_input() {
    let task = r#"{ id = "1", category = "door", query = "x", expect = ["x"] }"#;
    let bad = [
        text("").replace("sharbh.adebench/v1", "other/v1"),
        text("").replace("limit = 5", "limit = 0"),
        text("").replace("2026-01-01", "yesterday"),
        text(r#"{ id = "1", category = "door", query = "x" }"#),
        text(r#"{ id = "1", category = "door", query = "x", expect = ["--"] }"#),
        text(r#"{ id = "1", category = "abstention", query = "x", expect = ["x"] }"#),
        text(r#"{ id = "1", category = "time", query = "x", expect = ["x"], since = "May" }"#),
        text(&format!("{task}, {task}")),
    ];
    for input in bad {
        assert!(BenchCorpus::parse(&input).is_err(), "accepted: {input}");
    }
}

#[test]
fn load_rejects_a_corpus_over_one_mebibyte() {
    let path = temp_file("big", &format!("{}#{}\n", text(""), "x".repeat(1 << 20)));
    let loaded = BenchCorpus::load(&path);
    let _ = std::fs::remove_file(&path);
    assert!(matches!(loaded, Err(BenchError::Corpus(_))), "{loaded:?}");
}

#[test]
fn cli_scores_an_external_corpus() {
    let path = temp_file(
        "cli",
        &text(r#"{ id = "1", category = "door", query = "gateway port", expect = ["443"] }"#),
    );
    let bench = |json: bool| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_srx-index"));
        command.args(["bench", "--tasks"]).arg(&path);
        if json {
            command.arg("--json");
        }
        let output = command.output().unwrap_or_else(|e| panic!("spawn: {e}"));
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    let printed: serde_json::Value =
        serde_json::from_str(&bench(true)).unwrap_or_else(|e| panic!("json: {e}"));
    let summary = bench(false);
    let _ = std::fs::remove_file(&path);
    assert_eq!(printed["total"], 1);
    assert_eq!(printed["max"], 1);
    assert!(summary.starts_with("adebench rubric: 1/1"), "{summary}");
}
