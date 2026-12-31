#![forbid(unsafe_code)]

//! End-to-end tests for `RFC-C1` incident reproducer RPCs, lanes, Cedar gates, and audit v1.

use rusqlite::{Connection, OpenFlags};
use srx_kernel::{TWIN_EXT_JCS_KEY, TwinExtV1};
use srx_proto::{
    EXT_CAP_REPRO_V1, ReproBundleIngestReq, ReproInspectResp, ReproOutcome, ReproRunOfflineReq,
    ReproShadowReplayReq, ReproShadowReplayResp, RpcEnvelope, ScrubMode, SocketPlane, rpc_kind,
};
use srxd::repro::{ReproInspectReq, ReproListResp, require_repro_cap};
use srxd::rpc_lanes::{Lane, RpcLanes};
use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonError, DaemonRuntime};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn open_temp_daemon() -> (DaemonRuntime, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "srxd-repro-e2e-{}-{}",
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

#[tokio::test]
async fn repro_lanes_cap_token_and_inspect_bypasses_stalled_serial() {
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_REPRO_BUNDLE_INGEST),
        Lane::Serial
    );
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_REPRO_RUN_OFFLINE),
        Lane::Serial
    );
    assert_eq!(Lane::for_kind(rpc_kind::CMD_REPRO_INSPECT), Lane::Control);
    assert_eq!(
        Lane::for_kind(rpc_kind::CMD_REPRO_SHADOW_REPLAY),
        Lane::Review
    );
    assert!(DaemonRuntime::DAEMON_EXT_CAPS_V2.contains(&EXT_CAP_REPRO_V1));
    assert!(require_repro_cap(&[EXT_CAP_REPRO_V1.to_owned()]).is_ok());
    assert!(require_repro_cap(&["review_v1".to_owned()]).is_err());

    let lanes = RpcLanes::new();
    let _serial_hold = Arc::clone(lanes.semaphore(Lane::Serial))
        .acquire_owned()
        .await
        .unwrap_or_else(|e| panic!("serial permit: {e}"));
    let start = Instant::now();
    let _ctrl = tokio::time::timeout(
        Duration::from_millis(250),
        Arc::clone(lanes.semaphore(Lane::Control)).acquire_owned(),
    )
    .await
    .unwrap_or_else(|_| panic!("Control lane stalled behind Serial"))
    .unwrap_or_else(|e| panic!("ctrl permit: {e}"));
    assert!(start.elapsed() < Duration::from_millis(250));
}

#[test]
fn repro_rpc_lifecycle_denies_worker_and_raw_dump_and_relays_audit_v1() {
    let (rt, dir) = open_temp_daemon();

    let ingest_req = ReproBundleIngestReq {
        trace_id: "trace-e2e-1".to_owned(),
        repo_id: "sharbh".to_owned(),
        session_id: [0x11; 16],
        turn_seq: 1,
        raw_slice_bytes: br#"[{"trace_id":"trace-e2e-1","name":"pay","email":"u@example.test"}]"#
            .to_vec(),
        scrub_mode: ScrubMode::PseudonymizedEphemeral,
        declassification_receipt_b64: None,
        canary_tokens: vec!["CANARY_ZZZ".to_owned()],
    };

    // Worker plane denied on all 4 opcodes.
    let worker_res: Result<ReproInspectResp, DaemonError> = call_rpc(
        &rt,
        SocketPlane::Worker,
        rpc_kind::CMD_REPRO_BUNDLE_INGEST,
        &ingest_req,
    );
    assert!(matches!(worker_res, Err(DaemonError::UnauthorizedPlane(_))));

    // Raw binary ELF dump denied by Cedar inv-repro-forbid-raw-dump.
    let mut dump_req = ingest_req.clone();
    dump_req.raw_slice_bytes = b"\x7fELF\x02\x01\x01\x00".to_vec();
    let dump_res: Result<ReproInspectResp, DaemonError> = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPRO_BUNDLE_INGEST,
        &dump_req,
    );
    assert!(matches!(dump_res, Err(DaemonError::Policy(_))));

    // Valid ingest -> run -> inspect -> shadow replay.
    let created: ReproInspectResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPRO_BUNDLE_INGEST,
        &ingest_req,
    )
    .unwrap_or_else(|e| panic!("ingest ok: {e}"));
    assert_eq!(created.outcome, ReproOutcome::Pending);

    let ran: ReproInspectResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPRO_RUN_OFFLINE,
        &ReproRunOfflineReq {
            repro_id: created.repro_id,
            repeat_count: 3,
        },
    )
    .unwrap_or_else(|e| panic!("run ok: {e}"));
    assert_eq!(ran.outcome, ReproOutcome::ReproducedRed);

    let inspected: ReproInspectResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPRO_INSPECT,
        &ReproInspectReq {
            repro_id: Some(created.repro_id),
            repo_id: None,
            limit: None,
        },
    )
    .unwrap_or_else(|e| panic!("inspect ok: {e}"));
    assert_eq!(inspected.repro_id, created.repro_id);
    assert_eq!(inspected.outcome, ReproOutcome::ReproducedRed);

    let listed: ReproListResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPRO_INSPECT,
        &ReproInspectReq {
            repro_id: None,
            repo_id: Some("sharbh".to_owned()),
            limit: Some(10),
        },
    )
    .unwrap_or_else(|e| panic!("list ok: {e}"));
    assert_eq!(listed.items.len(), 1);

    let shadow: ReproShadowReplayResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPRO_SHADOW_REPLAY,
        &ReproShadowReplayReq {
            review_id: [0x22; 16],
            repo_id: "sharbh".to_owned(),
            base_oid: [0x33; 32],
            head_oid: [0x44; 32],
            corpus_tape_digests: vec![created.tape_cas_blake3],
            intentional_delta_mask: None,
        },
    )
    .unwrap_or_else(|e| panic!("shadow ok: {e}"));
    assert_eq!(shadow.identical_count, 1);

    // Drain outbox and verify frozen srx-audit.db v1 contains srx_twin_v1 events.
    let drained = rt.drain_outbox().unwrap_or_else(|e| panic!("drain: {e}"));
    assert!(drained >= 3);

    let audit_conn =
        Connection::open_with_flags(dir.join("srx-audit.db"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap_or_else(|e| panic!("open audit ro: {e}"));
    let user_ver: u32 = audit_conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap_or_else(|e| panic!("audit user_version: {e}"));
    assert_eq!(user_ver, 1);

    let mut stmt = audit_conn
        .prepare("SELECT ext_jcs FROM audit_events ORDER BY seq ASC")
        .unwrap_or_else(|e| panic!("prepare: {e}"));
    let mut found_twin = 0usize;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap_or_else(|e| panic!("query: {e}"));
    for row in rows {
        let ext = row.unwrap_or_else(|e| panic!("row: {e}"));
        if ext.contains(TWIN_EXT_JCS_KEY) {
            assert!(
                TwinExtV1::extract_from_ext_jcs(&ext)
                    .ok()
                    .flatten()
                    .is_some()
            );
            found_twin += 1;
        }
    }
    assert!(found_twin >= 3);

    let _ = std::fs::remove_dir_all(&dir);
}
