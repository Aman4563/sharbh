#![cfg(feature = "collab-live")]
//! Integration tests for clean-room `srx-collab-worker` (`collab-live`, `FF-105`, `FF-163`).

use ed25519_dalek::SigningKey;
use srx_collab::worker::{
    CollabLiveEngine, CollabPeerOrigin, MAX_WORKER_SNAPSHOT_BYTES, SignedDeltaEnvelope,
    authorize_local_exec, filter_ice_candidates, sign_delta_frame,
};
use srx_collab::{
    CollabError, CollabSurfaceKind, CrdtDeltaFrame, CrdtOp, PeerCursorState, PeerIdentity,
};
use srx_policy::ActorPrincipal;
use srx_proto::EgressTier;
use std::process::Command;
use std::time::{Duration, Instant};

fn peer_from_key(sk: &SigningKey, label: &str) -> PeerIdentity {
    PeerIdentity {
        node_id: sk.verifying_key().to_bytes(),
        device_label: label.to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    }
}

#[test]
fn signed_crdt_deltas_converge_and_reject_tamper_or_oversized() -> Result<(), CollabError> {
    let sk_a = SigningKey::from_bytes(&[0x11; 32]);
    let sk_b = SigningKey::from_bytes(&[0x22; 32]);
    let id_a = peer_from_key(&sk_a, "alice");
    let id_b = peer_from_key(&sk_b, "bob");

    let mut eng_a = CollabLiveEngine::new(id_a.node_id, EgressTier::InternetRelay);
    let mut eng_b = CollabLiveEngine::new(id_b.node_id, EgressTier::InternetRelay);
    eng_a.register_peer(id_a.clone());
    eng_a.register_peer(id_b.clone());
    eng_b.register_peer(id_a.clone());
    eng_b.register_peer(id_b.clone());

    let frame_a = CrdtDeltaFrame {
        version: 1,
        declared_uncompressed_bytes: 128,
        ops: vec![CrdtOp {
            op_id: [0xA1; 32],
            lamport: 1,
            peer_id: id_a.node_id,
            key: "doc.line1".to_owned(),
            value: Some("fn alpha() {}".to_owned()),
            inverse_of: None,
            deleted: false,
        }],
    };
    let frame_b = CrdtDeltaFrame {
        version: 1,
        declared_uncompressed_bytes: 128,
        ops: vec![CrdtOp {
            op_id: [0xB1; 32],
            lamport: 2,
            peer_id: id_b.node_id,
            key: "doc.line2".to_owned(),
            value: Some("fn beta() {}".to_owned()),
            inverse_of: None,
            deleted: false,
        }],
    };

    let env_a = sign_delta_frame("thread:main", &frame_a, &sk_a)?;
    let env_b = sign_delta_frame("thread:main", &frame_b, &sk_b)?;

    // Merge in opposite orders across peers.
    eng_a.verify_and_merge_delta(&env_a)?;
    eng_a.verify_and_merge_delta(&env_b)?;
    eng_b.verify_and_merge_delta(&env_b)?;
    eng_b.verify_and_merge_delta(&env_a)?;

    assert_eq!(
        eng_a.crdt.snapshot_map("thread:main")?,
        eng_b.crdt.snapshot_map("thread:main")?
    );
    assert_eq!(
        eng_a.export_bounded_snapshot("thread:main")?,
        eng_b.export_bounded_snapshot("thread:main")?
    );

    // Tampered signature rejected.
    let mut tampered = env_a.clone();
    tampered.signature[0] ^= 0xff;
    assert!(matches!(
        eng_b.verify_and_merge_delta(&tampered),
        Err(CollabError::SignatureInvalid { .. })
    ));

    // Oversized snapshot (> 8 MiB) rejected before signature verification.
    let oversized = SignedDeltaEnvelope {
        doc_id: "thread:main".to_owned(),
        author_pubkey: id_a.node_id,
        frame_bytes: vec![0u8; MAX_WORKER_SNAPSHOT_BYTES + 1],
        signature: vec![0u8; 64],
    };
    assert!(matches!(
        eng_b.verify_and_merge_delta(&oversized),
        Err(CollabError::CrdtRssBudgetExceeded { .. })
    ));
    Ok(())
}

#[test]
fn enforces_follow_cycles_airgap_ice_ssrf_and_remote_peer_denial() -> Result<(), CollabError> {
    let a = [1u8; 32];
    let b = [2u8; 32];
    let c = [3u8; 32];
    let mut engine = CollabLiveEngine::new(a, EgressTier::AirgapLocal);

    // Follow cycle rejection (B -> C -> A).
    engine.follow.set_peer_follow(b, Some(c));
    engine.follow.set_peer_follow(c, Some(a));
    assert!(engine.follow.start_following(b).is_err());
    engine.follow.set_peer_follow(c, None);
    engine.follow.start_following(b)?;
    engine.follow.update_cursor(PeerCursorState {
        node_id: b,
        device_label: "bob".to_owned(),
        doc_id: "src/lib.rs".to_owned(),
        line: 9,
        col: 2,
        selection_end: None,
        updated_lamport: 3,
    })?;
    assert_eq!(engine.follow.synced_viewport(), Some(("src/lib.rs", 9, 2)));

    // AirgapLocal hard-blocks join.
    assert!(matches!(
        engine.join_room(
            "r1",
            Some("https://relay.example.org/p2p"),
            EgressTier::AirgapLocal
        ),
        Err(CollabError::RelayDeniedByEgress { .. })
    ));

    // Cloud hosts and SSRF relays refused.
    for bad in [
        "https://collab.zed.dev/ws",
        "https://delta.dev/thread",
        "wss://sub.zed.industries/api",
        "https://169.254.169.254/latest/meta-data",
        "https://127.0.0.1:8443/relay",
        "https://[::ffff:127.0.0.1]/relay",
    ] {
        assert!(
            engine
                .join_room("r1", Some(bad), EgressTier::InternetRelay)
                .is_err(),
            "expected refusal for {bad}"
        );
    }

    // Valid self-hosted HTTPS relay succeeds.
    engine.join_room(
        "r1",
        Some("https://relay.example.org/p2p"),
        EgressTier::InternetRelay,
    )?;

    // ICE candidate suppression.
    let cands = vec![
        "candidate:1 1 UDP 2130706431 192.168.1.4 51000 typ host".to_owned(),
        "candidate:2 1 UDP 2130706431 10.0.0.2 51001 typ srflx".to_owned(),
        "candidate:3 1 UDP 1694498815 198.51.100.12 3478 typ relay".to_owned(),
    ];
    assert!(filter_ice_candidates(EgressTier::AirgapLocal, &cands).is_empty());
    let filtered = filter_ice_candidates(EgressTier::InternetRelay, &cands);
    assert_eq!(filtered.len(), 1);
    assert!(filtered[0].contains("198.51.100.12"));

    // RemotePeer denied local privileged execution.
    assert!(authorize_local_exec(CollabPeerOrigin::RemotePeer).is_err());
    assert!(
        authorize_local_exec(CollabPeerOrigin::Local(ActorPrincipal::HumanExplicitCli)).is_ok()
    );
    Ok(())
}

#[test]
fn binary_exits_after_idle_ttl_and_refuses_zed_cloud() {
    let bin = env!("CARGO_BIN_EXE_srx-collab-worker");

    let cloud = Command::new(bin)
        .args([
            "--egress",
            "internet-relay",
            "--relay-url",
            "https://collab.zed.dev/ws",
            "--idle-timeout-s",
            "1",
        ])
        .output();
    let cloud_out = match cloud {
        Ok(o) => o,
        Err(e) => panic!("failed to spawn srx-collab-worker: {e}"),
    };
    assert!(!cloud_out.status.success());

    let start = Instant::now();
    let ok = Command::new(bin)
        .args([
            "--egress",
            "internet-relay",
            "--relay-url",
            "https://relay.example.org/p2p",
            "--room-id",
            "pair-ttl",
            "--idle-timeout-s",
            "1",
        ])
        .output();
    let ok_out = match ok {
        Ok(o) => o,
        Err(e) => panic!("failed to spawn srx-collab-worker: {e}"),
    };
    assert!(ok_out.status.success());
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn worker_rejects_weak_ed25519_key_keeps_join_room_atomic_and_blocks_unicode_tags()
-> Result<(), String> {
    // 1. Weak small-order Ed25519 identity point must fail even when registered.
    let weak_pk: [u8; 32] = [
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ];
    let mut engine = CollabLiveEngine::new([9u8; 32], EgressTier::LanVpnMesh);
    engine.register_peer(PeerIdentity {
        node_id: weak_pk,
        device_label: "weak-peer".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    });
    let env = SignedDeltaEnvelope {
        doc_id: "doc-weak".to_owned(),
        author_pubkey: weak_pk,
        frame_bytes: b"{}".to_vec(),
        signature: vec![0u8; 64],
    };
    assert!(engine.verify_and_merge_delta(&env).is_err());

    // 2. join_room is atomic on invalid room_id and clears relay_url when re-joined with None.
    engine
        .join_room(
            "valid-room",
            Some("https://relay.example.org/r1"),
            EgressTier::InternetRelay,
        )
        .map_err(|e| format!("initial join failed: {e}"))?;
    assert_eq!(engine.relay_url(), Some("https://relay.example.org/r1"));
    assert!(
        engine
            .join_room(
                "",
                Some("https://relay.example.org/r2"),
                EgressTier::InternetRelay,
            )
            .is_err()
    );
    assert_eq!(engine.relay_url(), Some("https://relay.example.org/r1"));
    engine
        .join_room("valid-room-2", None, EgressTier::LanVpnMesh)
        .map_err(|e| format!("second join failed: {e}"))?;
    assert_eq!(engine.relay_url(), None);

    // 3. filter_ice_candidates drops IPv4 multicast, IPv6 multicast, and IPv4-compatible IPv6.
    let kept = filter_ice_candidates(
        EgressTier::InternetRelay,
        &[
            "candidate:1 1 UDP 2130706431 224.0.0.1 9000 typ host".to_owned(),
            "candidate:2 1 UDP 2130706431 ff02::1 9000 typ host".to_owned(),
            "candidate:3 1 UDP 2130706431 ::127.0.0.1 9000 typ host".to_owned(),
            "candidate:4 1 UDP 2130706431 198.51.100.10 3478 typ srflx".to_owned(),
        ],
    );
    assert_eq!(
        kept,
        vec!["candidate:4 1 UDP 2130706431 198.51.100.10 3478 typ srflx".to_owned()]
    );

    // 4. Binary rejects Unicode Tag characters in --room-id with exit code 2, handles --help
    // normally, and does not short-circuit when --help is passed as a flag value.
    let bin = env!("CARGO_BIN_EXE_srx-collab-worker");
    let tag_out = Command::new(bin)
        .args([
            "--egress",
            "internet-relay",
            "--room-id",
            "room\u{E0041}",
            "--idle-timeout-s",
            "1",
        ])
        .output()
        .map_err(|e| format!("spawn srx-collab-worker: {e}"))?;
    assert_eq!(tag_out.status.code(), Some(2));

    let help_out = Command::new(bin)
        .arg("--help")
        .output()
        .map_err(|e| format!("spawn srx-collab-worker --help: {e}"))?;
    assert!(help_out.status.success());

    let val_help_out = Command::new(bin)
        .args([
            "--egress",
            "internet-relay",
            "--room-id",
            "--help",
            "--idle-timeout-s",
            "1",
        ])
        .output()
        .map_err(|e| format!("spawn srx-collab-worker --room-id --help: {e}"))?;
    let val_help_stdout = String::from_utf8_lossy(&val_help_out.stdout);
    assert!(
        !val_help_stdout.contains("Usage:"),
        "expected --help as --room-id value not to trigger help output: {val_help_stdout}"
    );
    Ok(())
}

fn send_test_worker_frame<W: std::io::Write, T: serde::Serialize>(
    writer: &mut W,
    seq: &mut u64,
    kind: u16,
    val: &T,
) -> Result<(), String> {
    let body = serde_json::to_vec(val).map_err(|e| format!("encode req: {e}"))?;
    let env = srx_proto::RpcEnvelope {
        proto_version: srx_proto::ProtoVersion::CURRENT,
        kind,
        ext_bytes: Vec::new(),
        body_bytes: body,
    };
    let wire = srx_proto::encode_worker_frame(srx_proto::FrameFlags::empty(), *seq, &env)
        .map_err(|e| format!("encode frame: {e}"))?;
    *seq = seq.saturating_add(1);
    writer
        .write_all(&wire)
        .and_then(|()| writer.flush())
        .map_err(|e| format!("write frame: {e}"))
}

fn recv_test_worker_frame<R: std::io::Read>(
    reader: &mut R,
    tracker: &mut srx_proto::StreamSeqTracker,
) -> Result<srx_proto::RpcEnvelope, String> {
    let mut hdr_buf = [0u8; srx_proto::FRAME_HEADER_LEN];
    reader
        .read_exact(&mut hdr_buf)
        .map_err(|e| format!("read header: {e}"))?;
    let hdr = srx_proto::decode_worker_frame_header(&hdr_buf)
        .map_err(|e| format!("decode header: {e}"))?;
    let mut full = vec![0u8; srx_proto::FRAME_HEADER_LEN + hdr.payload_len as usize];
    full[..srx_proto::FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
    if hdr.payload_len > 0 {
        reader
            .read_exact(&mut full[srx_proto::FRAME_HEADER_LEN..])
            .map_err(|e| format!("read body: {e}"))?;
    }
    let (_h, env) =
        srx_proto::decode_worker_frame(&full, tracker).map_err(|e| format!("decode frame: {e}"))?;
    Ok(env)
}

#[test]
fn collab_worker_stdio_ipc_handles_follow_voice_cursors_and_clean_leave() -> Result<(), String> {
    use srx_proto::rpc_kind::{
        CMD_COLLAB_FOLLOW, CMD_COLLAB_JOIN, CMD_COLLAB_LEAVE, CMD_COLLAB_PEER_CURSORS,
        CMD_COLLAB_VOICE_STATE, CMD_COLLAB_WORKER_CURSOR_UPSERT, CMD_COLLAB_WORKER_ERROR,
        CMD_COLLAB_WORKER_PEER_FOLLOW,
    };
    use srx_proto::{
        CollabFollowReq, CollabFollowResp, CollabJoinResp, CollabLeaveReq, CollabLeaveResp,
        CollabPeerCursorDto, CollabPeerCursorsReq, CollabPeerCursorsResp, CollabVoiceStateReq,
        CollabVoiceStateResp, CollabWorkerAck, CollabWorkerPeerFollowReq, StreamSeqTracker,
    };
    use std::process::Stdio;

    let local = [0x11u8; 32];
    let b = [0x22u8; 32];
    let c = [0x33u8; 32];
    let bin = env!("CARGO_BIN_EXE_srx-collab-worker");
    let mut child = Command::new(bin)
        .args([
            "--egress",
            "internet-relay",
            "--relay-url",
            "https://relay.example.org/p2p",
            "--room-id",
            "ipc-room",
            "--idle-timeout-s",
            "30",
            "--stdio-ipc",
            "--local-node-id",
            &"11".repeat(32),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn worker: {e}"))?;

    let mut stdin = child.stdin.take().ok_or("missing stdin")?;
    let mut stdout = child.stdout.take().ok_or("missing stdout")?;
    let mut tx_seq = 0u64;
    let mut rx = StreamSeqTracker::new();

    let ready_env = recv_test_worker_frame(&mut stdout, &mut rx)?;
    assert_eq!(ready_env.kind, CMD_COLLAB_JOIN);
    let ready: CollabJoinResp =
        serde_json::from_slice(&ready_env.body_bytes).map_err(|e| format!("decode ready: {e}"))?;
    assert!(ready.joined && ready.room_id == "ipc-room");

    // Seed cycle B -> C -> local and confirm CMD_COLLAB_FOLLOW rejects cycle.
    for (f, t) in [(b, Some(c)), (c, Some(local))] {
        send_test_worker_frame(
            &mut stdin,
            &mut tx_seq,
            CMD_COLLAB_WORKER_PEER_FOLLOW,
            &CollabWorkerPeerFollowReq {
                follower_node_id: f,
                target_node_id: t,
            },
        )?;
        let env = recv_test_worker_frame(&mut stdout, &mut rx)?;
        assert_eq!(env.kind, CMD_COLLAB_WORKER_PEER_FOLLOW);
        let ack: CollabWorkerAck =
            serde_json::from_slice(&env.body_bytes).map_err(|e| format!("decode ack: {e}"))?;
        assert!(ack.ok);
    }

    send_test_worker_frame(
        &mut stdin,
        &mut tx_seq,
        CMD_COLLAB_FOLLOW,
        &CollabFollowReq {
            target_node_id: Some(b),
        },
    )?;
    let cyc_env = recv_test_worker_frame(&mut stdout, &mut rx)?;
    assert_eq!(cyc_env.kind, CMD_COLLAB_WORKER_ERROR);

    send_test_worker_frame(
        &mut stdin,
        &mut tx_seq,
        CMD_COLLAB_WORKER_PEER_FOLLOW,
        &CollabWorkerPeerFollowReq {
            follower_node_id: c,
            target_node_id: None,
        },
    )?;
    let _ = recv_test_worker_frame(&mut stdout, &mut rx)?;

    send_test_worker_frame(
        &mut stdin,
        &mut tx_seq,
        CMD_COLLAB_FOLLOW,
        &CollabFollowReq {
            target_node_id: Some(b),
        },
    )?;
    let ok_follow = recv_test_worker_frame(&mut stdout, &mut rx)?;
    assert_eq!(ok_follow.kind, CMD_COLLAB_FOLLOW);
    let follow_resp: CollabFollowResp =
        serde_json::from_slice(&ok_follow.body_bytes).map_err(|e| format!("decode follow: {e}"))?;
    assert_eq!(follow_resp.following_node_id, Some(b));

    // Deafen implies mute on the real AudioCallRoom participant.
    send_test_worker_frame(
        &mut stdin,
        &mut tx_seq,
        CMD_COLLAB_VOICE_STATE,
        &CollabVoiceStateReq {
            room_id: "ipc-room".to_owned(),
            muted: false,
            deafened: true,
        },
    )?;
    let v_env = recv_test_worker_frame(&mut stdout, &mut rx)?;
    assert_eq!(v_env.kind, CMD_COLLAB_VOICE_STATE);
    let v_resp: CollabVoiceStateResp =
        serde_json::from_slice(&v_env.body_bytes).map_err(|e| format!("decode voice: {e}"))?;
    assert!(v_resp.deafened && v_resp.muted);

    // Upsert cursor and query back.
    send_test_worker_frame(
        &mut stdin,
        &mut tx_seq,
        CMD_COLLAB_WORKER_CURSOR_UPSERT,
        &CollabPeerCursorDto {
            node_id: b,
            device_label: "bob".to_owned(),
            doc_id: "src/lib.rs".to_owned(),
            line: 14,
            col: 3,
            updated_lamport: 7,
        },
    )?;
    let c_ack_env = recv_test_worker_frame(&mut stdout, &mut rx)?;
    assert_eq!(c_ack_env.kind, CMD_COLLAB_WORKER_CURSOR_UPSERT);
    let c_ack: CollabWorkerAck =
        serde_json::from_slice(&c_ack_env.body_bytes).map_err(|e| format!("decode c_ack: {e}"))?;
    assert!(c_ack.ok);

    send_test_worker_frame(
        &mut stdin,
        &mut tx_seq,
        CMD_COLLAB_PEER_CURSORS,
        &CollabPeerCursorsReq {
            room_id: "ipc-room".to_owned(),
            doc_id: Some("src/lib.rs".to_owned()),
        },
    )?;
    let curs_env = recv_test_worker_frame(&mut stdout, &mut rx)?;
    assert_eq!(curs_env.kind, CMD_COLLAB_PEER_CURSORS);
    let curs: CollabPeerCursorsResp =
        serde_json::from_slice(&curs_env.body_bytes).map_err(|e| format!("decode cursors: {e}"))?;
    assert_eq!(curs.cursors.len(), 1);
    assert_eq!(curs.cursors[0].line, 14);
    assert_eq!(curs.cursors[0].col, 3);

    // Clean leave exits 0.
    send_test_worker_frame(
        &mut stdin,
        &mut tx_seq,
        CMD_COLLAB_LEAVE,
        &CollabLeaveReq {
            room_id: "ipc-room".to_owned(),
        },
    )?;
    let leave_env = recv_test_worker_frame(&mut stdout, &mut rx)?;
    assert_eq!(leave_env.kind, CMD_COLLAB_LEAVE);
    let leave: CollabLeaveResp =
        serde_json::from_slice(&leave_env.body_bytes).map_err(|e| format!("decode leave: {e}"))?;
    assert!(leave.left && leave.idle_reap_started);
    drop(stdin);
    let status = child.wait().map_err(|e| format!("wait worker: {e}"))?;
    assert!(status.success(), "expected exit 0, got {status}");
    Ok(())
}

#[tokio::test]
async fn collab_iroh_two_peers_exchange_authenticated_frames_and_reject_spoof() -> Result<(), String>
{
    use srx_collab::worker::{CollabIrohNode, CollabWireFrame};
    use std::sync::{Arc, Mutex};

    let sk_a = SigningKey::from_bytes(&[0x41; 32]);
    let sk_b = SigningKey::from_bytes(&[0x42; 32]);
    let id_a = peer_from_key(&sk_a, "alice");
    let id_b = peer_from_key(&sk_b, "bob");

    // AirgapLocal hard-blocks endpoint bind.
    let airgap_eng = Arc::new(Mutex::new(CollabLiveEngine::new(
        id_a.node_id,
        EgressTier::AirgapLocal,
    )));
    assert!(
        CollabIrohNode::bind(
            EgressTier::AirgapLocal,
            None,
            iroh::SecretKey::from_bytes(&[0x41; 32]),
            airgap_eng,
        )
        .await
        .is_err()
    );

    let mut eng_a = CollabLiveEngine::new(id_a.node_id, EgressTier::LanVpnMesh);
    let mut eng_b = CollabLiveEngine::new(id_b.node_id, EgressTier::LanVpnMesh);
    eng_a.register_peer(id_a.clone());
    eng_a.register_peer(id_b.clone());
    eng_b.register_peer(id_a.clone());
    eng_b.register_peer(id_b.clone());
    eng_a
        .join_room("p2p-room", None, EgressTier::LanVpnMesh)
        .map_err(|e| format!("join a: {e}"))?;
    eng_b
        .join_room("p2p-room", None, EgressTier::LanVpnMesh)
        .map_err(|e| format!("join b: {e}"))?;

    let eng_a = Arc::new(Mutex::new(eng_a));
    let eng_b = Arc::new(Mutex::new(eng_b));
    let node_a = CollabIrohNode::bind(
        EgressTier::LanVpnMesh,
        None,
        iroh::SecretKey::from_bytes(&[0x41; 32]),
        eng_a,
    )
    .await
    .map_err(|e| format!("bind a: {e}"))?;
    let node_b = CollabIrohNode::bind(
        EgressTier::LanVpnMesh,
        None,
        iroh::SecretKey::from_bytes(&[0x42; 32]),
        eng_b.clone(),
    )
    .await
    .map_err(|e| format!("bind b: {e}"))?;

    let addr_b = node_b.addr();

    // Authentic cursor frame accepted.
    let ok = node_a
        .send_frame(
            addr_b.clone(),
            &CollabWireFrame::Cursor(PeerCursorState {
                node_id: id_a.node_id,
                device_label: "alice".to_owned(),
                doc_id: "src/main.rs".to_owned(),
                line: 21,
                col: 5,
                selection_end: None,
                updated_lamport: 9,
            }),
        )
        .await
        .map_err(|e| format!("send cursor: {e}"))?;
    assert!(ok);
    {
        let g = eng_b.lock().map_err(|_| "eng_b poisoned")?;
        let cur = g
            .follow
            .cursors()
            .get(&id_a.node_id)
            .ok_or("missing cursor on node_b")?;
        assert_eq!(cur.line, 21);
        assert_eq!(cur.col, 5);
    }

    // Spoofed cursor claiming a different node_id rejected by QUIC identity binding.
    let spoof_ok = node_a
        .send_frame(
            addr_b.clone(),
            &CollabWireFrame::Cursor(PeerCursorState {
                node_id: [0x99; 32],
                device_label: "mallory".to_owned(),
                doc_id: "src/main.rs".to_owned(),
                line: 99,
                col: 99,
                selection_end: None,
                updated_lamport: 999,
            }),
        )
        .await
        .map_err(|e| format!("send spoof cursor: {e}"))?;
    assert!(!spoof_ok);
    {
        let g = eng_b.lock().map_err(|_| "eng_b poisoned")?;
        assert!(!g.follow.cursors().contains_key(&[0x99; 32]));
    }

    // Follow edge frame accepted.
    let follow_ok = node_a
        .send_frame(
            addr_b.clone(),
            &CollabWireFrame::Follow {
                follower_node_id: id_a.node_id,
                target_node_id: Some([0x77; 32]),
            },
        )
        .await
        .map_err(|e| format!("send follow: {e}"))?;
    assert!(follow_ok);

    // Signed CRDT delta converges on node_b.
    let frame = CrdtDeltaFrame {
        version: 1,
        declared_uncompressed_bytes: 128,
        ops: vec![CrdtOp {
            op_id: [0xD1; 32],
            lamport: 10,
            peer_id: id_a.node_id,
            key: "line.1".to_owned(),
            value: Some("hello iroh".to_owned()),
            inverse_of: None,
            deleted: false,
        }],
    };
    let env = sign_delta_frame("doc:live", &frame, &sk_a).map_err(|e| format!("sign: {e}"))?;
    let delta_ok = node_a
        .send_frame(addr_b, &CollabWireFrame::Delta(env))
        .await
        .map_err(|e| format!("send delta: {e}"))?;
    assert!(delta_ok);
    {
        let g = eng_b.lock().map_err(|_| "eng_b poisoned")?;
        let snap = g
            .crdt
            .snapshot_map("doc:live")
            .map_err(|e| format!("snapshot: {e}"))?;
        assert_eq!(snap.get("line.1").map(String::as_str), Some("hello iroh"));
    }

    let _ = node_a.shutdown().await;
    let _ = node_b.shutdown().await;
    Ok(())
}

#[test]
fn collab_two_worker_processes_sync_cursors_over_live_iroh_p2p() -> Result<(), String> {
    use srx_proto::rpc_kind::{
        CMD_COLLAB_JOIN, CMD_COLLAB_LEAVE, CMD_COLLAB_PEER_CURSORS, CMD_COLLAB_WORKER_ADD_PEER,
        CMD_COLLAB_WORKER_CURSOR_UPSERT, CMD_COLLAB_WORKER_P2P_INFO,
    };
    use srx_proto::{
        CollabJoinResp, CollabLeaveReq, CollabLeaveResp, CollabPeerCursorDto, CollabPeerCursorsReq,
        CollabPeerCursorsResp, CollabWorkerAck, CollabWorkerAddPeerReq, CollabWorkerP2pInfoResp,
        StreamSeqTracker,
    };
    use std::process::Stdio;

    let bin = env!("CARGO_BIN_EXE_srx-collab-worker");
    let spawn = |seed_hex: &str| {
        Command::new(bin)
            .args([
                "--egress",
                "lan-vpn-mesh",
                "--room-id",
                "mesh-e2e",
                "--idle-timeout-s",
                "30",
                "--stdio-ipc",
                "--iroh-p2p",
                "--local-node-id",
                seed_hex,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("spawn worker: {e}"))
    };

    let seed_a = "51".repeat(32);
    let seed_b = "52".repeat(32);
    let pub_a = *iroh::SecretKey::from_bytes(&[0x51u8; 32])
        .public()
        .as_bytes();

    let mut proc_a = spawn(&seed_a)?;
    let mut proc_b = spawn(&seed_b)?;
    let mut in_a = proc_a.stdin.take().ok_or("missing stdin a")?;
    let mut out_a = proc_a.stdout.take().ok_or("missing stdout a")?;
    let mut in_b = proc_b.stdin.take().ok_or("missing stdin b")?;
    let mut out_b = proc_b.stdout.take().ok_or("missing stdout b")?;
    let (mut seq_a, mut seq_b) = (0u64, 0u64);
    let (mut rx_a, mut rx_b) = (StreamSeqTracker::new(), StreamSeqTracker::new());

    // Ready handshakes.
    for (out, rx) in [(&mut out_a, &mut rx_a), (&mut out_b, &mut rx_b)] {
        let env = recv_test_worker_frame(out, rx)?;
        assert_eq!(env.kind, CMD_COLLAB_JOIN);
        let ready: CollabJoinResp =
            serde_json::from_slice(&env.body_bytes).map_err(|e| format!("decode ready: {e}"))?;
        assert!(ready.joined && ready.room_id == "mesh-e2e");
    }

    // Fetch live iroh EndpointAddr JSON from both workers.
    send_test_worker_frame(
        &mut in_a,
        &mut seq_a,
        CMD_COLLAB_WORKER_P2P_INFO,
        &serde_json::json!({}),
    )?;
    let info_a_env = recv_test_worker_frame(&mut out_a, &mut rx_a)?;
    assert_eq!(info_a_env.kind, CMD_COLLAB_WORKER_P2P_INFO);
    let info_a: CollabWorkerP2pInfoResp = serde_json::from_slice(&info_a_env.body_bytes)
        .map_err(|e| format!("decode p2p info a: {e}"))?;
    assert!(info_a.p2p_active);
    let addr_a_json = info_a
        .endpoint_addr_json
        .ok_or("worker A missing endpoint_addr_json")?;

    send_test_worker_frame(
        &mut in_b,
        &mut seq_b,
        CMD_COLLAB_WORKER_P2P_INFO,
        &serde_json::json!({}),
    )?;
    let info_b_env = recv_test_worker_frame(&mut out_b, &mut rx_b)?;
    assert_eq!(info_b_env.kind, CMD_COLLAB_WORKER_P2P_INFO);
    let info_b: CollabWorkerP2pInfoResp = serde_json::from_slice(&info_b_env.body_bytes)
        .map_err(|e| format!("decode p2p info b: {e}"))?;
    assert!(info_b.p2p_active);
    let addr_b_json = info_b
        .endpoint_addr_json
        .ok_or("worker B missing endpoint_addr_json")?;

    // Cross-register peers in both workers.
    send_test_worker_frame(
        &mut in_a,
        &mut seq_a,
        CMD_COLLAB_WORKER_ADD_PEER,
        &CollabWorkerAddPeerReq {
            endpoint_addr_json: addr_b_json,
            device_label: "worker-b".to_owned(),
        },
    )?;
    let add_a_env = recv_test_worker_frame(&mut out_a, &mut rx_a)?;
    assert_eq!(add_a_env.kind, CMD_COLLAB_WORKER_ADD_PEER);
    let add_a: CollabWorkerAck =
        serde_json::from_slice(&add_a_env.body_bytes).map_err(|e| format!("decode add a: {e}"))?;
    assert!(add_a.ok);

    send_test_worker_frame(
        &mut in_b,
        &mut seq_b,
        CMD_COLLAB_WORKER_ADD_PEER,
        &CollabWorkerAddPeerReq {
            endpoint_addr_json: addr_a_json,
            device_label: "worker-a".to_owned(),
        },
    )?;
    let add_b_env = recv_test_worker_frame(&mut out_b, &mut rx_b)?;
    assert_eq!(add_b_env.kind, CMD_COLLAB_WORKER_ADD_PEER);
    let add_b: CollabWorkerAck =
        serde_json::from_slice(&add_b_env.body_bytes).map_err(|e| format!("decode add b: {e}"))?;
    assert!(add_b.ok);

    // Upsert Worker A's own cursor -> Worker A broadcasts over QUIC iroh to Worker B.
    send_test_worker_frame(
        &mut in_a,
        &mut seq_a,
        CMD_COLLAB_WORKER_CURSOR_UPSERT,
        &CollabPeerCursorDto {
            node_id: pub_a,
            device_label: "worker-a".to_owned(),
            doc_id: "src/p2p.rs".to_owned(),
            line: 77,
            col: 9,
            updated_lamport: 15,
        },
    )?;
    let up_env = recv_test_worker_frame(&mut out_a, &mut rx_a)?;
    assert_eq!(up_env.kind, CMD_COLLAB_WORKER_CURSOR_UPSERT);
    let up_ack: CollabWorkerAck =
        serde_json::from_slice(&up_env.body_bytes).map_err(|e| format!("decode up ack: {e}"))?;
    assert!(up_ack.ok);

    // Query Worker B and verify Worker A's cursor arrived over real OS-process QUIC iroh.
    send_test_worker_frame(
        &mut in_b,
        &mut seq_b,
        CMD_COLLAB_PEER_CURSORS,
        &CollabPeerCursorsReq {
            room_id: "mesh-e2e".to_owned(),
            doc_id: Some("src/p2p.rs".to_owned()),
        },
    )?;
    let curs_env = recv_test_worker_frame(&mut out_b, &mut rx_b)?;
    assert_eq!(curs_env.kind, CMD_COLLAB_PEER_CURSORS);
    let curs: CollabPeerCursorsResp =
        serde_json::from_slice(&curs_env.body_bytes).map_err(|e| format!("decode curs: {e}"))?;
    assert_eq!(curs.cursors.len(), 1);
    assert_eq!(curs.cursors[0].node_id, pub_a);
    assert_eq!(curs.cursors[0].line, 77);
    assert_eq!(curs.cursors[0].col, 9);

    // Clean shutdown for both worker processes.
    for (inp, seq, out, rx, proc_h) in [
        (&mut in_a, &mut seq_a, &mut out_a, &mut rx_a, &mut proc_a),
        (&mut in_b, &mut seq_b, &mut out_b, &mut rx_b, &mut proc_b),
    ] {
        send_test_worker_frame(
            inp,
            seq,
            CMD_COLLAB_LEAVE,
            &CollabLeaveReq {
                room_id: "mesh-e2e".to_owned(),
            },
        )?;
        let l_env = recv_test_worker_frame(out, rx)?;
        assert_eq!(l_env.kind, CMD_COLLAB_LEAVE);
        let left: CollabLeaveResp =
            serde_json::from_slice(&l_env.body_bytes).map_err(|e| format!("decode leave: {e}"))?;
        assert!(left.left && left.idle_reap_started);
        let st = proc_h.wait().map_err(|e| format!("wait worker: {e}"))?;
        assert!(st.success(), "expected exit 0, got {st}");
    }
    Ok(())
}
