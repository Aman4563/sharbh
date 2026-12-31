#![forbid(unsafe_code)]

//! End-to-end tests for `RFC-B` cross-repo contract RPCs, lane isolation, Cedar gates, and audit v1.

use rusqlite::{Connection, OpenFlags};
use srx_kernel::{CONTRACT_EXT_JCS_KEY, ContractExtV1};
use srx_proto::{
    BLAST_RADIUS_REVERSIBLE, ContractBatchAdvanceReq, ContractBatchCreateReq, ContractBatchGetReq,
    ContractBatchGetResp, ContractBatchListReq, ContractBatchListResp, ContractBatchRevertReq,
    ContractBatchRevertResp, ContractBatchState, ContractRepoDraft, ContractStage,
    ContractTargetKind, EXT_CAP_CONTRACTS_V1, EgressTier, ReviewDecideReq, ReviewDisposition,
    RpcEnvelope, SocketPlane, SurfaceKind, rpc_kind,
};
use srx_sys::{OsClock, SystemClock};
use srxd::contracts::require_contracts_cap;
use srxd::rpc_lanes::{Lane, RpcLanes};
use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonError, DaemonRuntime};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn open_temp_daemon() -> (DaemonRuntime, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "srxd-contract-e2e-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(dir.clone(), ws))
        .unwrap_or_else(|e| panic!("open daemon: {e}"));
    (rt, dir)
}

fn call_rpc<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
    rt: &DaemonRuntime,
    plane: SocketPlane,
    kind: u16,
    req: &Req,
) -> Result<Resp, DaemonError> {
    let env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind,
        body_bytes: serde_json::to_vec(req).unwrap_or_else(|e| panic!("encode req: {e}")),
        ext_bytes: Vec::new(),
    };
    let (bytes, _) = rt.handle_rpc(plane, &env)?;
    Ok(serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("decode resp: {e}")))
}

fn seed_project(state_dir: &std::path::Path, project_id: [u8; 16]) {
    let conn = Connection::open(state_dir.join("srx-kernel.db"))
        .unwrap_or_else(|e| panic!("open kernel db: {e}"));
    conn.execute(
        "INSERT INTO multi_repo_projects (project_id, group_id, root_path, repo_rel_paths_json, icon_digest, created_ns)
         VALUES (?1, NULL, '/tmp/trika', '[\"sharbh\",\"mandrh\"]', NULL, 100)",
        rusqlite::params![project_id.as_slice()],
    )
    .unwrap_or_else(|e| panic!("insert multi_repo_projects: {e}"));
}

#[tokio::test]
async fn contract_lanes_cap_token_and_revert_bypasses_stalled_serial() {
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_CONTRACT_BATCH_CREATE),
        Lane::Serial
    );
    assert_eq!(Lane::for_kind(rpc_kind::CMD_CONTRACT_BATCH_GET), Lane::Sdlc);
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_CONTRACT_BATCH_LIST),
        Lane::Sdlc
    );
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_CONTRACT_BATCH_VERIFY),
        Lane::Sdlc
    );
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_CONTRACT_BATCH_ADVANCE),
        Lane::Serial
    );
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_CONTRACT_BATCH_REVERT),
        Lane::Control
    );
    assert!(DaemonRuntime::DAEMON_EXT_CAPS_V2.contains(&EXT_CAP_CONTRACTS_V1));
    assert!(require_contracts_cap(&[EXT_CAP_CONTRACTS_V1.to_owned()]).is_ok());
    assert!(require_contracts_cap(&["review_v1".to_owned()]).is_err());

    let lanes = RpcLanes::new();
    let _serial_hold = Arc::clone(lanes.semaphore(Lane::Serial))
        .acquire_owned()
        .await
        .unwrap_or_else(|e| panic!("serial permit: {e}"));
    let t0 = Instant::now();
    let _ctrl = Arc::clone(lanes.semaphore(Lane::for_kind(rpc_kind::CMD_CONTRACT_BATCH_REVERT)))
        .acquire_owned()
        .await
        .unwrap_or_else(|e| panic!("control permit: {e}"));
    assert!(t0.elapsed() < Duration::from_secs(5));
}

#[test]
fn contract_rpc_lifecycle_worker_denial_cedar_and_audit_v1() {
    let (rt, dir) = open_temp_daemon();
    let project_id = *uuid::Uuid::now_v7().as_bytes();
    seed_project(&dir, project_id);

    let create_req = ContractBatchCreateReq {
        idempotency_key: *uuid::Uuid::now_v7().as_bytes(),
        project_id,
        target_kind: ContractTargetKind::OpenApi,
        repos: vec![
            ContractRepoDraft {
                repo_id: "sharbh".to_owned(),
                repo_rel_path: "crates/srx-proto".to_owned(),
                target_branch: "main".to_owned(),
                stage: ContractStage::Expand,
                oid_algo: 1,
                depends_on: vec![],
                command_argv: None,
            },
            ContractRepoDraft {
                repo_id: "mandrh".to_owned(),
                repo_rel_path: "mandrh-core".to_owned(),
                target_branch: "main".to_owned(),
                stage: ContractStage::Migrate,
                oid_algo: 1,
                depends_on: vec!["sharbh".to_owned()],
                command_argv: None,
            },
        ],
        summary: "Expand API schema v2".to_owned(),
    };

    // Worker plane rejected on all contract opcodes.
    let worker_err = call_rpc::<_, ContractBatchGetResp>(
        &rt,
        SocketPlane::Worker,
        rpc_kind::CMD_CONTRACT_BATCH_CREATE,
        &create_req,
    );
    assert!(matches!(worker_err, Err(DaemonError::UnauthorizedPlane(_))));

    let created: ContractBatchGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTRACT_BATCH_CREATE,
        &create_req,
    )
    .unwrap_or_else(|e| panic!("create failed: {e}"));
    assert_eq!(created.summary.state, ContractBatchState::Draft);

    // Get + List.
    let fetched: ContractBatchGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTRACT_BATCH_GET,
        &ContractBatchGetReq {
            batch_id: created.summary.batch_id,
        },
    )
    .unwrap_or_else(|e| panic!("get failed: {e}"));
    assert_eq!(fetched.repos.len(), 2);

    let listed: ContractBatchListResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTRACT_BATCH_LIST,
        &ContractBatchListReq {
            project_id: Some(project_id),
            stage: None,
            limit: 10,
        },
    )
    .unwrap_or_else(|e| panic!("list failed: {e}"));
    assert_eq!(listed.batches.len(), 1);

    // Advance before verify must fail closed via Cedar inv-contract-3.
    let early_adv = call_rpc::<_, ContractBatchGetResp>(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTRACT_BATCH_ADVANCE,
        &ContractBatchAdvanceReq {
            batch_id: created.summary.batch_id,
            target_stage: ContractStage::Expand,
            expected_state: ContractBatchState::Draft,
            expected_manifest_blake3: created.summary.manifest_cas_blake3,
            human_confirmed: true,
        },
    );
    assert!(matches!(early_adv, Err(DaemonError::Policy(_))));

    // Verify transitions to Verified.
    let verified: ContractBatchGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTRACT_BATCH_VERIFY,
        &srx_proto::ContractBatchVerifyReq {
            batch_id: created.summary.batch_id,
            dry_run: true,
            expected_manifest_blake3: created.summary.manifest_cas_blake3,
        },
    )
    .unwrap_or_else(|e| panic!("verify failed: {e}"));
    assert_eq!(verified.summary.state, ContractBatchState::Verified);
    assert!(verified.summary.skew_ok && verified.summary.revert_verified);

    // AirgapLocal forbids Migrate advance (inv-contract-4).
    let airgap_migrate = rt.handle_contract_batch_advance(
        SocketPlane::Client,
        "operator",
        EgressTier::AirgapLocal,
        &ContractBatchAdvanceReq {
            batch_id: created.summary.batch_id,
            target_stage: ContractStage::Migrate,
            expected_state: ContractBatchState::Verified,
            expected_manifest_blake3: verified.summary.manifest_cas_blake3,
            human_confirmed: true,
        },
    );
    assert!(matches!(airgap_migrate, Err(DaemonError::Policy(_))));

    // NarrowPrecondition via CMD_REVIEW_DECIDE succeeds on Verified batch.
    let review_id = *uuid::Uuid::now_v7().as_bytes();
    let task_id = *uuid::Uuid::now_v7().as_bytes();
    let now_ns = SystemClock.now_ns();
    {
        let bundle = srxd::review::ReviewProofBundleV1 {
            obligations: vec![srx_proto::ProofObligation {
                obligation_id: [0x40; 16],
                kind: srx_proto::ObligationKind::DeterministicCheck,
                scope_symbol: "scip:crates/srx-proto/src/contract.rs#ContractStage".to_owned(),
                satisfied: true,
                evidence_refs: vec![srx_proto::EvidenceRef {
                    kind: srx_proto::EvidenceRefKind::ContractCheck,
                    blake3_digest: [0x50; 32],
                    producer_tier: 1,
                    status: srx_proto::EvidenceRefStatus::Passed,
                    counterfactual_diff_digest: None,
                }],
                assumption_summary: "Skew check verified.".to_owned(),
            }],
            claim_proven: "Contract verified.".to_owned(),
            unverified_assumptions: vec![],
            symbol_cone: vec![],
            walkthrough: None,
            future_cost: None,
        };
        let digest = srxd::review::write_review_proof_bundle(&dir, &bundle)
            .unwrap_or_else(|e| panic!("write_review_proof_bundle: {e}"));
        let conn = Connection::open(dir.join("srx-kernel.db"))
            .unwrap_or_else(|e| panic!("open kernel db: {e}"));
        conn.execute(
            "INSERT INTO review_units (review_id, task_id, change_id, base_commit, intent_groups_cas_blake3, latest_receipt_blake3, conflict_state, graph_completeness, updated_ns)
             VALUES (?1, ?2, 'chg-narrow', ?3, ?4, NULL, 'Clean', 'Exact', ?5)",
            rusqlite::params![
                review_id.as_slice(),
                task_id.as_slice(),
                [0x11u8; 32].as_slice(),
                [0x22u8; 32].as_slice(),
                now_ns,
            ],
        )
        .unwrap_or_else(|e| panic!("insert review_unit: {e}"));
        conn.execute(
            "INSERT INTO review_unit_proofs (review_id, repo_id, obligation_kind, tier, trigger_sentence, touches_protected_root, graph_completeness, assertions_dropped, proof_bundle_cas_blake3, walkthrough_cas_blake3, policy_epoch, disposition, disposition_reason, expires_ns, actor_id, audit_event_id, updated_ns)
             VALUES (?1, 'sharbh', 'DeterministicCheck', 'StandardReview', 'Schema change.', 0, 'Exact', 0, ?2, NULL, 1, NULL, NULL, NULL, NULL, NULL, ?3)",
            rusqlite::params![review_id.as_slice(), digest.as_slice(), now_ns],
        )
        .unwrap_or_else(|e| panic!("insert review_unit_proof: {e}"));
    }
    let proof: srx_proto::ReviewProofGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_PROOF_GET,
        &srx_proto::ReviewProofGetReq { review_id },
    )
    .unwrap_or_else(|e| panic!("get proof: {e}"));
    let _decided: srxd::review::ReviewDecideResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_DECIDE,
        &ReviewDecideReq {
            review_id,
            disposition: ReviewDisposition::NarrowPrecondition {
                contract_batch_id: created.summary.batch_id,
                reason: "Narrow optional field after skew pass".to_owned(),
                precondition_digest: [0x77; 32],
            },
            expected_global_epoch: proof.global_epoch,
            expected_repo_epoch: proof.repo_epoch,
            expected_tier: proof.receipt.tier,
            expected_proof_bundle_blake3: proof.proof_bundle_blake3,
            expected_wave_digest: proof.wave_digest,
        },
    )
    .unwrap_or_else(|e| panic!("narrow decide failed: {e}"));

    // Advance Expand succeeds under AirgapLocal.
    let expanded: ContractBatchGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTRACT_BATCH_ADVANCE,
        &ContractBatchAdvanceReq {
            batch_id: created.summary.batch_id,
            target_stage: ContractStage::Expand,
            expected_state: ContractBatchState::Verified,
            expected_manifest_blake3: verified.summary.manifest_cas_blake3,
            human_confirmed: true,
        },
    )
    .unwrap_or_else(|e| panic!("advance expand failed: {e}"));
    assert_eq!(expanded.summary.state, ContractBatchState::Expanding);

    // Revert executes on Control lane and returns reverse-topo order + reversible label.
    let reverted: ContractBatchRevertResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTRACT_BATCH_REVERT,
        &ContractBatchRevertReq {
            batch_id: created.summary.batch_id,
            plan_only: false,
            reason: "Abort rollout in test".to_owned(),
            expected_state: ContractBatchState::Expanding,
        },
    )
    .unwrap_or_else(|e| panic!("revert failed: {e}"));
    assert_eq!(reverted.state, ContractBatchState::Reverted);
    assert_eq!(reverted.blast_radius_label, BLAST_RADIUS_REVERSIBLE);
    assert_eq!(reverted.revert_order, vec!["mandrh", "sharbh"]);

    // Drain outbox and verify frozen srx-audit.db v1 holds srx_contract_v1.
    let _ = SurfaceKind::Cli;
    let drained = rt
        .drain_outbox()
        .unwrap_or_else(|e| panic!("drain_outbox: {e}"));
    assert!(drained >= 1);
    let aconn =
        Connection::open_with_flags(dir.join("srx-audit.db"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap_or_else(|e| panic!("open audit ro: {e}"));
    let audit_ver: u32 = aconn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap_or_else(|e| panic!("audit user_version: {e}"));
    assert_eq!(audit_ver, 1);
    let mut stmt = aconn
        .prepare("SELECT ext_jcs FROM audit_events WHERE ext_jcs LIKE ?1")
        .unwrap_or_else(|e| panic!("prepare audit scan: {e}"));
    let rows: Vec<String> = stmt
        .query_map([format!("%{CONTRACT_EXT_JCS_KEY}%")], |r| r.get(0))
        .unwrap_or_else(|e| panic!("query audit scan: {e}"))
        .filter_map(Result::ok)
        .collect();
    assert!(!rows.is_empty());
    assert!(rows.iter().any(|j| {
        ContractExtV1::extract_from_ext_jcs(j)
            .ok()
            .flatten()
            .is_some()
    }));
    drop(stmt);
    drop(aconn);
    drop(rt);
    let _ = std::fs::remove_dir_all(&dir);
}
