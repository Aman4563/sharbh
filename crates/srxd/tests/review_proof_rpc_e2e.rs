#![forbid(unsafe_code)]

//! End-to-end tests for `RFC-A` (`B3-Review`) Phase A1 `srxd` proof RPCs, lanes, WIP gate, and CAS GC.

use rusqlite::{Connection, OpenFlags};
use srx_proto::{
    AUTOCLEAR_GLOBAL_SCOPE_ID, ConflictState, EvidenceRef, EvidenceRefKind, EvidenceRefStatus,
    GraphCompleteness, MAX_PENDING_HUMAN_REVIEWS, ObligationKind, ProofObligation, ReviewDecideReq,
    ReviewDisposition, ReviewFreezeReq, ReviewProofGetReq, ReviewProofGetResp,
    ReviewQueueStatusResp, ReviewTier, ReviewUnitSummary, RpcEnvelope, SocketPlane, rpc_kind,
};
use srx_store::ReviewUnitProofRow;
use srx_sys::{OsClock, SystemClock};
use srxd::review::{
    ReviewDecideResp, ReviewFreezeResp, ReviewProofBundleV1, ReviewQueueStatusReq,
    write_review_proof_bundle,
};
use srxd::rpc_lanes::{Lane, RpcLanes};
use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonError, DaemonRuntime};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn open_temp_daemon() -> (DaemonRuntime, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "srxd-review-proof-e2e-{}-{}",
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

fn seed_review_proof(
    rt: &DaemonRuntime,
    state_dir: &std::path::Path,
    review_id: [u8; 16],
    repo_id: &str,
    tier: ReviewTier,
    now_ns: i64,
    disposition: Option<(&str, Option<String>, Option<i64>)>,
) -> [u8; 32] {
    let unit = ReviewUnitSummary {
        review_id,
        task_id: [0x10; 16],
        change_id: format!("chg-{}", review_id[0]),
        base_commit: [0x20; 32],
        intent_groups_cas_blake3: [0x30; 32],
        latest_receipt_blake3: None,
        conflict_state: ConflictState::Clean,
        graph_completeness: GraphCompleteness::Exact,
        updated_ns: now_ns,
    };
    rt.record_review_unit(&unit, None)
        .unwrap_or_else(|e| panic!("record_review_unit: {e}"));

    let bundle = ReviewProofBundleV1 {
        obligations: vec![ProofObligation {
            obligation_id: [0x40; 16],
            kind: ObligationKind::FormatOnly,
            scope_symbol: "scip:crates/srx-lint/src/lib.rs#fmt".to_owned(),
            satisfied: true,
            evidence_refs: vec![EvidenceRef {
                kind: EvidenceRefKind::Lane0Mechanical,
                blake3_digest: [0x50; 32],
                producer_tier: 0,
                status: EvidenceRefStatus::Passed,
                counterfactual_diff_digest: None,
            }],
            assumption_summary: "Formatting only.".to_owned(),
        }],
        claim_proven: "Whitespace normalized.".to_owned(),
        unverified_assumptions: vec!["Formatter version pinned.".to_owned()],
        symbol_cone: vec!["crates/srx-lint/src/lib.rs#fmt".to_owned()],
        walkthrough: None,
        future_cost: None,
    };
    let digest = write_review_proof_bundle(state_dir, &bundle)
        .unwrap_or_else(|e| panic!("write_review_proof_bundle: {e}"));
    let (disp, reason, expires_ns) = match disposition {
        Some((d, r, e)) => (Some(d.to_owned()), r, e),
        None => (None, None, None),
    };
    let row = ReviewUnitProofRow {
        review_id,
        repo_id: repo_id.to_owned(),
        obligation_kind: ObligationKind::FormatOnly,
        tier,
        trigger_sentence: "All mechanical checks passed.".to_owned(),
        touches_protected_root: false,
        graph_completeness: GraphCompleteness::Exact,
        assertions_dropped: false,
        proof_bundle_cas_blake3: digest,
        walkthrough_cas_blake3: None,
        policy_epoch: 1,
        disposition: disp,
        disposition_reason: reason,
        expires_ns,
        actor_id: None,
        audit_event_id: None,
        updated_ns: now_ns,
    };
    rt.record_review_unit_proof(&row, Some(now_ns))
        .unwrap_or_else(|e| panic!("record_review_unit_proof: {e}"));
    digest
}

fn find_audit_db(dir: &std::path::Path) -> PathBuf {
    for candidate in [
        dir.join("srx-audit.db"),
        dir.join("state").join("srx-audit.db"),
    ] {
        if candidate.exists() {
            return candidate;
        }
    }
    panic!("srx-audit.db not found under {}", dir.display());
}

#[test]
fn review_proof_lanes_and_unassigned_opcode() {
    assert_eq!(Lane::for_kind(rpc_kind::CMD_REVIEW_PROOF_GET), Lane::Review);
    assert_eq!(Lane::for_kind(rpc_kind::CMD_REVIEW_DECIDE), Lane::Serial);
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR),
        Lane::Control
    );
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_REVIEW_QUEUE_STATUS),
        Lane::Review
    );

    let (rt, dir) = open_temp_daemon();
    let unassigned_env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind: 0x0DDC,
        body_bytes: Vec::new(),
        ext_bytes: Vec::new(),
    };
    assert!(rt.handle_rpc(SocketPlane::Client, &unassigned_env).is_err());

    // Worker plane denied on all 4 opcodes.
    for opcode in [
        rpc_kind::CMD_REVIEW_PROOF_GET,
        rpc_kind::CMD_REVIEW_DECIDE,
        rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR,
        rpc_kind::CMD_REVIEW_QUEUE_STATUS,
    ] {
        let env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: opcode,
            body_bytes: b"{}".to_vec(),
            ext_bytes: Vec::new(),
        };
        let err = rt.handle_rpc(SocketPlane::Worker, &env);
        assert!(
            matches!(
                err,
                Err(DaemonError::UnauthorizedPlane(_)) | Err(DaemonError::BadRequest(_))
            ),
            "expected worker denial on {opcode:#06x}, got {err:?}"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn proof_get_decide_cas_audit_relay_and_break_glass_plane() {
    let (rt, dir) = open_temp_daemon();
    let now_ns = SystemClock.now_ns();
    let review_id = [0xA1; 16];
    let digest = seed_review_proof(
        &rt,
        &rt.config.state_dir,
        review_id,
        "sharbh",
        ReviewTier::AutoVerified,
        now_ns,
        None,
    );

    let proof: ReviewProofGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_PROOF_GET,
        &ReviewProofGetReq { review_id },
    )
    .unwrap_or_else(|e| panic!("proof get: {e}"));
    assert_eq!(proof.receipt.tier, ReviewTier::AutoVerified);
    assert!(proof.receipt.batch_approval_required);
    assert_eq!(proof.proof_bundle_blake3, digest);

    // Worker denied even with valid payload.
    assert!(matches!(
        call_rpc::<_, ReviewProofGetResp>(
            &rt,
            SocketPlane::Worker,
            rpc_kind::CMD_REVIEW_PROOF_GET,
            &ReviewProofGetReq { review_id },
        ),
        Err(DaemonError::UnauthorizedPlane(
            rpc_kind::CMD_REVIEW_PROOF_GET
        ))
    ));

    // BreakGlass denied on Client plane.
    let bg_req = ReviewDecideReq {
        review_id,
        disposition: ReviewDisposition::BreakGlass {
            reason: "INC-9 emergency".to_owned(),
        },
        expected_global_epoch: proof.global_epoch,
        expected_repo_epoch: proof.repo_epoch,
        expected_tier: proof.receipt.tier,
        expected_proof_bundle_blake3: proof.proof_bundle_blake3,
        expected_wave_digest: proof.wave_digest,
    };
    assert!(matches!(
        call_rpc::<_, ReviewDecideResp>(
            &rt,
            SocketPlane::Client,
            rpc_kind::CMD_REVIEW_DECIDE,
            &bg_req,
        ),
        Err(DaemonError::UnauthorizedPlane(rpc_kind::CMD_REVIEW_DECIDE))
    ));

    // CAS mismatches rejected.
    let mut bad_epoch = bg_req.clone();
    bad_epoch.expected_repo_epoch = proof.repo_epoch.saturating_add(99);
    assert!(matches!(
        call_rpc::<_, ReviewDecideResp>(
            &rt,
            SocketPlane::Admin,
            rpc_kind::CMD_REVIEW_DECIDE,
            &bad_epoch,
        ),
        Err(DaemonError::BadRequest(_))
    ));
    let mut bad_wave = bg_req.clone();
    bad_wave.expected_wave_digest = [0xFF; 32];
    assert!(matches!(
        call_rpc::<_, ReviewDecideResp>(
            &rt,
            SocketPlane::Admin,
            rpc_kind::CMD_REVIEW_DECIDE,
            &bad_wave,
        ),
        Err(DaemonError::BadRequest(_))
    ));
    let mut bad_tier = bg_req.clone();
    bad_tier.expected_tier = ReviewTier::WalkthroughRequired;
    assert!(matches!(
        call_rpc::<_, ReviewDecideResp>(
            &rt,
            SocketPlane::Admin,
            rpc_kind::CMD_REVIEW_DECIDE,
            &bad_tier,
        ),
        Err(DaemonError::BadRequest(_))
    ));
    let mut bad_digest = bg_req.clone();
    bad_digest.expected_proof_bundle_blake3 = [0xEE; 32];
    assert!(matches!(
        call_rpc::<_, ReviewDecideResp>(
            &rt,
            SocketPlane::Admin,
            rpc_kind::CMD_REVIEW_DECIDE,
            &bad_digest,
        ),
        Err(DaemonError::BadRequest(_))
    ));

    // BreakGlass succeeds on Admin plane and relays srx_review_proof_v1 into frozen srx-audit.db v1.
    let decided: ReviewDecideResp = call_rpc(
        &rt,
        SocketPlane::Admin,
        rpc_kind::CMD_REVIEW_DECIDE,
        &bg_req,
    )
    .unwrap_or_else(|e| panic!("break glass decide: {e}"));
    assert_eq!(decided.disposition, "BreakGlass");

    let drained = rt
        .drain_outbox()
        .unwrap_or_else(|e| panic!("drain_outbox: {e}"));
    assert!(drained >= 1);

    let audit_path = find_audit_db(&rt.config.state_dir);
    let conn = Connection::open_with_flags(&audit_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap_or_else(|e| panic!("open audit db: {e}"));
    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap_or_else(|e| panic!("read user_version: {e}"));
    assert_eq!(user_version, 1);

    let ext_hits: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM audit_events WHERE ext_jcs LIKE '%srx_review_proof_v1%'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|e| panic!("count ext_jcs: {e}"));
    assert!(ext_hits >= 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn accept_risk_expiry_wip_backpressure_and_queue_status() {
    let (rt, dir) = open_temp_daemon();
    let now_ns = SystemClock.now_ns();

    // Seed 1 expired AcceptRisk row -> read-time escalation to WalkthroughRequired & counted as open.
    let expired_id = [0xB0; 16];
    seed_review_proof(
        &rt,
        &rt.config.state_dir,
        expired_id,
        "sharbh",
        ReviewTier::StandardReview,
        now_ns.saturating_sub(10_000),
        Some((
            "AcceptRisk",
            Some("Temporary exception".to_owned()),
            Some(now_ns.saturating_sub(1)),
        )),
    );
    let expired_view: ReviewProofGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_PROOF_GET,
        &ReviewProofGetReq {
            review_id: expired_id,
        },
    )
    .unwrap_or_else(|e| panic!("expired proof get: {e}"));
    assert_eq!(expired_view.receipt.tier, ReviewTier::WalkthroughRequired);
    assert!(expired_view.receipt.trigger_sentence.contains("expired"));

    // Seed 4 more open items -> total 5 pending -> dispatch paused.
    let mut ids = vec![expired_id];
    for i in 1..MAX_PENDING_HUMAN_REVIEWS {
        let rid = [0xB0 + i as u8; 16];
        seed_review_proof(
            &rt,
            &rt.config.state_dir,
            rid,
            "sharbh",
            ReviewTier::StandardReview,
            now_ns,
            None,
        );
        ids.push(rid);
    }

    let status: ReviewQueueStatusResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_QUEUE_STATUS,
        &ReviewQueueStatusReq {
            repo_id: "sharbh".to_owned(),
        },
    )
    .unwrap_or_else(|e| panic!("queue status: {e}"));
    assert_eq!(status.pending_human_count, MAX_PENDING_HUMAN_REVIEWS);
    assert!(status.dispatch_paused);
    assert!(!status.auto_merge_allowed);

    assert!(matches!(
        rt.check_review_dispatch_gate("sharbh", None, now_ns),
        Err(DaemonError::ReviewQueuePaused {
            pending: 5,
            max: 5,
            ..
        })
    ));

    // Decide one item as FixCode -> count drops to 4, dispatch resumes, and FixCode remediation is exempt.
    let target_id = ids[1];
    let target_proof: ReviewProofGetResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_PROOF_GET,
        &ReviewProofGetReq {
            review_id: target_id,
        },
    )
    .unwrap_or_else(|e| panic!("target proof get: {e}"));
    let _: ReviewDecideResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_DECIDE,
        &ReviewDecideReq {
            review_id: target_id,
            disposition: ReviewDisposition::FixCode,
            expected_global_epoch: target_proof.global_epoch,
            expected_repo_epoch: target_proof.repo_epoch,
            expected_tier: target_proof.receipt.tier,
            expected_proof_bundle_blake3: target_proof.proof_bundle_blake3,
            expected_wave_digest: target_proof.wave_digest,
        },
    )
    .unwrap_or_else(|e| panic!("fix code decide: {e}"));

    assert!(
        rt.check_review_dispatch_gate("sharbh", None, now_ns)
            .is_ok()
    );

    // Re-add one open item to return to 5 pending and verify FixCode remediation exemption.
    let sixth = [0xC6; 16];
    seed_review_proof(
        &rt,
        &rt.config.state_dir,
        sixth,
        "sharbh",
        ReviewTier::StandardReview,
        now_ns,
        None,
    );
    assert!(matches!(
        rt.check_review_dispatch_gate("sharbh", None, now_ns),
        Err(DaemonError::ReviewQueuePaused { .. })
    ));
    assert!(
        rt.check_review_dispatch_gate("sharbh", Some(target_id), now_ns)
            .is_ok()
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn control_lane_freeze_completes_under_serial_stall() {
    let (rt, dir) = open_temp_daemon();
    let lanes = RpcLanes::new();
    let _serial_held = Arc::clone(lanes.semaphore(Lane::Serial))
        .acquire_owned()
        .await
        .unwrap_or_else(|e| panic!("serial permit: {e}"));

    let start = Instant::now();
    let _ctrl = Arc::clone(lanes.semaphore(Lane::Control))
        .acquire_owned()
        .await
        .unwrap_or_else(|e| panic!("control permit: {e}"));
    let frozen: ReviewFreezeResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR,
        &ReviewFreezeReq {
            scope_id: AUTOCLEAR_GLOBAL_SCOPE_ID.to_owned(),
            reason: "INC-42 control lane drill".to_owned(),
        },
    )
    .unwrap_or_else(|e| panic!("freeze: {e}"));
    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(frozen.effective_frozen);
    assert!(frozen.global_epoch >= 1);
    assert!(frozen.freeze_epoch >= 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn escape_incident_trips_breaker_and_cas_gc_marks_evicted_bundle() {
    let (rt, dir) = open_temp_daemon();
    let now_ns = SystemClock.now_ns();
    let review_id = [0xD1; 16];
    let digest = seed_review_proof(
        &rt,
        &rt.config.state_dir,
        review_id,
        "sharbh",
        ReviewTier::AutoVerified,
        now_ns.saturating_sub(31 * 86_400 * 1_000_000_000),
        Some(("BatchApprove", None, None)),
    );

    let frozen = rt
        .record_review_escape_incident("sharbh", review_id, "P0", "escape regression", "sarvex")
        .unwrap_or_else(|e| panic!("record escape: {e}"));
    assert!(frozen.effective_frozen);

    let audit_path = find_audit_db(&rt.config.state_dir);
    let conn = Connection::open_with_flags(&audit_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap_or_else(|e| panic!("open audit db: {e}"));
    let open_breakers: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM breaker_events
             WHERE scope_id = 'autoclear:sharbh' AND kind = 'SystemicFaultStreak' AND status = 'Open'",
            [],
            |r| r.get(0),
        )
        .unwrap_or_else(|e| panic!("count breakers: {e}"));
    assert_eq!(open_breakers, 1);

    // Active pin prevents eviction when budget is 0 before TTL expiry.
    let active_gc = rt
        .gc_review_cas(now_ns.saturating_sub(10 * 86_400 * 1_000_000_000), 0)
        .unwrap_or_else(|e| panic!("active gc: {e}"));
    assert_eq!(active_gc.pins_released, 0);
    assert_eq!(active_gc.files_evicted, 0);

    // After 31 days on terminal AutoVerified row, pin releases and budget=0 evicts blob.
    let expired_gc = rt
        .gc_review_cas(now_ns, 0)
        .unwrap_or_else(|e| panic!("expired gc: {e}"));
    assert!(expired_gc.pins_released >= 1);
    assert!(expired_gc.files_evicted >= 1);

    // Forensic bundle reports CasEvicted cleanly.
    let bundle = rt
        .build_incident_forensic_bundle(review_id)
        .unwrap_or_else(|e| panic!("forensic bundle: {e}"));
    assert_eq!(bundle["proof_bundle"]["status"], "CasEvicted");
    assert_eq!(bundle["systemic_fault_streak_open"], 1);
    assert!(bundle["proof_bundle_blake3"].as_str().is_some());
    assert!(!digest.iter().all(|b| *b == 0));

    let _ = std::fs::remove_dir_all(&dir);
}
