#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx-vcs` multi-repo lock isolation and contract saga helpers (`RFC-B`).

use srx_proto::{
    BLAST_RADIUS_COMPENSATING, BLAST_RADIUS_REVERSIBLE, ChangeId, ContractRepoDraft,
    ContractRepoEntry, ContractRepoState, ContractStage, IdempotencyKey, Oid, RepoHashAlgo,
};
use srx_vcs::{
    HardenedGitRunner, LocalRefineryQueue, RefineryItem, RefineryQueue, RefineryState,
    advance_ref_cas, plan_compensating_revert, prepare_staging_ref, read_ref_oid,
    recover_after_partial_failure, staging_ref_for_batch, validate_contract_dag,
    verify_compensating_revert_on_staging,
};
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn make_oid(byte: u8) -> Oid {
    let mut b = [0u8; 32];
    b[..20].fill(byte);
    Oid {
        algo: RepoHashAlgo::Sha1,
        bytes: b,
    }
}

fn make_item(key: u8, head: u8, branch: &str) -> RefineryItem {
    RefineryItem {
        queue_id: 0,
        idempotency_key: IdempotencyKey([key; 16]),
        change_id: ChangeId([key; 16]),
        head_oid: make_oid(head),
        target_branch: branch.to_owned(),
        required_lanes: vec!["lane0".to_owned()],
        state: RefineryState::Queued,
    }
}

#[test]
fn refinery_locks_isolate_by_repo_id_and_target_branch() -> TestResult {
    let q = LocalRefineryQueue::new();
    let id_a = q.enqueue_for_repo("sharbh", make_item(1, 0x11, "main"))?;
    let id_b = q.enqueue_for_repo("mandrh", make_item(2, 0x22, "main"))?;
    assert_ne!(id_a, id_b);

    let first = q.step_next()?.ok_or("expected sharbh/main")?;
    let second = q.step_next()?.ok_or("expected mandrh/main")?;
    assert_eq!(first.queue_id, id_a);
    assert_eq!(second.queue_id, id_b);

    // Same repo + branch still serializes.
    let id_a2 = q.enqueue_for_repo("sharbh", make_item(3, 0x33, "main"))?;
    assert!(q.step_next()?.is_none());
    q.complete_item(id_a, RefineryState::Landed)?;
    let third = q.step_next()?.ok_or("expected sharbh/main after release")?;
    assert_eq!(third.queue_id, id_a2);
    Ok(())
}

#[test]
fn dag_validation_rejects_cycles_and_orders_revert() -> TestResult {
    let a = ContractRepoDraft {
        repo_id: "sharbh".to_owned(),
        repo_rel_path: "crates/srx-proto".to_owned(),
        target_branch: "main".to_owned(),
        stage: ContractStage::Expand,
        oid_algo: 1,
        depends_on: vec![],
        command_argv: None,
    };
    let b = ContractRepoDraft {
        repo_id: "mandrh".to_owned(),
        repo_rel_path: "mandrh-core".to_owned(),
        target_branch: "main".to_owned(),
        stage: ContractStage::Migrate,
        oid_algo: 1,
        depends_on: vec!["sharbh".to_owned()],
        command_argv: None,
    };
    let c = ContractRepoDraft {
        repo_id: "prangri".to_owned(),
        repo_rel_path: "prangri-ui".to_owned(),
        target_branch: "main".to_owned(),
        stage: ContractStage::Contract,
        oid_algo: 1,
        depends_on: vec!["mandrh".to_owned()],
        command_argv: None,
    };
    let order = validate_contract_dag(&[c.clone(), a.clone(), b.clone()])?;
    assert_eq!(order, vec!["sharbh", "mandrh", "prangri"]);

    // Cycle rejected.
    let mut a_cyc = a;
    a_cyc.depends_on = vec!["prangri".to_owned()];
    assert!(validate_contract_dag(&[a_cyc, b, c]).is_err());

    let mk_entry = |id: &str, deps: Vec<&str>, state: ContractRepoState, rev: Option<[u8; 32]>| {
        ContractRepoEntry {
            batch_id: [0x10; 16],
            repo_id: id.to_owned(),
            repo_rel_path: id.to_owned(),
            target_branch: "main".to_owned(),
            stage: ContractStage::Expand,
            state,
            staging_ref: "refs/heads/srx-contract/10101010101010101010101010101010".to_owned(),
            expected_tip_oid: None,
            revert_commit_oid: rev,
            verifier_digest: None,
            depends_on: deps.into_iter().map(str::to_owned).collect(),
            updated_ns: 1_000,
        }
    };

    let unmerged = vec![
        mk_entry("sharbh", vec![], ContractRepoState::StagingReady, None),
        mk_entry(
            "mandrh",
            vec!["sharbh"],
            ContractRepoState::StagingReady,
            None,
        ),
    ];
    let rev_plan = plan_compensating_revert(&unmerged)?;
    assert_eq!(rev_plan.blast_radius_label, BLAST_RADIUS_REVERSIBLE);
    assert_eq!(rev_plan.revert_order, vec!["mandrh", "sharbh"]);

    // Landed without revert commit fails closed.
    let landed_no_rev = vec![
        mk_entry("sharbh", vec![], ContractRepoState::Landed, None),
        mk_entry("mandrh", vec!["sharbh"], ContractRepoState::Pending, None),
    ];
    assert!(plan_compensating_revert(&landed_no_rev).is_err());

    let landed_ok = vec![
        mk_entry(
            "sharbh",
            vec![],
            ContractRepoState::Landed,
            Some([0x55; 32]),
        ),
        mk_entry(
            "mandrh",
            vec!["sharbh"],
            ContractRepoState::ConflictWaiting,
            Some([0x66; 32]),
        ),
        mk_entry("prangri", vec!["mandrh"], ContractRepoState::Pending, None),
    ];
    let comp_plan = plan_compensating_revert(&landed_ok)?;
    assert_eq!(comp_plan.blast_radius_label, BLAST_RADIUS_COMPENSATING);
    assert_eq!(comp_plan.revert_order, vec!["prangri", "mandrh", "sharbh"]);

    let recovery = recover_after_partial_failure(&landed_ok, "mandrh")?;
    assert_eq!(recovery.frozen_downstream_repos, vec!["prangri"]);
    assert_eq!(
        recovery.updated_states.get("sharbh"),
        Some(&ContractRepoState::Landed)
    );
    assert_eq!(
        recovery.updated_states.get("mandrh"),
        Some(&ContractRepoState::ConflictWaiting)
    );
    Ok(())
}

#[test]
fn staging_ref_cas_and_compensating_revert_work_on_real_git_repo() -> TestResult {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-vcs-contract-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let run_git = |args: &[&str]| -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .args(args)
            .current_dir(&dir)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@sharbh.local")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@sharbh.local")
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };
    run_git(&["init", "-b", "main"])?;
    fs::write(dir.join("contract.txt"), "v1\n")?;
    run_git(&["add", "contract.txt"])?;
    run_git(&["commit", "-m", "base", "--no-gpg-sign"])?;

    let runner = HardenedGitRunner::new();
    let base_oid = read_ref_oid(&runner, &dir, "refs/heads/main", RepoHashAlgo::Sha1)?
        .ok_or("missing main oid")?;

    fs::write(dir.join("contract.txt"), "v2\n")?;
    run_git(&["add", "contract.txt"])?;
    run_git(&["commit", "-m", "candidate", "--no-gpg-sign"])?;
    let cand_oid = read_ref_oid(&runner, &dir, "refs/heads/main", RepoHashAlgo::Sha1)?
        .ok_or("missing candidate oid")?;

    let batch_id = [0xAB; 16];
    let sref = prepare_staging_ref(&runner, &dir, &batch_id, &cand_oid, None)?;
    assert_eq!(sref, staging_ref_for_batch(&batch_id)?);

    // Wrong expected tip must fail closed with RefCasConflict.
    assert!(advance_ref_cas(&runner, &dir, &sref, Some(&base_oid), &base_oid).is_err());

    let rev_oid = verify_compensating_revert_on_staging(&runner, &dir, &base_oid, &cand_oid)?;
    advance_ref_cas(&runner, &dir, &sref, Some(&cand_oid), &rev_oid)?;
    assert_eq!(
        read_ref_oid(&runner, &dir, &sref, RepoHashAlgo::Sha1)?,
        Some(rev_oid)
    );

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
