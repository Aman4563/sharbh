#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Gate `1-1`: `v1.0` positional `postcard` wire-format freeze, `RpcEnvelope.ext_bytes` TLV
//! compatibility, `skip_serializing_if` rejection proof, and live `UnixPtyServer` reconnect handover.

use serde::{Deserialize, Serialize};
use srx_proto::RpcEnvelope;
#[cfg(unix)]
use srx_proto::{
    ClientHello, FrameFlags, HandshakeAuth, KIND_CLIENT_HELLO, KIND_READY, KIND_SERVER_HELLO,
    Ready, ReconnectSecret, ServerHello, SocketPlane, StreamSeqTracker, read_wire_frame,
    write_wire_frame,
};
use srx_pty::{
    AttachSessionRequest, GridSize, KillGroupResponse, ProtoVersion, ResizeSessionRequest,
    SessionId,
};
#[cfg(unix)]
use srx_pty::{
    CMD_ATTACH, CMD_FENCED_WRITE, CMD_LIST_MANIFESTS, FencedWriteOutcome, FencedWriteRequest,
    IdempotencyKey, PtyGroupState, SessionManifest, UnixPtyServer, VtSnapshot, WorkspaceGroupId,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn v1_0_postcard_body_bytes_are_frozen() -> TestResult {
    let attach = AttachSessionRequest {
        session_id: SessionId([0x11; 16]),
        cols: 120,
        rows: 40,
    };
    let attach_bytes = postcard::to_allocvec(&attach)?;
    let expected_attach: Vec<u8> = [&[0x11u8; 16][..], &[120, 40][..]].concat();
    assert_eq!(attach_bytes, expected_attach);
    assert_eq!(
        postcard::from_bytes::<AttachSessionRequest>(&attach_bytes)?,
        attach
    );

    let resize = ResizeSessionRequest {
        session_id: SessionId([0x22; 16]),
        size: GridSize {
            cols: 80,
            rows: 24,
            cell_width_px: 8,
            cell_height_px: 16,
        },
    };
    let resize_bytes = postcard::to_allocvec(&resize)?;
    let expected_resize: Vec<u8> = [&[0x22u8; 16][..], &[80, 24, 8, 16][..]].concat();
    assert_eq!(resize_bytes, expected_resize);
    assert_eq!(
        postcard::from_bytes::<ResizeSessionRequest>(&resize_bytes)?,
        resize
    );

    let kill = KillGroupResponse {
        terminated_sessions: 3,
    };
    let kill_bytes = postcard::to_allocvec(&kill)?;
    assert_eq!(kill_bytes, vec![0x03]);
    assert_eq!(
        postcard::from_bytes::<KillGroupResponse>(&kill_bytes)?,
        kill
    );
    Ok(())
}

#[test]
fn rpc_envelope_ext_bytes_tlv_roundtrips() -> TestResult {
    let body = postcard::to_allocvec(&KillGroupResponse {
        terminated_sessions: 2,
    })?;
    let tlv = vec![0x01, 0x02, 0xAA, 0xBB];
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind: 0x0009,
        body_bytes: body.clone(),
        ext_bytes: tlv.clone(),
    };
    let wire = postcard::to_allocvec(&env)?;
    let decoded: RpcEnvelope = postcard::from_bytes(&wire)?;
    assert_eq!(decoded.proto_version, ProtoVersion::CURRENT);
    assert_eq!(decoded.kind, 0x0009);
    assert_eq!(decoded.body_bytes, body);
    assert_eq!(decoded.ext_bytes, tlv);
    Ok(())
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BadSkipSerializing {
    #[serde(skip_serializing_if = "Option::is_none")]
    opt: Option<u32>,
    tail: u16,
}

#[test]
fn skip_serializing_if_breaks_positional_postcard() -> TestResult {
    let value = BadSkipSerializing {
        opt: None,
        tail: 0x1234,
    };
    let encoded = postcard::to_allocvec(&value)?;
    // Postcard omits field tags, so skipping `opt` shifts `tail` into `opt` and truncates decoding.
    assert!(postcard::from_bytes::<BadSkipSerializing>(&encoded).is_err());
    Ok(())
}

#[cfg(unix)]
fn perform_handshake(
    stream: &mut std::os::unix::net::UnixStream,
    secret: &ReconnectSecret,
    client_nonce: [u8; 32],
    rx_seq: &mut StreamSeqTracker,
) -> TestResult {
    let hello = ClientHello {
        min_ver: ProtoVersion::CURRENT,
        max_ver: ProtoVersion::CURRENT,
        plane: SocketPlane::Client,
        client_nonce,
        client_caps: 0,
        auth: HandshakeAuth::ReconnectChallenge,
    };
    let hello_env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind: KIND_CLIENT_HELLO,
        body_bytes: postcard::to_allocvec(&hello)?,
        ext_bytes: Vec::new(),
    };
    write_wire_frame(
        stream,
        SocketPlane::Client,
        FrameFlags::empty(),
        0,
        &hello_env,
        true,
    )?;

    let (_sh_hdr, sh_env) = read_wire_frame(stream, true, rx_seq)?;
    assert_eq!(sh_env.kind, KIND_SERVER_HELLO);
    let sh: ServerHello = postcard::from_bytes(&sh_env.body_bytes)?;
    let mac = secret.compute_challenge_mac(&client_nonce, &sh.daemon_nonce)?;
    let ready = Ready {
        negotiated: sh.negotiated,
        reconnect_mac: Some(mac),
    };
    let ready_env = RpcEnvelope {
        proto_version: sh.negotiated,
        kind: KIND_READY,
        body_bytes: postcard::to_allocvec(&ready)?,
        ext_bytes: Vec::new(),
    };
    write_wire_frame(
        stream,
        SocketPlane::Client,
        FrameFlags::empty(),
        1,
        &ready_env,
        true,
    )?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn unix_pty_server_reconnect_handover_preserves_seq_and_fg_pgid_fence() -> TestResult {
    use std::os::unix::net::UnixStream;
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("srx-pty-ho-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let sock_path = dir.join("pty.sock");

    let secret_bytes = [0x5A; 32];
    let server = UnixPtyServer::bind(&sock_path)?;
    let mut state = PtyGroupState::new(
        WorkspaceGroupId([0x77; 16]),
        sock_path.to_string_lossy().into_owned(),
        ReconnectSecret::from_bytes(secret_bytes),
    );
    let handle = thread::spawn(move || -> Result<(), String> {
        server
            .serve_one_connection(&mut state)
            .map_err(|e| format!("conn1: {e}"))?;
        server
            .serve_one_connection(&mut state)
            .map_err(|e| format!("conn2: {e}"))?;
        Ok(())
    });

    let sid = SessionId([0x33; 16]);
    // Connection 1: attach and send a fenced write.
    let seq_after_write = {
        let mut s = UnixStream::connect(&sock_path)?;
        let mut rx_seq = StreamSeqTracker::new();
        perform_handshake(
            &mut s,
            &ReconnectSecret::from_bytes(secret_bytes),
            [0xA1; 32],
            &mut rx_seq,
        )?;

        let attach_env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_ATTACH,
            body_bytes: postcard::to_allocvec(&AttachSessionRequest {
                session_id: sid,
                cols: 80,
                rows: 24,
            })?,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut s,
            SocketPlane::Client,
            FrameFlags::empty(),
            2,
            &attach_env,
            false,
        )?;
        let (_hdr, resp) = read_wire_frame(&mut s, false, &mut rx_seq)?;
        let snap: VtSnapshot = postcard::from_bytes(&resp.body_bytes)?;

        let write_req = FencedWriteRequest {
            session_id: sid,
            expected_fg_pgid: 0,
            expected_seq_id: snap.seq_id,
            idempotency_key: IdempotencyKey([0x99; 16]),
            payload: b"hello-handover".to_vec(),
        };
        let write_env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_FENCED_WRITE,
            body_bytes: postcard::to_allocvec(&write_req)?,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut s,
            SocketPlane::Client,
            FrameFlags::empty(),
            3,
            &write_env,
            false,
        )?;
        let (_hdr, wresp) = read_wire_frame(&mut s, false, &mut rx_seq)?;
        let outcome: FencedWriteOutcome = serde_json::from_slice(&wresp.body_bytes)?;
        assert_eq!(outcome, FencedWriteOutcome::Written { bytes: 14 });

        let list_env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_LIST_MANIFESTS,
            body_bytes: Vec::new(),
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut s,
            SocketPlane::Client,
            FrameFlags::empty(),
            4,
            &list_env,
            false,
        )?;
        let (_hdr, lresp) = read_wire_frame(&mut s, false, &mut rx_seq)?;
        let manifests: Vec<SessionManifest> = postcard::from_bytes(&lresp.body_bytes)?;
        assert_eq!(manifests.len(), 1);
        assert!(manifests[0].last_seq_id > snap.seq_id);
        manifests[0].last_seq_id
    };

    // Connection 2: reconnect after disconnect and confirm seq_id and fg_pgid fence survive.
    {
        let mut s = UnixStream::connect(&sock_path)?;
        let mut rx_seq = StreamSeqTracker::new();
        perform_handshake(
            &mut s,
            &ReconnectSecret::from_bytes(secret_bytes),
            [0xB2; 32],
            &mut rx_seq,
        )?;

        let attach_env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_ATTACH,
            body_bytes: postcard::to_allocvec(&AttachSessionRequest {
                session_id: sid,
                cols: 80,
                rows: 24,
            })?,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut s,
            SocketPlane::Client,
            FrameFlags::empty(),
            2,
            &attach_env,
            false,
        )?;
        let (_hdr, resp) = read_wire_frame(&mut s, false, &mut rx_seq)?;
        let snap: VtSnapshot = postcard::from_bytes(&resp.body_bytes)?;
        assert_eq!(snap.seq_id, seq_after_write);

        let bad_fence = FencedWriteRequest {
            session_id: sid,
            expected_fg_pgid: 9999,
            expected_seq_id: snap.seq_id,
            idempotency_key: IdempotencyKey([0x9A; 16]),
            payload: b"stale".to_vec(),
        };
        let bad_env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: CMD_FENCED_WRITE,
            body_bytes: postcard::to_allocvec(&bad_fence)?,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut s,
            SocketPlane::Client,
            FrameFlags::empty(),
            3,
            &bad_env,
            false,
        )?;
        let (_hdr, bresp) = read_wire_frame(&mut s, false, &mut rx_seq)?;
        let outcome: FencedWriteOutcome = serde_json::from_slice(&bresp.body_bytes)?;
        assert_eq!(
            outcome,
            FencedWriteOutcome::FenceMismatch {
                actual_fg_pgid: 0,
                actual_seq_id: seq_after_write,
            }
        );
    }

    handle.join().map_err(|_| "server thread panicked")??;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
