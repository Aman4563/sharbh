#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `LazyWorkerPool`, `mandrh_rpc`, `review`, and `eval` (`ADR-0040`).

use srx_proto::{
    CasDigestReq, ClientTelemetryPush, ConflictCheckReq, ConflictSeverity, ConflictState,
    ConflictTier, DismissedFeedbackRecord, EvalCompareReq, EvalRunIdReq, EvalRunSpec, EvalStatus,
    GraphCompleteness, ReceiptBlobV1, ReplayExecMode, ReviewUnitIdReq, ReviewUnitListReq,
    ReviewUnitSummary, ScrubbedCmd, SemanticConflict, TestSummary, rpc_kind,
};
use srxd::mandrh_rpc::{
    HOST_RPC_FLAG_EXT_TLV, MANDRH_FORK_COMMIT_TIMEOUT, MANDRH_STATUS_TIMEOUT, MandrhForkTier,
    MandrhHostStatusV2, MandrhWorldForkV2Req, decode_host_rpc_frame, encode_host_rpc_frame,
    timeout_for_mandrh_op, validate_world_fork_v2_gate,
};
use srxd::review::{read_receipt_blob, write_receipt_blob};
use srxd::sup::{LazyWorkerPool, WorkerPoolEntry, WorkerPriority, WorkerSlotState};
use srxd::{DaemonConfig, DaemonRuntime};
use std::fs;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("srxd-m2-{tag}-{}", Uuid::now_v7()))
}

#[test]
fn lazy_worker_pool_idle_reap_rss_preemption_backoff_and_orphans() -> TestResult {
    let default_pool = LazyWorkerPool::default_v010();
    assert_eq!(default_pool.active_count(), 0);
    assert_eq!(default_pool.active_rss_mib(), 0);

    let mut pool = LazyWorkerPool::new(300);
    pool.register(WorkerPoolEntry {
        binary_name: "bot".to_owned(),
        cli_args: vec![],
        idle_ttl_secs: 60,
        max_rss_mib: 180,
        spawn_timeout_ms: 5_000,
        max_restarts: 2,
        priority: WorkerPriority::BackgroundBot,
    });
    pool.register(WorkerPoolEntry {
        binary_name: "idx".to_owned(),
        cli_args: vec![],
        idle_ttl_secs: 120,
        max_rss_mib: 200,
        spawn_timeout_ms: 5_000,
        max_restarts: 2,
        priority: WorkerPriority::Interactive,
    });

    assert!(pool.plan_spawn("bot", 0)?.is_empty());
    pool.mark_running("bot", 101, 0)?;
    assert!(!pool.record_rss("bot", 150));
    assert!(pool.record_rss("bot", 181));

    // Spawning higher-priority `idx` (200 MiB) beside `bot` (181 MiB) exceeds 300 MiB cap.
    let preempt = pool.plan_spawn("idx", 1_000)?;
    assert_eq!(preempt, vec!["bot".to_owned()]);
    pool.mark_stopped("bot");
    pool.mark_running("idx", 202, 1_000)?;

    // Idle reap transitions `idx` back to Stopped after 120 s.
    assert!(pool.reap_idle(60 * 1_000_000_000).is_empty());
    let reaped = pool.reap_idle(121 * 1_000_000_000);
    assert_eq!(reaped, vec![("idx".to_owned(), 202)]);
    assert_eq!(pool.active_rss_mib(), 0);

    // Exponential crash backoff: 1 s, 2 s, then quarantine on 3rd crash.
    let r1 = pool.record_crash("bot", 0)?;
    assert_eq!(r1, 1_000_000_000);
    assert!(pool.plan_spawn("bot", 500_000_000).is_err());
    let r2 = pool.record_crash("bot", 1_000_000_000)?;
    assert_eq!(r2, 3_000_000_000);
    assert!(pool.record_crash("bot", 3_000_000_000).is_err());
    assert!(matches!(
        pool.state("bot"),
        Some(WorkerSlotState::Quarantined { failures: 3 })
    ));

    // Orphan reaper selects only non-zero alive PIDs.
    let orphans = LazyWorkerPool::reap_orphan_pids(&[0, 10, 20, 30], |pid| pid == 20);
    assert_eq!(orphans, vec![20]);
    Ok(())
}

#[test]
fn mandrh_rpc_codec_n1_compat_def_mn_02_gate_and_unix_peercred() -> TestResult {
    assert_eq!(
        timeout_for_mandrh_op(rpc_kind::CMD_MN_HOST_STATUS_V2),
        MANDRH_STATUS_TIMEOUT
    );
    assert_eq!(
        timeout_for_mandrh_op(rpc_kind::CMD_MN_WORLD_FORK_V2),
        MANDRH_FORK_COMMIT_TIMEOUT
    );

    let trace = [0xAB; 24];
    let n1_frame =
        encode_host_rpc_frame(rpc_kind::CMD_MN_HOST_STATUS, 7, b"hi", Some(trace), false)?;
    let n1_decoded = decode_host_rpc_frame(&n1_frame)?;
    assert_eq!(n1_decoded.flags, 0);
    assert_eq!(n1_decoded.trace_ctx, None);
    assert_eq!(n1_decoded.payload, b"hi");

    let ext_frame =
        encode_host_rpc_frame(rpc_kind::CMD_MN_HOST_STATUS_V2, 8, b"ok", Some(trace), true)?;
    let ext_decoded = decode_host_rpc_frame(&ext_frame)?;
    assert_eq!(ext_decoded.flags, HOST_RPC_FLAG_EXT_TLV);
    assert_eq!(ext_decoded.trace_ctx, Some(trace));
    assert_eq!(ext_decoded.payload, b"ok");

    // Unknown flag bits must fail closed.
    let mut bad_flags = n1_frame.clone();
    bad_flags[2] = 0x02;
    assert!(decode_host_rpc_frame(&bad_flags).is_err());

    // DEF-MN-02 gate refuses TierA without host prng_reseed_verified == true.
    let req_a = MandrhWorldForkV2Req {
        world_id: "w-1".to_owned(),
        fork_tier: MandrhForkTier::TierA,
        prng_reseed_verified: true,
    };
    let unverified_status = MandrhHostStatusV2 {
        vm_boot_ms: 120,
        vm_uffd_fault_p99_us: 90,
        vm_oom_kills_total: 0,
        prng_reseed_verified: false,
        stderr_tail: String::new(),
    };
    assert!(validate_world_fork_v2_gate(&req_a, None).is_err());
    assert!(validate_world_fork_v2_gate(&req_a, Some(&unverified_status)).is_err());
    let verified_status = MandrhHostStatusV2 {
        prng_reseed_verified: true,
        ..unverified_status
    };
    validate_world_fork_v2_gate(&req_a, Some(&verified_status))?;

    #[cfg(unix)]
    {
        use std::io::{Read, Write};
        use std::os::unix::fs::PermissionsExt;
        use std::os::unix::net::UnixListener;

        let short_id = &Uuid::now_v7().simple().to_string()[..8];
        let dir = std::path::PathBuf::from(format!("/tmp/srx-mn-{short_id}"));
        fs::create_dir_all(&dir)?;
        let sock = dir.join("h.sock");
        let listener = UnixListener::bind(&sock)?;
        // Mode 0644 must fail closed.
        fs::set_permissions(&sock, fs::Permissions::from_mode(0o644))?;
        assert!(
            srxd::mandrh_rpc::call_mandrh_host_rpc_unix(
                &sock,
                rpc_kind::CMD_MN_HOST_STATUS_V2,
                1,
                b"{}",
                Some(trace),
                true,
            )
            .is_err()
        );
        // Mode 0600 passes peer-UID verification and round-trips EXT_TLV trailer.
        fs::set_permissions(&sock, fs::Permissions::from_mode(0o600))?;
        let srv = std::thread::spawn(move || -> Result<(), String> {
            let (mut conn, _) = listener.accept().map_err(|e| e.to_string())?;
            let mut hdr = [0u8; 12];
            conn.read_exact(&mut hdr).map_err(|e| e.to_string())?;
            let plen = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
            let mut body = vec![0u8; plen];
            conn.read_exact(&mut body).map_err(|e| e.to_string())?;
            let mut tlen = [0u8; 2];
            conn.read_exact(&mut tlen).map_err(|e| e.to_string())?;
            let mut tbody = vec![0u8; usize::from(u16::from_le_bytes(tlen))];
            conn.read_exact(&mut tbody).map_err(|e| e.to_string())?;
            let reply = encode_host_rpc_frame(
                rpc_kind::CMD_MN_HOST_STATUS_V2,
                1,
                b"pong",
                Some(trace),
                true,
            )
            .map_err(|e| e.to_string())?;
            conn.write_all(&reply).map_err(|e| e.to_string())
        });
        let resp = srxd::mandrh_rpc::call_mandrh_host_rpc_unix(
            &sock,
            rpc_kind::CMD_MN_HOST_STATUS_V2,
            1,
            b"{}",
            Some(trace),
            true,
        )?;
        assert_eq!(resp.payload, b"pong");
        assert_eq!(resp.trace_ctx, Some(trace));
        srv.join().map_err(|_| "server thread panicked")??;
        let _ = fs::remove_dir_all(&dir);
    }
    Ok(())
}

#[test]
fn review_unit_receipt_cas_scrub_tamper_and_telemetry_rpc() -> TestResult {
    let state_dir = temp_dir("rev-state");
    let work_dir = temp_dir("rev-work");
    fs::create_dir_all(&work_dir)?;
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        work_dir.clone(),
    ))?;

    let receipt = ReceiptBlobV1 {
        receipt_id: [0x10; 16],
        task_id: [0x11; 16],
        session_id: [0x12; 16],
        snapshot_id: [0x13; 32],
        base_commit: [0x14; 32],
        diff_blake3: [0x15; 32],
        trace_ctx: Some([0x16; 24]),
        commands: vec![ScrubbedCmd {
            argv: vec![
                "curl".to_owned(),
                "sk-ant-api03-1234567890abcdefghijklmnop".to_owned(),
            ],
            exit_code: 0,
            duration_ms: 10,
        }],
        test_summary: TestSummary {
            passed: 3,
            failed: 0,
            skipped: 0,
            duration_ms: 10,
        },
        semantic_conflicts: Vec::new(),
        policy_audit_id: [0x17; 16],
        cost_usd_micros: 500,
    };
    let digest = write_receipt_blob(&state_dir, &receipt)?;
    let fetched = rt.handle_receipt_fetch(&CasDigestReq {
        blake3_digest: digest,
    })?;
    assert!(!fetched.commands[0].argv[1].contains("sk-ant-api03-"));

    // Tampered CAS blob fails BLAKE3 verification.
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    let blob_path = state_dir.join("review-cas").join(format!("{hex}.json"));
    fs::write(&blob_path, b"{}")?;
    assert!(read_receipt_blob(&state_dir, &digest).is_err());

    let unit = ReviewUnitSummary {
        review_id: [0x20; 16],
        task_id: [0x11; 16],
        change_id: "chg-20".to_owned(),
        base_commit: [0x14; 32],
        intent_groups_cas_blake3: [0x21; 32],
        latest_receipt_blake3: Some(digest),
        conflict_state: ConflictState::Warn,
        graph_completeness: GraphCompleteness::Exact,
        updated_ns: 1_000,
    };
    rt.record_review_unit(&unit, Some(1_000))?;
    rt.record_semantic_conflict(&SemanticConflict {
        conflict_id: [0x30; 16],
        worktree_a: "wt-a".to_owned(),
        worktree_b: "wt-b".to_owned(),
        tier: ConflictTier::Tier1Scip,
        symbol_key: "foo::bar".to_owned(),
        severity: ConflictSeverity::Warn,
        completeness: GraphCompleteness::Exact,
        resolved_ns: None,
    })?;
    assert_eq!(rt.worker_pool_active_count(), 0);
    assert_eq!(rt.worker_pool_active_rss_mib(), 0);
    assert_eq!(
        rt.handle_review_unit_get(&ReviewUnitIdReq {
            review_id: unit.review_id
        })?,
        Some(unit.clone())
    );
    assert_eq!(
        rt.handle_review_unit_list(&ReviewUnitListReq {
            task_id: Some(unit.task_id),
            limit: 10
        })?,
        vec![unit]
    );
    let ack = rt.handle_review_dismiss_feedback(&DismissedFeedbackRecord {
        dismissal_id: [0x40; 16],
        repo_id: "Tantrh/sharbh".to_owned(),
        rule_or_finding_id: "r1".to_owned(),
        symbol_fingerprint: [0x41; 32],
        reason: "ok".to_owned(),
        actor_id: "sarvex".to_owned(),
        created_ns: 10,
    })?;
    assert!(ack.stored);
    assert_eq!(
        rt.handle_review_conflicts_check(&ConflictCheckReq {
            worktree_a: "wt-b".to_owned(),
            worktree_b: "wt-a".to_owned(),
        })?
        .len(),
        1
    );

    rt.handle_client_telemetry_push(&ClientTelemetryPush {
        peer_id: "prangri-desktop".to_owned(),
        ffi_panic_total: 1,
        gpu_reset_total: 0,
        fault_ring_tail: vec!["err sk-ant-api03-1234567890abcdefghijklmnop".to_owned()],
        recorded_ns: 2_000,
    })?;

    drop(rt);
    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&work_dir);
    Ok(())
}

#[test]
fn eval_runner_campaign_isolation_paused_cap_checkpoint_and_compare() -> TestResult {
    let state_dir = temp_dir("ev-state");
    let work_dir = temp_dir("ev-work");
    fs::create_dir_all(&work_dir)?;
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        work_dir.clone(),
    ))?;

    let base_spec = EvalRunSpec {
        eval_run_id: [0x51; 16],
        suite_name: "smoke".to_owned(),
        candidate_model: "base-7b".to_owned(),
        rules_sha256: [0x01; 32],
        cap_usd_micros: 1_000,
        exec_mode: ReplayExecMode::StubReplayed,
        wasm_verifier_blake3: None,
    };
    let cand_spec = EvalRunSpec {
        eval_run_id: [0x52; 16],
        candidate_model: "cand-7b".to_owned(),
        ..base_spec.clone()
    };

    let (_, c1) = rt.start_eval_run_with_tasks(&base_spec, 2)?;
    let (_, c2) = rt.start_eval_run_with_tasks(&cand_spec, 2)?;
    assert_ne!(c1, c2);

    // Step 1 succeeds (600 micros).
    let s1 = rt.advance_eval_run_step(&cand_spec.eval_run_id, 600, true, 0, 100)?;
    assert_eq!(s1.status, EvalStatus::Running);
    assert_eq!(s1.resume_cursor, 1);

    // Step 2 costing 500 micros exceeds 1000 cap -> PausedCap without advancing cursor.
    let paused = rt.advance_eval_run_step(&cand_spec.eval_run_id, 500, true, 0, 200)?;
    assert_eq!(paused.status, EvalStatus::PausedCap);
    assert_eq!(paused.resume_cursor, 1);
    assert_eq!(paused.spent_usd_micros, 600);

    // Re-running step 2 within cap (400 micros) completes and pins report CAS blob.
    let done = rt.advance_eval_run_step(&cand_spec.eval_run_id, 400, true, 1, 300)?;
    assert_eq!(done.status, EvalStatus::Completed);
    assert!(done.report_cas_blake3.is_some());
    assert_eq!(
        rt.handle_eval_run_status(&EvalRunIdReq {
            eval_run_id: cand_spec.eval_run_id
        })?
        .status,
        EvalStatus::Completed
    );

    let report = rt.handle_eval_run_compare(&EvalCompareReq {
        baseline_run_id: base_spec.eval_run_id,
        candidate_run_id: cand_spec.eval_run_id,
    })?;
    assert_eq!(report.tasks_passed, 2);
    assert_eq!(report.conflicts_count, 1);
    assert_eq!(report.spent_usd_micros, 1_000);

    drop(rt);
    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&work_dir);
    Ok(())
}

#[test]
fn sdlc_rpc_handlers_and_prangri_telemetry_json_parity() -> TestResult {
    use srx_proto::{
        ProtoVersion, RpcEnvelope, SdlcCursorResetReq, SdlcEmptyReq, SdlcIssueSyncReq,
        SdlcProviderKind, SdlcReceiptPostReq, SdlcWebhookEnvelope, SocketPlane,
    };

    let state_dir = temp_dir("sdlc-state");
    let work_dir = temp_dir("sdlc-work");
    fs::create_dir_all(&work_dir)?;
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        work_dir.clone(),
    ))?;

    // Verify Prangri FfiFaultRing::encode_client_telemetry_push_json payload parity (0x0DD8).
    let prangri_json = r#"{"peer_id":"prangri-peer-1","ffi_panic_total":3,"gpu_reset_total":2,"fault_ring_tail":["leaf=1 kind=4 status=65535 gen=0 ts=1000"],"recorded_ns":1700000}"#;
    let decoded_push: ClientTelemetryPush = serde_json::from_str(prangri_json)?;
    rt.handle_client_telemetry_push(&decoded_push)?;

    let call = |plane: SocketPlane, kind: u16, body: Vec<u8>| {
        let env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind,
            body_bytes: body,
            ext_bytes: Vec::new(),
        };
        rt.handle_rpc(plane, &env)
    };

    // Issue sync (0x0DE2) and status list (0x0DE0).
    let cursor = rt.handle_sdlc_issue_sync(&SdlcIssueSyncReq {
        provider: SdlcProviderKind::Linear,
        external_id: "LIN-42".to_owned(),
        correlation_id: "task-42".to_owned(),
    })?;
    assert_eq!(cursor.provider, SdlcProviderKind::Linear);
    assert_eq!(cursor.external_id, "LIN-42");
    assert_eq!(cursor.correlation_id, "task-42");

    let list = rt.handle_sdlc_connector_status(&SdlcEmptyReq {})?;
    assert_eq!(list.len(), 1);

    // Webhook ingest (0x0DE1): valid, duplicate, loop (hop_count > 2), untrusted rank mismatch.
    let base_hook = SdlcWebhookEnvelope {
        provider: SdlcProviderKind::GitHub,
        delivery_id: "deliv-1".to_owned(),
        origin_trace_id: [0x11; 16],
        hop_count: 1,
        trust_rank: 0,
        payload_sha256: [0x22; 32],
        body_cas_blake3: [0x33; 32],
        received_ns: 1_000,
    };
    let ok_ack = rt.handle_sdlc_webhook_ingest(&base_hook)?;
    assert!(ok_ack.accepted);
    assert_eq!(ok_ack.dlq_reason, None);

    let dup_ack = rt.handle_sdlc_webhook_ingest(&base_hook)?;
    assert!(!dup_ack.accepted);
    assert_eq!(dup_ack.dlq_reason.as_deref(), Some("DuplicateDelivery"));

    let mut loop_hook = base_hook.clone();
    loop_hook.delivery_id = "deliv-loop".to_owned();
    loop_hook.hop_count = 3;
    let loop_ack = rt.handle_sdlc_webhook_ingest(&loop_hook)?;
    assert!(!loop_ack.accepted);
    assert_eq!(loop_ack.dlq_reason.as_deref(), Some("LoopDetected"));

    let mut rank_hook = base_hook;
    rank_hook.delivery_id = "deliv-rank".to_owned();
    rank_hook.trust_rank = 3;
    let rank_ack = rt.handle_sdlc_webhook_ingest(&rank_hook)?;
    assert!(!rank_ack.accepted);
    assert_eq!(
        rank_ack.dlq_reason.as_deref(),
        Some("UntrustedRankMismatch")
    );

    // Receipt post (0x0DE3) updates matching cursor and rejects hop_count > 2.
    let post_ack = rt.handle_sdlc_receipt_post(&SdlcReceiptPostReq {
        provider: SdlcProviderKind::Linear,
        external_id: "LIN-42".to_owned(),
        receipt_cas_blake3: [0x77; 32],
        origin_trace_id: [0x88; 16],
        hop_count: 1,
    })?;
    assert!(post_ack.posted);
    assert_eq!(
        rt.handle_sdlc_connector_status(&SdlcEmptyReq {})?[0].last_event_sha256,
        [0x77; 32]
    );
    assert!(
        rt.handle_sdlc_receipt_post(&SdlcReceiptPostReq {
            provider: SdlcProviderKind::Linear,
            external_id: "LIN-42".to_owned(),
            receipt_cas_blake3: [0x77; 32],
            origin_trace_id: [0x88; 16],
            hop_count: 3,
        })
        .is_err()
    );

    // Cursor reset (0x0DE4) clears last_event_sha256 for existing cursor only.
    let reset = rt.handle_sdlc_cursor_reset(&SdlcCursorResetReq {
        provider: SdlcProviderKind::Linear,
        external_id: "LIN-42".to_owned(),
    })?;
    assert_eq!(reset.last_event_sha256, [0u8; 32]);
    assert_eq!(reset.correlation_id, "task-42");

    assert!(
        rt.handle_sdlc_cursor_reset(&SdlcCursorResetReq {
            provider: SdlcProviderKind::Linear,
            external_id: "LIN-MISSING".to_owned(),
        })
        .is_err()
    );
    assert_eq!(rt.handle_sdlc_connector_status(&SdlcEmptyReq {})?.len(), 1);

    // Distinct receipt advances last_event_sha256; replaying stale receipt does not rewind it.
    let adv_ack = rt.handle_sdlc_receipt_post(&SdlcReceiptPostReq {
        provider: SdlcProviderKind::Linear,
        external_id: "LIN-42".to_owned(),
        receipt_cas_blake3: [0x99; 32],
        origin_trace_id: [0x88; 16],
        hop_count: 1,
    })?;
    assert!(adv_ack.posted);
    let replay_ack = rt.handle_sdlc_receipt_post(&SdlcReceiptPostReq {
        provider: SdlcProviderKind::Linear,
        external_id: "LIN-42".to_owned(),
        receipt_cas_blake3: [0x77; 32],
        origin_trace_id: [0x88; 16],
        hop_count: 1,
    })?;
    assert!(!replay_ack.posted);
    assert_eq!(
        rt.handle_sdlc_connector_status(&SdlcEmptyReq {})?[0].last_event_sha256,
        [0x99; 32]
    );

    // Identifier validation rejects whitespace, leading '-', '..', and '\\'.
    for bad in ["bad id", "-leading", "a..b", "a\\b"] {
        assert!(
            rt.handle_sdlc_issue_sync(&SdlcIssueSyncReq {
                provider: SdlcProviderKind::Linear,
                external_id: bad.to_owned(),
                correlation_id: "task-ok".to_owned(),
            })
            .is_err(),
            "expected error for external_id={bad:?}"
        );
    }

    // SocketPlane::Worker is unauthorized on every CMD_SDLC_* opcode.
    for (op, body) in [
        (
            rpc_kind::CMD_SDLC_CONNECTOR_STATUS,
            serde_json::to_vec(&SdlcEmptyReq {})?,
        ),
        (
            rpc_kind::CMD_SDLC_WEBHOOK_INGEST,
            serde_json::to_vec(&rank_hook)?,
        ),
        (
            rpc_kind::CMD_SDLC_ISSUE_SYNC,
            serde_json::to_vec(&SdlcIssueSyncReq {
                provider: SdlcProviderKind::Jira,
                external_id: "JIRA-1".to_owned(),
                correlation_id: "task-1".to_owned(),
            })?,
        ),
        (
            rpc_kind::CMD_SDLC_RECEIPT_POST,
            serde_json::to_vec(&SdlcReceiptPostReq {
                provider: SdlcProviderKind::Jira,
                external_id: "JIRA-1".to_owned(),
                receipt_cas_blake3: [0x44; 32],
                origin_trace_id: [0x55; 16],
                hop_count: 0,
            })?,
        ),
        (
            rpc_kind::CMD_SDLC_CURSOR_RESET,
            serde_json::to_vec(&SdlcCursorResetReq {
                provider: SdlcProviderKind::Jira,
                external_id: "JIRA-1".to_owned(),
            })?,
        ),
    ] {
        assert!(
            call(SocketPlane::Worker, op, body).is_err(),
            "expected Worker denial for op 0x{op:04X}"
        );
    }

    drop(rt);
    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&work_dir);
    Ok(())
}
