#![forbid(unsafe_code)]

//! Tier 1 integration tests for `RFC-H1` `HAVO` RPCs (`0x0DF0..=0x0DF5`), `EXT_CAP_HAVO_V1`
//! handshake negotiation, `ReviewProofGetV2Resp` on `0x0DD9`, `WebZeroJs` tracking, and
//! `Cedar` `inv-havo-1..3` + `inv-9-plan-explore-readonly`.

use rusqlite::Connection;
use srx_policy::AgentMode;
use srx_proto::{
    ClientHello, ConflictState, EXT_CAP_HAVO_V1, EXT_TAG_CAP_EXT_V2, EscapeSeverity, EvidenceRef,
    EvidenceRefKind, EvidenceRefStatus, ExtTlvEntry, FrameFlags, FutureCostBadgesV1,
    GraphCompleteness, HandshakeAuth, HavoEscapeRecordReq, HavoEscapeRecordResp,
    HavoSampleReportReq, HavoSampleReportResp, HavoSummaryReq, HavoSummaryResp, HavoSurface,
    KIND_CLIENT_HELLO, KIND_READY, KIND_SERVER_HELLO, ObligationKind, OverrideKind,
    ProofObligation, ProtoVersion, Ready, ReviewDecideReq, ReviewDisposition, ReviewProofGetReq,
    ReviewProofGetResp, ReviewProofGetV2Resp, ReviewTier, ReviewUnitSummary, RpcEnvelope,
    ServerHello, SocketPlane, StreamSeqTracker, SurfaceKind, TasteEventKind, TasteEventRecordReq,
    TasteMutateAction, TastePriorListReq, TastePriorMutateReq, decode_cap_ext_v2, decode_ext_tlv,
    decode_frame, encode_cap_ext_v2, encode_ext_tlv, encode_frame, rpc_kind,
};
use srx_store::ReviewUnitProofRow;
use srx_sys::{OsClock, SystemClock};
use srxd::havo::HavoActor;
use srxd::review::{ReviewProofBundleV1, write_review_proof_bundle};
use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonError, DaemonRuntime};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::Notify;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn open_temp_daemon() -> (Arc<DaemonRuntime>, PathBuf, PathBuf) {
    let short_id = &uuid::Uuid::now_v7().simple().to_string()[24..32];
    let dir = std::env::temp_dir().join(format!("srxh-{short_id}"));
    let _ = std::fs::remove_dir_all(&dir);
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(dir.clone(), ws.clone()))
        .unwrap_or_else(|e| panic!("open daemon: {e}"));
    (Arc::new(rt), dir, ws)
}

fn repo_root_hash(ws: &Path) -> [u8; 32] {
    let canon = std::fs::canonicalize(ws).unwrap_or_else(|e| panic!("canon ws: {e}"));
    *blake3::hash(canon.to_string_lossy().as_bytes()).as_bytes()
}

fn seed_review(
    rt: &DaemonRuntime,
    state_dir: &Path,
    review_id: [u8; 16],
    repo_id: &str,
    tier: ReviewTier,
    future_cost: Option<FutureCostBadgesV1>,
    now_ns: i64,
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
            scope_symbol: "src/lib.rs".to_owned(),
            satisfied: true,
            evidence_refs: vec![EvidenceRef {
                kind: EvidenceRefKind::Lane0Mechanical,
                blake3_digest: [0x50; 32],
                producer_tier: 0,
                status: EvidenceRefStatus::Passed,
                counterfactual_diff_digest: None,
            }],
            assumption_summary: "Format only.".to_owned(),
        }],
        claim_proven: "Formatting clean.".to_owned(),
        unverified_assumptions: vec![],
        symbol_cone: vec!["src/lib.rs".to_owned()],
        walkthrough: None,
        future_cost,
    };
    let digest = write_review_proof_bundle(state_dir, &bundle)
        .unwrap_or_else(|e| panic!("write bundle: {e}"));
    let row = ReviewUnitProofRow {
        review_id,
        repo_id: repo_id.to_owned(),
        obligation_kind: ObligationKind::FormatOnly,
        tier,
        trigger_sentence: "Check passed.".to_owned(),
        touches_protected_root: false,
        graph_completeness: GraphCompleteness::Exact,
        assertions_dropped: false,
        proof_bundle_cas_blake3: digest,
        walkthrough_cas_blake3: None,
        policy_epoch: 1,
        disposition: None,
        disposition_reason: None,
        expires_ns: None,
        actor_id: None,
        audit_event_id: None,
        updated_ns: now_ns,
    };
    let k_arc = rt.kernel_store_arc();
    let db = k_arc.lock().unwrap_or_else(|_| panic!("lock kernel"));
    db.upsert_review_unit_proof(&row, None)
        .unwrap_or_else(|e| panic!("upsert proof: {e}"));
    digest
}

fn call_json<Req: serde::Serialize>(
    rt: &DaemonRuntime,
    plane: SocketPlane,
    kind: u16,
    req: &Req,
) -> Result<Vec<u8>, DaemonError> {
    let env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind,
        body_bytes: serde_json::to_vec(req).unwrap_or_else(|e| panic!("encode: {e}")),
        ext_bytes: Vec::new(),
    };
    rt.handle_rpc(plane, &env).map(|(b, _)| b)
}

async fn write_lp_frame(
    writer: &mut (impl AsyncWriteExt + Unpin),
    plane: SocketPlane,
    seq: u64,
    env: &RpcEnvelope,
    is_handshake: bool,
) -> TestResult {
    let raw = encode_frame(plane, FrameFlags::empty(), seq, env, is_handshake)?;
    let len = u32::try_from(raw.len())?;
    writer.write_all(&len.to_le_bytes()).await?;
    writer.write_all(&raw).await?;
    writer.flush().await?;
    Ok(())
}

async fn read_lp_frame_env(
    reader: &mut (impl AsyncReadExt + Unpin),
    is_handshake: bool,
    seq: &mut StreamSeqTracker,
) -> Result<RpcEnvelope, Box<dyn std::error::Error>> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let len = u32::from_le_bytes(len_buf) as usize;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).await?;
    let (_hdr, env) = decode_frame(&buf, is_handshake, seq)?;
    Ok(env)
}

async fn roundtrip_review_proof_over_uds(
    client_sock: &Path,
    review_id: [u8; 16],
    request_havo_cap: bool,
) -> Result<(Vec<String>, Vec<u8>), Box<dyn std::error::Error>> {
    let mut stream = UnixStream::connect(client_sock).await?;
    let (mut reader, mut writer) = stream.split();
    let mut recv_seq = StreamSeqTracker::new();

    let hello = ClientHello {
        min_ver: DAEMON_PROTO_VERSION,
        max_ver: ProtoVersion::CURRENT,
        plane: SocketPlane::Client,
        client_nonce: [0x22; 32],
        client_caps: 0,
        auth: HandshakeAuth::OsPeerCredOnly,
    };
    let hello_ext = if request_havo_cap {
        let cap_val = encode_cap_ext_v2(&[EXT_CAP_HAVO_V1])?;
        encode_ext_tlv(&[ExtTlvEntry {
            tag: EXT_TAG_CAP_EXT_V2,
            flags: 0,
            value: cap_val,
        }])?
    } else {
        Vec::new()
    };
    write_lp_frame(
        &mut writer,
        SocketPlane::Client,
        0,
        &RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: KIND_CLIENT_HELLO,
            body_bytes: postcard::to_allocvec(&hello)?,
            ext_bytes: hello_ext,
        },
        true,
    )
    .await?;

    let sh_env = read_lp_frame_env(&mut reader, true, &mut recv_seq).await?;
    assert_eq!(sh_env.kind, KIND_SERVER_HELLO);
    let sh: ServerHello = postcard::from_bytes(&sh_env.body_bytes)?;
    let echoed_caps = if sh_env.ext_bytes.is_empty() {
        Vec::new()
    } else {
        let entries = decode_ext_tlv(&sh_env.ext_bytes, &[EXT_TAG_CAP_EXT_V2])?;
        match entries.iter().find(|e| e.tag == EXT_TAG_CAP_EXT_V2) {
            Some(entry) => decode_cap_ext_v2(&entry.value)?,
            None => Vec::new(),
        }
    };

    write_lp_frame(
        &mut writer,
        SocketPlane::Client,
        1,
        &RpcEnvelope {
            proto_version: sh.negotiated,
            kind: KIND_READY,
            body_bytes: postcard::to_allocvec(&Ready {
                negotiated: sh.negotiated,
                reconnect_mac: None,
            })?,
            ext_bytes: Vec::new(),
        },
        true,
    )
    .await?;

    write_lp_frame(
        &mut writer,
        SocketPlane::Client,
        2,
        &RpcEnvelope {
            proto_version: sh.negotiated,
            kind: rpc_kind::CMD_REVIEW_PROOF_GET,
            body_bytes: serde_json::to_vec(&ReviewProofGetReq { review_id })?,
            ext_bytes: Vec::new(),
        },
        false,
    )
    .await?;

    let resp_env = read_lp_frame_env(&mut reader, false, &mut recv_seq).await?;
    assert_eq!(resp_env.kind, rpc_kind::CMD_REVIEW_PROOF_GET);
    Ok((echoed_caps, resp_env.body_bytes))
}

#[test]
fn havo_opcodes_deny_worker_plane() -> TestResult {
    let (rt, dir, ws) = open_temp_daemon();
    let rh = repo_root_hash(&ws);
    let cases = [
        (
            rpc_kind::CMD_HAVO_SUMMARY_GET,
            serde_json::to_vec(&HavoSummaryReq {
                repo_id: "sharbh".to_owned(),
                window_days: 30,
            })?,
        ),
        (
            rpc_kind::CMD_HAVO_SAMPLE_REPORT,
            serde_json::to_vec(&HavoSampleReportReq {
                source_event_id: [1; 16],
                task_id: [2; 16],
                change_id: [3; 16],
                session_id: [4; 16],
                review_id: None,
                repo_id: "sharbh".to_owned(),
                surface: HavoSurface::Cli,
                obligation_kind: ObligationKind::FormatOnly,
                tier: ReviewTier::AutoVerified,
                active_review_ms: 100,
                human_wait_ms: 200,
                prompt_interrupts: 0,
                policy_approvals_shown: 0,
                assumptions_overridden: 0,
                override_kind: OverrideKind::None,
                cost_micro_usd: 0,
                verified_outcome_digest: None,
            })?,
        ),
        (
            rpc_kind::CMD_TASTE_PRIOR_LIST,
            serde_json::to_vec(&TastePriorListReq {
                repo_root_hash: rh,
                include_forgotten: false,
                limit: 10,
            })?,
        ),
        (
            rpc_kind::CMD_TASTE_EVENT_RECORD,
            serde_json::to_vec(&TasteEventRecordReq {
                repo_root_hash: rh,
                source_event_id: [5; 16],
                session_id: [6; 16],
                decision_key: "fmt:comma".to_owned(),
                default_value: "always".to_owned(),
                obligation_kind: Some(ObligationKind::FormatOnly),
                ast_category_ref: Some([7; 32]),
                kind: TasteEventKind::Accept,
                expected_reset_epoch: 0,
            })?,
        ),
        (
            rpc_kind::CMD_TASTE_PRIOR_MUTATE,
            serde_json::to_vec(&TastePriorMutateReq {
                repo_root_hash: rh,
                decision_key: None,
                pinned_rule_id: None,
                action: TasteMutateAction::ResetAll,
                expected_reset_epoch: 0,
            })?,
        ),
        (
            rpc_kind::CMD_HAVO_ESCAPE_RECORD,
            serde_json::to_vec(&HavoEscapeRecordReq {
                source_event_id: [8; 16],
                repo_id: "sharbh".to_owned(),
                review_id: [9; 16],
                severity: EscapeSeverity::P0,
                reason: "escape".to_owned(),
                escape_incident_id: "inc-1".to_owned(),
            })?,
        ),
    ];
    for (kind, body) in cases {
        let err = rt.handle_rpc(
            SocketPlane::Worker,
            &RpcEnvelope {
                proto_version: DAEMON_PROTO_VERSION,
                kind,
                body_bytes: body,
                ext_bytes: Vec::new(),
            },
        );
        assert!(
            matches!(err, Err(DaemonError::UnauthorizedPlane(k)) if k == kind),
            "expected UnauthorizedPlane for {kind:#06x}, got {err:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn havo_escape_is_admin_only_idempotent_and_trips_breaker_for_autoverified_only() -> TestResult {
    let (rt, dir, _ws) = open_temp_daemon();
    let now_ns = SystemClock.now_ns();
    let auto_id = *uuid::Uuid::now_v7().as_bytes();
    let std_id = *uuid::Uuid::now_v7().as_bytes();
    seed_review(
        &rt,
        &dir,
        auto_id,
        "sharbh",
        ReviewTier::AutoVerified,
        None,
        now_ns,
    );
    seed_review(
        &rt,
        &dir,
        std_id,
        "sharbh",
        ReviewTier::StandardReview,
        None,
        now_ns,
    );

    let esc_auto = HavoEscapeRecordReq {
        source_event_id: *uuid::Uuid::now_v7().as_bytes(),
        repo_id: "sharbh".to_owned(),
        review_id: auto_id,
        severity: EscapeSeverity::P0,
        reason: "regression".to_owned(),
        escape_incident_id: "inc-auto-1".to_owned(),
    };
    assert!(matches!(
        call_json(
            &rt,
            SocketPlane::Client,
            rpc_kind::CMD_HAVO_ESCAPE_RECORD,
            &esc_auto
        ),
        Err(DaemonError::UnauthorizedPlane(
            rpc_kind::CMD_HAVO_ESCAPE_RECORD
        ))
    ));

    let resp1: HavoEscapeRecordResp = serde_json::from_slice(&call_json(
        &rt,
        SocketPlane::Admin,
        rpc_kind::CMD_HAVO_ESCAPE_RECORD,
        &esc_auto,
    )?)?;
    assert!(!resp1.deduped);
    assert!(resp1.breaker_tripped);

    let resp2: HavoEscapeRecordResp = serde_json::from_slice(&call_json(
        &rt,
        SocketPlane::Admin,
        rpc_kind::CMD_HAVO_ESCAPE_RECORD,
        &esc_auto,
    )?)?;
    assert!(resp2.deduped);
    assert!(!resp2.breaker_tripped);

    let esc_std = HavoEscapeRecordReq {
        source_event_id: *uuid::Uuid::now_v7().as_bytes(),
        repo_id: "sharbh".to_owned(),
        review_id: std_id,
        severity: EscapeSeverity::P1,
        reason: "standard bug".to_owned(),
        escape_incident_id: "inc-std-1".to_owned(),
    };
    let resp_std: HavoEscapeRecordResp = serde_json::from_slice(&call_json(
        &rt,
        SocketPlane::Admin,
        rpc_kind::CMD_HAVO_ESCAPE_RECORD,
        &esc_std,
    )?)?;
    assert!(!resp_std.deduped);
    assert!(!resp_std.breaker_tripped);

    let summary: HavoSummaryResp = serde_json::from_slice(&call_json(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_HAVO_SUMMARY_GET,
        &HavoSummaryReq {
            repo_id: "sharbh".to_owned(),
            window_days: 30,
        },
    )?)?;
    assert_eq!(summary.p0_p1_escapes, 2);
    assert_eq!(summary.median_active_review_ms, None);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn havo_cedar_invariants_and_taint_gates() -> TestResult {
    let (rt, dir, ws) = open_temp_daemon();
    let rh = repo_root_hash(&ws);
    let now_ns = SystemClock.now_ns();
    let clean_sid = *uuid::Uuid::now_v7().as_bytes();
    let tainted_sid = *uuid::Uuid::now_v7().as_bytes();
    {
        let k_arc = rt.kernel_store_arc();
        let db = k_arc.lock().unwrap_or_else(|_| panic!("lock"));
        db.create_chat_session(
            clean_sid,
            None,
            "sharbh",
            "clean",
            "build",
            "SupervisedWave",
            "Tier2OsSandbox",
            "AirgapLocal",
            now_ns,
        )?;
        db.create_chat_session(
            tainted_sid,
            None,
            "sharbh",
            "tainted",
            "build",
            "SupervisedWave",
            "Tier2OsSandbox",
            "AirgapLocal",
            now_ns,
        )?;
    }
    let conn = Connection::open(dir.join("srx-kernel.db"))?;
    conn.execute(
        "UPDATE sessions SET tainted = 1 WHERE session_id = ?1",
        [tainted_sid.as_slice()],
    )?;
    drop(conn);

    let ev_clean = TasteEventRecordReq {
        repo_root_hash: rh,
        source_event_id: *uuid::Uuid::now_v7().as_bytes(),
        session_id: clean_sid,
        decision_key: "fmt:comma".to_owned(),
        default_value: "always".to_owned(),
        obligation_kind: Some(ObligationKind::FormatOnly),
        ast_category_ref: Some([0x33; 32]),
        kind: TasteEventKind::Accept,
        expected_reset_epoch: 0,
    };

    // inv-havo-1: Agent, Worker, Plugin, unverified Peer denied on taste writes.
    for actor in [
        HavoActor {
            principal_type: "Agent".to_owned(),
            principal_id: "a1".to_owned(),
            surface: SurfaceKind::Cli,
            peer_role: String::new(),
            peer_verified: false,
            peer_revoked: false,
            is_readonly_peer: false,
            agent_mode: AgentMode::Build,
        },
        HavoActor {
            principal_type: "Plugin".to_owned(),
            principal_id: "p1".to_owned(),
            surface: SurfaceKind::Cli,
            peer_role: String::new(),
            peer_verified: false,
            peer_revoked: false,
            is_readonly_peer: false,
            agent_mode: AgentMode::Build,
        },
        HavoActor {
            principal_type: "Peer".to_owned(),
            principal_id: "peer-unverified".to_owned(),
            surface: SurfaceKind::Cli,
            peer_role: "Editor".to_owned(),
            peer_verified: false,
            peer_revoked: false,
            is_readonly_peer: false,
            agent_mode: AgentMode::Build,
        },
    ] {
        assert!(matches!(
            rt.handle_taste_event_record_with_actor(SocketPlane::Client, &actor, &ev_clean),
            Err(DaemonError::Policy(_))
        ));
    }

    // inv-havo-2: TvKiosk / KioskViewer / Observer / isReadonlyPeer denied on sample & taste writes.
    let kiosk_actor = HavoActor {
        principal_type: "Peer".to_owned(),
        principal_id: "tv-1".to_owned(),
        surface: SurfaceKind::TvKiosk,
        peer_role: "KioskViewer".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        is_readonly_peer: true,
        agent_mode: AgentMode::Build,
    };
    assert!(matches!(
        rt.handle_taste_event_record_with_actor(SocketPlane::Client, &kiosk_actor, &ev_clean),
        Err(DaemonError::Policy(_))
    ));
    assert!(matches!(
        rt.handle_havo_sample_report_with_actor(
            SocketPlane::Client,
            &kiosk_actor,
            &HavoSampleReportReq {
                source_event_id: *uuid::Uuid::now_v7().as_bytes(),
                task_id: [1; 16],
                change_id: [2; 16],
                session_id: clean_sid,
                review_id: None,
                repo_id: "sharbh".to_owned(),
                surface: HavoSurface::Cli,
                obligation_kind: ObligationKind::FormatOnly,
                tier: ReviewTier::AutoVerified,
                active_review_ms: 100,
                human_wait_ms: 100,
                prompt_interrupts: 0,
                policy_approvals_shown: 0,
                assumptions_overridden: 0,
                override_kind: OverrideKind::None,
                cost_micro_usd: 0,
                verified_outcome_digest: None,
            }
        ),
        Err(DaemonError::Policy(_))
    ));

    // inv-9-plan-explore-readonly: Plan-mode Agent blocks writes (including ReportHavoSample)
    // while permitting reads.
    let plan_agent = HavoActor {
        principal_type: "Agent".to_owned(),
        principal_id: "planner".to_owned(),
        surface: SurfaceKind::Cli,
        peer_role: String::new(),
        peer_verified: false,
        peer_revoked: false,
        is_readonly_peer: false,
        agent_mode: AgentMode::Plan,
    };
    assert!(
        rt.handle_havo_summary_get_with_actor(
            SocketPlane::Client,
            &plan_agent,
            &HavoSummaryReq {
                repo_id: "sharbh".to_owned(),
                window_days: 30,
            }
        )
        .is_ok()
    );
    assert!(matches!(
        rt.handle_havo_sample_report_with_actor(
            SocketPlane::Client,
            &plan_agent,
            &HavoSampleReportReq {
                source_event_id: *uuid::Uuid::now_v7().as_bytes(),
                task_id: [1; 16],
                change_id: [2; 16],
                session_id: clean_sid,
                review_id: None,
                repo_id: "sharbh".to_owned(),
                surface: HavoSurface::Cli,
                obligation_kind: ObligationKind::FormatOnly,
                tier: ReviewTier::AutoVerified,
                active_review_ms: 100,
                human_wait_ms: 100,
                prompt_interrupts: 0,
                policy_approvals_shown: 0,
                assumptions_overridden: 0,
                override_kind: OverrideKind::None,
                cost_micro_usd: 0,
                verified_outcome_digest: None,
            }
        ),
        Err(DaemonError::Policy(_))
    ));
    assert!(matches!(
        rt.handle_taste_event_record_with_actor(SocketPlane::Client, &plan_agent, &ev_clean),
        Err(DaemonError::Policy(_))
    ));

    // Record clean event, then verify tainted session blocks RecordTasteEvent & PinRule
    // while Forget and ResetAll still succeed.
    rt.handle_taste_event_record(SocketPlane::Client, &ev_clean)?;
    let mut ev_tainted = ev_clean;
    ev_tainted.source_event_id = *uuid::Uuid::now_v7().as_bytes();
    ev_tainted.session_id = tainted_sid;
    assert!(matches!(
        rt.handle_taste_event_record(SocketPlane::Client, &ev_tainted),
        Err(DaemonError::Policy(_))
    ));
    let forgot = rt.handle_taste_prior_mutate(
        SocketPlane::Client,
        &TastePriorMutateReq {
            repo_root_hash: rh,
            decision_key: Some("fmt:comma".to_owned()),
            pinned_rule_id: None,
            action: TasteMutateAction::Forget,
            expected_reset_epoch: 0,
        },
    )?;
    assert_eq!(forgot.reset_epoch, 0);
    let reset = rt.handle_taste_prior_mutate(
        SocketPlane::Client,
        &TastePriorMutateReq {
            repo_root_hash: rh,
            decision_key: None,
            pinned_rule_id: None,
            action: TasteMutateAction::ResetAll,
            expected_reset_epoch: 0,
        },
    )?;
    assert_eq!(reset.reset_epoch, 1);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn taste_pin_rule_requires_linked_clean_session_and_writes_taste_md() -> TestResult {
    let (rt, dir, ws) = open_temp_daemon();
    let rh = repo_root_hash(&ws);
    let now_ns = SystemClock.now_ns();
    let pin_req = TastePriorMutateReq {
        repo_root_hash: rh,
        decision_key: Some("fmt:comma".to_owned()),
        pinned_rule_id: Some("rule-1".to_owned()),
        action: TasteMutateAction::PinRule,
        expected_reset_epoch: 0,
    };

    // Fail closed when no persisted linked session exists.
    assert!(matches!(
        rt.handle_taste_prior_mutate(SocketPlane::Client, &pin_req),
        Err(DaemonError::Policy(_))
    ));

    let sid = *uuid::Uuid::now_v7().as_bytes();
    {
        let k_arc = rt.kernel_store_arc();
        let db = k_arc.lock().unwrap_or_else(|_| panic!("lock"));
        db.create_chat_session(
            sid,
            None,
            "sharbh",
            "pin-session",
            "build",
            "SupervisedWave",
            "Tier2OsSandbox",
            "AirgapLocal",
            now_ns,
        )?;
    }
    // Fail closed on empty session_nodes.
    assert!(matches!(
        rt.handle_taste_prior_mutate(SocketPlane::Client, &pin_req),
        Err(DaemonError::Policy(_))
    ));

    rt.handle_taste_event_record(
        SocketPlane::Client,
        &TasteEventRecordReq {
            repo_root_hash: rh,
            source_event_id: *uuid::Uuid::now_v7().as_bytes(),
            session_id: sid,
            decision_key: "fmt:comma".to_owned(),
            default_value: "always".to_owned(),
            obligation_kind: Some(ObligationKind::FormatOnly),
            ast_category_ref: Some([0x44; 32]),
            kind: TasteEventKind::Accept,
            expected_reset_epoch: 0,
        },
    )?;

    // Fail closed when session_nodes contains UntrustedExternal (rank 0).
    let n0 = *uuid::Uuid::now_v7().as_bytes();
    {
        let k_arc = rt.kernel_store_arc();
        let db = k_arc.lock().unwrap_or_else(|_| panic!("lock"));
        db.append_session_node(n0, sid, None, 0, 0, false, [0xAA; 32], now_ns)?;
    }
    assert!(matches!(
        rt.handle_taste_prior_mutate(SocketPlane::Client, &pin_req),
        Err(DaemonError::Policy(_))
    ));

    // Clean session with OperatorSigned node succeeds and writes .srx/taste.md.
    let conn = Connection::open(dir.join("srx-kernel.db"))?;
    conn.execute(
        "UPDATE session_nodes SET trust_rank = 4 WHERE node_id = ?1",
        [n0.as_slice()],
    )?;
    drop(conn);

    rt.handle_taste_prior_mutate(SocketPlane::Client, &pin_req)?;
    let taste_md = std::fs::read_to_string(ws.join(".srx").join("taste.md"))?;
    assert!(taste_md.contains("`fmt:comma`: `always` (pinned)"));

    let listed = rt.handle_taste_prior_list(
        SocketPlane::Client,
        &TastePriorListReq {
            repo_root_hash: rh,
            include_forgotten: false,
            limit: 10,
        },
    )?;
    assert_eq!(listed.items[0].pinned_rule_id.as_deref(), Some("rule-1"));

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[tokio::test]
async fn review_proof_get_negotiates_v1_vs_v2_and_decide_records_web_zero_js_sample() -> TestResult
{
    let (rt, dir, _ws) = open_temp_daemon();
    let now_ns = SystemClock.now_ns();
    let review_id = *uuid::Uuid::now_v7().as_bytes();
    let badges = FutureCostBadgesV1 {
        reverse_fan_out: 7,
        reverse_truncated: false,
        graph_completeness: GraphCompleteness::Partial,
        churn_30d: Some(15),
    };
    let digest = seed_review(
        &rt,
        &dir,
        review_id,
        "sharbh",
        ReviewTier::StandardReview,
        Some(badges.clone()),
        now_ns,
    );

    let client_sock = rt.client_sock.clone();
    let shutdown = Arc::new(Notify::new());
    let server_rt = Arc::clone(&rt);
    let server_shutdown = Arc::clone(&shutdown);
    let server_task = tokio::spawn(async move {
        let _ = srxd::server::serve_daemon(server_rt, server_shutdown).await;
    });
    for _ in 0..50 {
        if client_sock.exists() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    // Without EXT_CAP_HAVO_V1 -> V1 ReviewProofGetResp.
    let (caps_v1, body_v1) =
        roundtrip_review_proof_over_uds(&client_sock, review_id, false).await?;
    assert!(caps_v1.is_empty());
    let v1: ReviewProofGetResp = serde_json::from_slice(&body_v1)?;
    assert_eq!(v1.receipt.review_id, review_id);

    // With EXT_CAP_HAVO_V1 -> ServerHello echoes token and 0x0DD9 returns V2 with future_cost.
    let (caps_v2, body_v2) = roundtrip_review_proof_over_uds(&client_sock, review_id, true).await?;
    assert_eq!(caps_v2, vec![EXT_CAP_HAVO_V1.to_owned()]);
    let v2: ReviewProofGetV2Resp = serde_json::from_slice(&body_v2)?;
    assert_eq!(v2.v1.receipt.review_id, review_id);
    assert_eq!(v2.future_cost, Some(badges));

    // handle_review_decide records a WebZeroJs (surface_measured = 0) sample.
    let decide_req = ReviewDecideReq {
        review_id,
        disposition: ReviewDisposition::FixCode,
        expected_global_epoch: v1.global_epoch,
        expected_repo_epoch: v1.repo_epoch,
        expected_tier: ReviewTier::StandardReview,
        expected_proof_bundle_blake3: digest,
        expected_wave_digest: v1.wave_digest,
    };
    let _ = rt.handle_review_decide(SocketPlane::Client, "operator", &decide_req)?;

    let summary: HavoSummaryResp = serde_json::from_slice(&call_json(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_HAVO_SUMMARY_GET,
        &HavoSummaryReq {
            repo_id: "sharbh".to_owned(),
            window_days: 30,
        },
    )?)?;
    assert_eq!(summary.web_zero_js_count, 1);
    assert_eq!(summary.median_active_review_ms, None);
    assert_eq!(summary.interactive_coverage_ratio, 0.0);

    // Calling handle_havo_sample_report with WebZeroJs stays unmeasured.
    let sample_resp: HavoSampleReportResp = serde_json::from_slice(&call_json(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_HAVO_SAMPLE_REPORT,
        &HavoSampleReportReq {
            source_event_id: *uuid::Uuid::now_v7().as_bytes(),
            task_id: [1; 16],
            change_id: [2; 16],
            session_id: [3; 16],
            review_id: Some(review_id),
            repo_id: "sharbh".to_owned(),
            surface: HavoSurface::WebZeroJs,
            obligation_kind: ObligationKind::FormatOnly,
            tier: ReviewTier::AutoVerified,
            active_review_ms: 9_999,
            human_wait_ms: 9_999,
            prompt_interrupts: 5,
            policy_approvals_shown: 0,
            assumptions_overridden: 0,
            override_kind: OverrideKind::None,
            cost_micro_usd: 0,
            verified_outcome_digest: None,
        },
    )?)?;
    assert!(!sample_resp.deduped);

    shutdown.notify_waiters();
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), server_task).await;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn havo_hardening_rejects_zero_hashes_unsafe_ids_and_hardlinked_taste_md() -> TestResult {
    let (rt, dir, ws) = open_temp_daemon();
    let rh = repo_root_hash(&ws);
    let now_ns = SystemClock.now_ns();
    let sid = *uuid::Uuid::now_v7().as_bytes();
    let n0 = *uuid::Uuid::now_v7().as_bytes();
    {
        let k_arc = rt.kernel_store_arc();
        let db = k_arc.lock().unwrap_or_else(|_| panic!("lock"));
        db.create_chat_session(
            sid,
            None,
            "sharbh",
            "harden-session",
            "build",
            "SupervisedWave",
            "Tier2OsSandbox",
            "AirgapLocal",
            now_ns,
        )?;
        db.append_session_node(n0, sid, None, 0, 4, false, [0xBB; 32], now_ns)?;
    }

    // All-zero repo_root_hash rejected across list/record/mutate.
    assert!(matches!(
        rt.handle_taste_prior_list(
            SocketPlane::Client,
            &TastePriorListReq {
                repo_root_hash: [0u8; 32],
                include_forgotten: false,
                limit: 10,
            }
        ),
        Err(DaemonError::BadRequest(_))
    ));
    assert!(matches!(
        rt.handle_taste_event_record(
            SocketPlane::Client,
            &TasteEventRecordReq {
                repo_root_hash: [0u8; 32],
                source_event_id: *uuid::Uuid::now_v7().as_bytes(),
                session_id: sid,
                decision_key: "fmt:comma".to_owned(),
                default_value: "always".to_owned(),
                obligation_kind: Some(ObligationKind::FormatOnly),
                ast_category_ref: Some([0x44; 32]),
                kind: TasteEventKind::Accept,
                expected_reset_epoch: 0,
            }
        ),
        Err(DaemonError::BadRequest(_))
    ));
    assert!(matches!(
        rt.handle_taste_prior_mutate(
            SocketPlane::Client,
            &TastePriorMutateReq {
                repo_root_hash: [0u8; 32],
                decision_key: Some("fmt:comma".to_owned()),
                pinned_rule_id: Some("rule-1".to_owned()),
                action: TasteMutateAction::PinRule,
                expected_reset_epoch: 0,
            }
        ),
        Err(DaemonError::BadRequest(_))
    ));

    // All-zero ast_category_ref must NOT classify as Reversible.
    rt.handle_taste_event_record(
        SocketPlane::Client,
        &TasteEventRecordReq {
            repo_root_hash: rh,
            source_event_id: *uuid::Uuid::now_v7().as_bytes(),
            session_id: sid,
            decision_key: "fmt:zero-ref".to_owned(),
            default_value: "never".to_owned(),
            obligation_kind: Some(ObligationKind::FormatOnly),
            ast_category_ref: Some([0u8; 32]),
            kind: TasteEventKind::Accept,
            expected_reset_epoch: 0,
        },
    )?;
    let priors = rt.handle_taste_prior_list(
        SocketPlane::Client,
        &TastePriorListReq {
            repo_root_hash: rh,
            include_forgotten: false,
            limit: 16,
        },
    )?;
    let zero_ref_prior = priors
        .items
        .iter()
        .find(|p| p.decision_key == "fmt:zero-ref")
        .ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "missing fmt:zero-ref prior")
        })?;
    assert_eq!(
        zero_ref_prior.reversibility,
        srx_proto::Reversibility::HardToReverse
    );

    // Unsafe repo_id, pinned_rule_id, and escape reason rejected.
    for bad_repo in [" sharbh", "repo/../evil", "repo\\evil", "bad\u{202E}repo"] {
        assert!(matches!(
            rt.handle_havo_summary_get(
                SocketPlane::Client,
                &HavoSummaryReq {
                    repo_id: bad_repo.to_owned(),
                    window_days: 7,
                }
            ),
            Err(DaemonError::BadRequest(_))
        ));
    }
    assert!(matches!(
        rt.handle_taste_prior_mutate(
            SocketPlane::Client,
            &TastePriorMutateReq {
                repo_root_hash: rh,
                decision_key: Some("fmt:ok".to_owned()),
                pinned_rule_id: Some("bad\u{202E}rule".to_owned()),
                action: TasteMutateAction::PinRule,
                expected_reset_epoch: 0,
            }
        ),
        Err(DaemonError::BadRequest(_))
    ));
    assert!(matches!(
        rt.handle_havo_escape_record(
            SocketPlane::Admin,
            &HavoEscapeRecordReq {
                source_event_id: *uuid::Uuid::now_v7().as_bytes(),
                review_id: [0x11; 16],
                repo_id: "sharbh".to_owned(),
                severity: EscapeSeverity::P1,
                reason: "bad\x1b[31mreason".to_owned(),
                escape_incident_id: "inc-harden".to_owned(),
            }
        ),
        Err(DaemonError::BadRequest(_))
    ));

    #[cfg(unix)]
    {
        rt.handle_taste_event_record(
            SocketPlane::Client,
            &TasteEventRecordReq {
                repo_root_hash: rh,
                source_event_id: *uuid::Uuid::now_v7().as_bytes(),
                session_id: sid,
                decision_key: "fmt:hardlink".to_owned(),
                default_value: "always".to_owned(),
                obligation_kind: Some(ObligationKind::FormatOnly),
                ast_category_ref: Some([0x55; 32]),
                kind: TasteEventKind::Accept,
                expected_reset_epoch: 0,
            },
        )?;
        let srx_dir = ws.join(".srx");
        std::fs::create_dir_all(&srx_dir)?;
        let taste_path = srx_dir.join("taste.md");
        let decoy_path = ws.join("decoy.md");
        std::fs::write(&decoy_path, "decoy\n")?;
        std::fs::hard_link(&decoy_path, &taste_path)?;
        let res = rt.handle_taste_prior_mutate(
            SocketPlane::Client,
            &TastePriorMutateReq {
                repo_root_hash: rh,
                decision_key: Some("fmt:hardlink".to_owned()),
                pinned_rule_id: Some("rule-hl".to_owned()),
                action: TasteMutateAction::PinRule,
                expected_reset_epoch: 0,
            },
        );
        assert!(matches!(res, Err(DaemonError::Policy(_))));
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
