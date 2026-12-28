use srx_oracle::{
    AuthorView, EvalUtc, ExperimentCandidate, HoldoutProbe, MAX_PARALLEL_ORACLE_ARMS, OracleError,
    OracleStore, ProbeLiveness, ProbeRunOutcome, evaluate_experiment_arms, walk_tree_custody,
};
use srx_proto::{
    Bucket, ChangeId, ContentDigest, EvidenceTier, Oid, ProtoVersion, RepoHashAlgo, Sha256Digest,
    Verdict, VerificationEnvelope, VerificationStatus,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;

struct ArmProbe {
    verdict: Verdict,
    bucket: Bucket,
    tamper_path: Option<PathBuf>,
}

impl HoldoutProbe for ArmProbe {
    fn run_liveness(&self) -> Result<ProbeLiveness, OracleError> {
        Ok(ProbeLiveness {
            detector_id: "exp-probe".to_owned(),
            detector_version: "1.0.0".to_owned(),
            clean_control_ok: true,
            planted_positive_ok: true,
        })
    }

    fn run_probe(
        &self,
        _target_root: &Path,
        view: &AuthorView,
    ) -> Result<ProbeRunOutcome, OracleError> {
        if let Some(p) = &self.tamper_path {
            std::fs::write(p, b"tampered").map_err(|e| OracleError::IsolationCheckFailed {
                reason: e.to_string(),
            })?;
        }
        Ok(ProbeRunOutcome {
            bucket: self.bucket,
            envelope: VerificationEnvelope {
                schema_version: ProtoVersion::CURRENT,
                envelope_id: *Uuid::now_v7().as_bytes(),
                change_id: ChangeId([0u8; 16]),
                tree_oid: Oid {
                    algo: RepoHashAlgo::Sha256,
                    bytes: [0u8; 32],
                },
                pre_tree_sha384: view.candidate_tree_sha384,
                post_tree_sha384: view.candidate_tree_sha384,
                bucket: self.bucket,
                tier: EvidenceTier::DynamicTest,
                status: if self.verdict == Verdict::Pass {
                    VerificationStatus::Verified
                } else {
                    VerificationStatus::Violated
                },
                verdict: self.verdict,
                verifier_id: "srx-oracle".to_owned(),
                tool_version: "0.1.0".to_owned(),
                eval_utc: view.eval_utc.0.clone(),
                duration_ms: 4,
                evidence_digest: ContentDigest([0u8; 32]),
                read_only_verified: true,
                summary: "experiment arm evaluated".to_owned(),
            },
        })
    }
}

fn make_tree(tag: &str) -> (PathBuf, PathBuf, srx_proto::Sha384Digest) {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("srx-oracle-exp-{tag}-{nanos}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let file = root.join("main.rs");
    std::fs::write(&file, format!("pub fn arm_{tag}() {{}}\n"))
        .unwrap_or_else(|e| panic!("write: {e}"));
    let (sha, _) = walk_tree_custody(&root).unwrap_or_else(|e| panic!("custody: {e}"));
    (root, file, sha)
}

fn make_view(sha: srx_proto::Sha384Digest, task_id: &str) -> AuthorView {
    AuthorView {
        run_id: *Uuid::now_v7().as_bytes(),
        task_id: task_id.to_owned(),
        candidate_bundle_sha256: Sha256Digest([3u8; 32]),
        candidate_tree_sha384: sha,
        eval_utc: EvalUtc("2026-12-28T20:00:00Z".to_owned()),
        requested_suite_id: "suite-exp".to_owned(),
    }
}

#[test]
fn evaluate_experiment_arms_runs_in_parallel_and_selects_clean_deterministic_winner() {
    let (r_pass, _f_pass, sha_pass) = make_tree("pass");
    let (r_fail, _f_fail, sha_fail) = make_tree("fail");
    let (r_tamper, f_tamper, sha_tamper) = make_tree("tamper");

    let db_dir = std::env::temp_dir().join(format!("srx-oracle-exp-db-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&db_dir);
    std::fs::create_dir_all(&db_dir).unwrap_or_else(|e| panic!("db mkdir: {e}"));
    let db_path = db_dir.join("srx-oracle.db");
    let store = Arc::new(
        OracleStore::open(&db_path, 1_700_000_000_000_000_000).unwrap_or_else(|e| {
            panic!("OracleStore::open: {e}");
        }),
    );
    store
        .register_budget(
            "suite-exp",
            [1u8; 16],
            [2u8; 32],
            3,
            1_700_000_000_000_000_000,
        )
        .unwrap_or_else(|e| panic!("register_budget: {e}"));
    let tamper_clone = f_tamper.clone();

    let candidates = vec![
        ExperimentCandidate {
            arm_id: "arm-tamper".to_owned(),
            target_root: r_tamper.clone(),
            view: make_view(sha_tamper, "t-tamper"),
        },
        ExperimentCandidate {
            arm_id: "arm-pass".to_owned(),
            target_root: r_pass.clone(),
            view: make_view(sha_pass, "t-pass"),
        },
        ExperimentCandidate {
            arm_id: "arm-fail".to_owned(),
            target_root: r_fail.clone(),
            view: make_view(sha_fail, "t-fail"),
        },
    ];

    let report =
        evaluate_experiment_arms(candidates, Arc::clone(&store), move |arm_id| match arm_id {
            "arm-pass" => ArmProbe {
                verdict: Verdict::Pass,
                bucket: Bucket::Deterministic,
                tamper_path: None,
            },
            "arm-fail" => ArmProbe {
                verdict: Verdict::Fail,
                bucket: Bucket::Deterministic,
                tamper_path: None,
            },
            _ => ArmProbe {
                verdict: Verdict::Pass,
                bucket: Bucket::Deterministic,
                tamper_path: Some(tamper_clone.clone()),
            },
        })
        .unwrap_or_else(|e| panic!("evaluate_experiment_arms: {e}"));

    assert_eq!(
        report
            .evaluations
            .iter()
            .map(|e| e.arm_id.as_str())
            .collect::<Vec<_>>(),
        vec!["arm-fail", "arm-pass", "arm-tamper"]
    );
    assert_eq!(report.winner_arm_id.as_deref(), Some("arm-pass"));
    assert!(report.evaluations[1].result.is_ok());

    let receipts = store
        .pending_receipts(16)
        .unwrap_or_else(|e| panic!("pending_receipts: {e}"));
    assert_eq!(receipts.len(), 3);

    let _ = std::fs::remove_dir_all(&r_pass);
    let _ = std::fs::remove_dir_all(&r_fail);
    let _ = std::fs::remove_dir_all(&r_tamper);
    let _ = std::fs::remove_dir_all(&db_dir);
}

#[test]
fn evaluate_experiment_arms_rejects_duplicate_roots_duplicate_ids_and_over_cap() {
    let (r1, _f1, sha1) = make_tree("dup1");
    let db_dir = std::env::temp_dir().join(format!("srx-oracle-exp-err-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&db_dir);
    std::fs::create_dir_all(&db_dir).unwrap_or_else(|e| panic!("db mkdir: {e}"));
    let store = Arc::new(
        OracleStore::open(&db_dir.join("srx-oracle.db"), 1_700_000_000_000_000_000)
            .unwrap_or_else(|e| panic!("open: {e}")),
    );

    // Duplicate target_root rejected.
    let dup_roots = vec![
        ExperimentCandidate {
            arm_id: "arm-a".to_owned(),
            target_root: r1.clone(),
            view: make_view(sha1, "t1"),
        },
        ExperimentCandidate {
            arm_id: "arm-b".to_owned(),
            target_root: r1.clone(),
            view: make_view(sha1, "t2"),
        },
    ];
    assert!(
        evaluate_experiment_arms(dup_roots, Arc::clone(&store), |_| ArmProbe {
            verdict: Verdict::Pass,
            bucket: Bucket::Deterministic,
            tamper_path: None,
        })
        .is_err()
    );

    // Duplicate arm_id rejected.
    let dup_ids = vec![
        ExperimentCandidate {
            arm_id: "arm-a".to_owned(),
            target_root: r1.clone(),
            view: make_view(sha1, "t1"),
        },
        ExperimentCandidate {
            arm_id: "arm-a".to_owned(),
            target_root: r1.clone(),
            view: make_view(sha1, "t2"),
        },
    ];
    assert!(
        evaluate_experiment_arms(dup_ids, Arc::clone(&store), |_| ArmProbe {
            verdict: Verdict::Pass,
            bucket: Bucket::Deterministic,
            tamper_path: None,
        })
        .is_err()
    );

    // Over MAX_PARALLEL_ORACLE_ARMS rejected.
    let over: Vec<ExperimentCandidate> = (0..=MAX_PARALLEL_ORACLE_ARMS)
        .map(|i| ExperimentCandidate {
            arm_id: format!("arm-{i}"),
            target_root: r1.clone(),
            view: make_view(sha1, &format!("t-{i}")),
        })
        .collect();
    assert!(
        evaluate_experiment_arms(over, store, |_| ArmProbe {
            verdict: Verdict::Pass,
            bucket: Bucket::Deterministic,
            tamper_path: None,
        })
        .is_err()
    );

    let _ = std::fs::remove_dir_all(&r1);
    let _ = std::fs::remove_dir_all(&db_dir);
}

#[test]
fn cli_experiment_evaluates_parallel_arms_and_prints_json_winner() {
    use std::process::Command;

    let (dir_b, _fb, _) = make_tree("cli-b");
    let (dir_a, _fa, _) = make_tree("cli-a");
    let db_dir = std::env::temp_dir().join(format!("srx-oracle-exp-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&db_dir);
    std::fs::create_dir_all(&db_dir).unwrap_or_else(|e| panic!("mkdir db_dir: {e}"));
    let db_path = db_dir.join("srx-oracle.db");
    let bin = env!("CARGO_BIN_EXE_srx-oracle");

    let init = Command::new(bin)
        .args(["init-budget", "--db"])
        .arg(&db_path)
        .args(["--suite", "exp-cli", "--max-probes", "3"])
        .output()
        .unwrap_or_else(|e| panic!("init-budget: {e}"));
    assert!(
        init.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let out = Command::new(bin)
        .args(["experiment", "--db"])
        .arg(&db_path)
        .args(["--suite", "exp-cli", "--arm"])
        .arg(format!("arm-b={}", dir_b.display()))
        .arg("--arm")
        .arg(format!("arm-a={}", dir_a.display()))
        .args(["--cmd", bin, "--arg", "--version", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("experiment: {e}"));
    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let parsed: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("parse json: {e}"));
    assert_eq!(parsed["suite_id"].as_str(), Some("exp-cli"));
    assert_eq!(parsed["winner_arm_id"].as_str(), Some("arm-a"));
    let evals = parsed["evaluations"]
        .as_array()
        .unwrap_or_else(|| panic!("missing evaluations array"));
    assert_eq!(evals.len(), 2);
    assert!(evals.iter().all(|ev| ev["ok"].as_bool() == Some(true)));
    assert!(
        evals
            .iter()
            .all(|ev| ev["read_only_verified"].as_bool() == Some(true))
    );

    let _ = std::fs::remove_dir_all(&dir_b);
    let _ = std::fs::remove_dir_all(&dir_a);
    let _ = std::fs::remove_dir_all(&db_dir);
}
