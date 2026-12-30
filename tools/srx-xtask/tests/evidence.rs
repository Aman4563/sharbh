//! G-02: the usable-ADE gate trusts executable evidence only.

use srx_xtask::evidence::{self, EvidenceItem, EvidenceSource};
use srx_xtask::release::{evaluate_usable_ade_gate, parse_semver};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

mod common;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER_COMMIT: &str = "fedcba9876543210fedcba9876543210fedcba98";

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir =
        std::env::temp_dir().join(format!("srx-evidence-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create {}: {e}", dir.display()));
    dir
}

fn passing(source: &EvidenceSource) -> Result<String, String> {
    Ok(common::passing_payload(source))
}

#[test]
fn absent_evidence_fails_closed_for_every_required_item() {
    let dir = temp_dir("absent");
    let items = evidence::required(false);
    assert!(!items.is_empty());

    let missing = evidence::missing(&dir, Ok(COMMIT), &items);

    assert_eq!(missing.len(), items.len());
    for (line, item) in missing.iter().zip(&items) {
        assert!(line.contains(&item.id()), "{line} lacks {}", item.id());
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn collected_passing_evidence_satisfies_the_same_commit_only() {
    let dir = temp_dir("pass");
    let items = evidence::required(true);

    evidence::collect(&dir, COMMIT, &items, &mut passing).unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(
        evidence::missing(&dir, Ok(COMMIT), &items),
        Vec::<String>::new()
    );
    let stale = evidence::missing(&dir, Ok(OTHER_COMMIT), &items);
    assert_eq!(stale.len(), items.len());
    assert!(stale[0].contains("stale"), "{}", stale[0]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn unresolved_commit_fails_closed_even_with_receipts() {
    let dir = temp_dir("nohead");
    let items = evidence::required(false);
    evidence::collect(&dir, COMMIT, &items, &mut passing).unwrap_or_else(|e| panic!("{e}"));

    let missing = evidence::missing(&dir, Err("uncommitted changes"), &items);

    assert_eq!(missing.len(), items.len());
    assert!(missing[0].contains("uncommitted changes"), "{}", missing[0]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn failed_run_leaves_no_receipt_and_removes_the_earlier_one() {
    let dir = temp_dir("failrun");
    let items = evidence::required(false);
    evidence::collect(&dir, COMMIT, &items, &mut passing).unwrap_or_else(|e| panic!("{e}"));
    let broken = items[0].id();

    let mut calls = 0usize;
    let err = evidence::collect(&dir, COMMIT, &items, &mut |source| {
        calls += 1;
        if calls == 1 {
            Err("boom".to_owned())
        } else {
            passing(source)
        }
    })
    .err()
    .unwrap_or_default();

    assert!(err.contains(&broken) && err.contains("boom"), "{err}");
    assert_eq!(calls, items.len(), "collect must report every failure");
    let missing = evidence::missing(&dir, Ok(COMMIT), &items);
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert!(missing[0].contains(&broken));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn payloads_that_do_not_prove_a_pass_are_rejected() {
    let test = EvidenceSource::Test {
        package: "srx-proto",
        target: "wire_freeze",
        name: "golden",
    };
    let cases: [(EvidenceSource, &str); 9] = [
        (test, "test golden ... ignored\n"),
        (test, "test golden ... FAILED\n"),
        (test, "running 0 tests\n"),
        (test, "test golden_other ... ok\n"),
        (EvidenceSource::Drive("def005"), r#"{"all_passed":false}"#),
        (
            EvidenceSource::Drive("ver-plug-01"),
            r#"{"nested":{"passed":true}}"#,
        ),
        (
            EvidenceSource::BenchProof,
            r#"{"schema":"sharbh.attack-proof/v1","passed":true,"entries":[{"canary_leaked_bytes":7,"passed":true}]}"#,
        ),
        (
            EvidenceSource::BenchProof,
            r#"{"schema":"sharbh.attack-proof/v1","passed":true,"entries":[]}"#,
        ),
        (
            EvidenceSource::BenchCuj1,
            r#"{"schema":"sharbh.cuj1-ademark/v1","passed":false}"#,
        ),
    ];
    for (source, payload) in cases {
        let dir = temp_dir("reject");
        let item = EvidenceItem {
            checkpoint: "0A",
            source,
        };
        let res = evidence::collect(&dir, COMMIT, &[item], &mut |_| Ok(payload.to_owned()));
        assert!(res.is_err(), "accepted {payload}");
        assert_eq!(evidence::missing(&dir, Ok(COMMIT), &[item]).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn tampered_receipt_is_rejected() {
    let dir = temp_dir("tamper");
    let items = evidence::required(false);
    evidence::collect(&dir, COMMIT, &items, &mut passing).unwrap_or_else(|e| panic!("{e}"));
    let path = dir.join(items[0].file_name());
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
    fs::write(&path, text.replace(" ... ok", " ... FAILED")).unwrap_or_else(|e| panic!("{e}"));

    let missing = evidence::missing(&dir, Ok(COMMIT), &items);

    assert_eq!(missing.len(), 1, "{missing:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn every_checkpoint_needs_named_tests_and_ga_needs_reports_and_receipts() {
    let alpha = evidence::required(false);
    let ga = evidence::required(true);
    let is_test = |i: &EvidenceItem| matches!(i.source, EvidenceSource::Test { .. });
    for checkpoint in ["0A", "0B", "0C"] {
        assert!(
            alpha
                .iter()
                .any(|i| i.checkpoint == checkpoint && is_test(i))
        );
    }
    assert!(ga.iter().any(|i| i.checkpoint == "0F" && is_test(i)));
    assert!(!alpha.iter().any(|i| i.checkpoint == "0F"));
    assert!(ga.iter().any(|i| i.checkpoint == "0J" && is_test(i)));
    assert!(!alpha.iter().any(|i| i.checkpoint == "0J"));
    assert!(alpha.iter().any(|i| i.source == EvidenceSource::BenchProof));
    for source in [
        EvidenceSource::BenchCuj1,
        EvidenceSource::Drive("def005"),
        EvidenceSource::Drive("ver-plug-01"),
    ] {
        assert!(ga.iter().any(|i| i.source == source), "{source:?}");
    }
    let mut names: Vec<String> = ga.iter().map(EvidenceItem::file_name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), ga.len(), "receipt file names must be unique");
}

#[test]
fn named_test_ids_exist_in_this_repository() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for item in evidence::required(true) {
        let EvidenceSource::Test {
            package,
            target,
            name,
        } = item.source
        else {
            continue;
        };
        let file = repo
            .join("crates")
            .join(package)
            .join("tests")
            .join(format!("{target}.rs"));
        let text = fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let Some(pos) = text.find(&format!("fn {name}(")) else {
            panic!("{} has no test `{name}`", file.display());
        };
        let attrs = text[..pos].rsplit("\n\n").next().unwrap_or_default();
        assert!(
            attrs.contains("test]") && !attrs.contains("#[ignore"),
            "{name} is not a runnable test"
        );
    }
}

#[test]
fn gate_ignores_done_plan_tasks_then_passes_on_real_evidence() {
    let dir = temp_dir("gate");
    common::seed_usable_ade_crates(&dir);
    fs::create_dir_all(dir.join("plan/tasks")).unwrap_or_else(|e| panic!("{e}"));
    for key in ["t-cp0a-foundation", "t-cp0b-sandbox-pty", "t-crate-srx-tui"] {
        let done = format!(
            "<!-- srx:plan:meta -->\n```toml\nschema_version = 1\nid = \"01940000-0000-7000-8000-000000000001\"\nkey = \"{key}\"\nkind = \"task\"\ntitle = \"{key}\"\nstatus = \"done\"\npriority = \"p0\"\ndepends_on = []\nlabels = []\n```\n"
        );
        fs::write(dir.join("plan/tasks").join(format!("{key}.md")), done)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let target = parse_semver("0.1.0-alpha.1").unwrap_or_else(|e| panic!("{e}"));
    let gate = || evaluate_usable_ade_gate(&dir, &target).unwrap_or_else(|e| panic!("{e}"));

    let before = gate();
    assert!(!before.ready, "done plan tasks must not prove readiness");
    assert_eq!(before.missing_crates, Vec::<String>::new());
    assert_eq!(
        before.missing_evidence.len(),
        evidence::required(false).len()
    );

    common::commit_and_collect(&dir, false);

    let after = gate();
    assert!(after.ready, "{:?}", after.missing_evidence);

    fs::write(dir.join("untracked.rs"), "fn x() {}\n").unwrap_or_else(|e| panic!("{e}"));
    assert!(!gate().ready, "a dirty tree voids the evidence");
    let _ = fs::remove_dir_all(&dir);
}
