#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-collab-worker` binary (`required-features = ["collab-live"]`).
//!
//! Runs Sharbh's clean-room `Apache-2.0` CRDT and AV signaling engine outside `srxd`
//! and `srx-ui`. Fails closed under `airgap-local` or forbidden cloud/SSRF relay URLs
//! and exits cleanly with `0 MiB` RSS after `--idle-timeout-s` or `CMD_COLLAB_LEAVE`.

use srx_collab::worker::{
    CollabLiveEngine, DEFAULT_WORKER_IDLE_TTL_SECS, MAX_WORKER_IDLE_TTL_SECS,
};
use srx_collab::{CollabSurfaceKind, PeerCursorState, PeerIdentity};
use srx_proto::rpc_kind::{
    CMD_COLLAB_FOLLOW, CMD_COLLAB_JOIN, CMD_COLLAB_LEAVE, CMD_COLLAB_PEER_CURSORS,
    CMD_COLLAB_VOICE_STATE, CMD_COLLAB_WORKER_CURSOR_UPSERT, CMD_COLLAB_WORKER_ERROR,
    CMD_COLLAB_WORKER_PEER_FOLLOW,
};
use srx_proto::{
    CollabFollowReq, CollabFollowResp, CollabJoinResp, CollabLeaveReq, CollabLeaveResp,
    CollabPeerCursorDto, CollabPeerCursorsReq, CollabPeerCursorsResp, CollabVoiceStateReq,
    CollabVoiceStateResp, CollabWorkerAck, CollabWorkerError, CollabWorkerPeerFollowReq,
    EgressTier, FRAME_HEADER_LEN, FrameFlags, ProtoVersion, RpcEnvelope, StreamSeqTracker,
    decode_worker_frame, decode_worker_frame_header, encode_worker_frame, is_invisible_or_control,
};
use std::io::{self, ErrorKind, Read, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const MAX_COLLAB_WORKER_FRAME_BYTES: usize = 1_048_576;

struct WorkerCli {
    egress: EgressTier,
    relay_url: Option<String>,
    room_id: String,
    idle_timeout_s: u64,
    stdio_ipc: bool,
    local_node_id: [u8; 32],
}

fn validate_clean_arg(raw: &str, flag: &str) -> Result<(), String> {
    if raw.is_empty() || raw.len() > 2048 || raw.chars().any(is_invisible_or_control) {
        return Err(format!("invalid {flag} value"));
    }
    Ok(())
}

fn parse_node_id_hex(raw: &str) -> Result<[u8; 32], String> {
    if raw.len() != 64 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("--local-node-id must be 64 ASCII hex characters".to_owned());
    }
    let mut out = [0u8; 32];
    for (idx, chunk) in raw.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let s = std::str::from_utf8(chunk).map_err(|_| "invalid hex".to_owned())?;
        out[idx] = u8::from_str_radix(s, 16).map_err(|_| "invalid hex".to_owned())?;
    }
    if out == [0u8; 32] {
        return Err("--local-node-id must not be all zeros".to_owned());
    }
    Ok(out)
}

fn print_help() {
    println!("srx-collab-worker - Isolated pure-Rust live collaboration worker");
    println!();
    println!("USAGE:");
    println!(
        "  srx-collab-worker [--egress airgap-local|lan-vpn-mesh|internet-relay] [--relay-url <url>] [--room-id <id>] [--idle-timeout-s <secs>] [--stdio-ipc] [--local-node-id <64-hex>]"
    );
    println!("  srx-collab-worker --help");
    println!("  srx-collab-worker --version");
}

fn parse_args() -> Result<Option<WorkerCli>, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut egress = EgressTier::AirgapLocal;
    let mut relay_url: Option<String> = None;
    let mut room_id = "default".to_owned();
    let mut idle_timeout_s = DEFAULT_WORKER_IDLE_TTL_SECS;
    let mut stdio_ipc = false;
    let mut local_node_id = [1u8; 32];

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                return Ok(None);
            }
            "--version" | "-V" => {
                println!("srx-collab-worker {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--stdio-ipc" => {
                stdio_ipc = true;
                i += 1;
            }
            "--local-node-id" => {
                let val = args.get(i + 1).ok_or("missing value for --local-node-id")?;
                validate_clean_arg(val, "--local-node-id")?;
                local_node_id = parse_node_id_hex(val)?;
                i += 2;
            }
            "--egress" => {
                let val = args.get(i + 1).ok_or("missing value for --egress")?;
                validate_clean_arg(val, "--egress")?;
                egress = match val.as_str() {
                    "airgap-local" => EgressTier::AirgapLocal,
                    "lan-vpn-mesh" => EgressTier::LanVpnMesh,
                    "internet-relay" => EgressTier::InternetRelay,
                    _ => return Err("unknown --egress tier".to_owned()),
                };
                i += 2;
            }
            "--relay-url" => {
                let val = args.get(i + 1).ok_or("missing value for --relay-url")?;
                validate_clean_arg(val, "--relay-url")?;
                relay_url = Some(val.clone());
                i += 2;
            }
            "--room-id" => {
                let val = args.get(i + 1).ok_or("missing value for --room-id")?;
                validate_clean_arg(val, "--room-id")?;
                room_id = val.clone();
                i += 2;
            }
            "--idle-timeout-s" => {
                let val = args
                    .get(i + 1)
                    .ok_or("missing value for --idle-timeout-s")?;
                let parsed = val
                    .parse::<u64>()
                    .map_err(|_| "invalid --idle-timeout-s integer".to_owned())?;
                if parsed == 0 || parsed > MAX_WORKER_IDLE_TTL_SECS {
                    return Err(format!(
                        "--idle-timeout-s must be in 1..={MAX_WORKER_IDLE_TTL_SECS}"
                    ));
                }
                idle_timeout_s = parsed;
                i += 2;
            }
            _ => return Err("unexpected argument".to_owned()),
        }
    }

    Ok(Some(WorkerCli {
        egress,
        relay_url,
        room_id,
        idle_timeout_s,
        stdio_ipc,
        local_node_id,
    }))
}

fn emit_frame(next_tx_seq: &mut u64, kind: u16, body: Vec<u8>) -> Result<(), String> {
    let seq = *next_tx_seq;
    *next_tx_seq = next_tx_seq.saturating_add(1);
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind,
        ext_bytes: Vec::new(),
        body_bytes: body,
    };
    let wire = encode_worker_frame(FrameFlags::empty(), seq, &env)
        .map_err(|e| format!("encode_worker_frame: {e}"))?;
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(&wire)
        .and_then(|()| stdout.flush())
        .map_err(|e| format!("write stdout frame: {e}"))
}

fn emit_json<T: serde::Serialize>(next_tx_seq: &mut u64, kind: u16, val: &T) -> Result<(), String> {
    let body = serde_json::to_vec(val).map_err(|e| format!("serialize frame: {e}"))?;
    emit_frame(next_tx_seq, kind, body)
}

fn emit_err(next_tx_seq: &mut u64, message: impl Into<String>) -> Result<(), String> {
    emit_json(
        next_tx_seq,
        CMD_COLLAB_WORKER_ERROR,
        &CollabWorkerError {
            message: message.into(),
        },
    )
}

fn read_worker_frame<R: Read>(
    reader: &mut R,
    tracker: &mut StreamSeqTracker,
) -> Result<Option<RpcEnvelope>, String> {
    let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
    let mut filled = 0usize;
    while filled < FRAME_HEADER_LEN {
        match reader.read(&mut hdr_buf[filled..]) {
            Ok(0) if filled == 0 => return Ok(None),
            Ok(0) => return Err("truncated WorkerPipe frame header".to_owned()),
            Ok(n) => filled += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("read WorkerPipe frame header: {e}")),
        }
    }
    let hdr = decode_worker_frame_header(&hdr_buf)
        .map_err(|e| format!("decode_worker_frame_header: {e}"))?;
    let total_len = FRAME_HEADER_LEN
        .checked_add(hdr.payload_len as usize)
        .ok_or("WorkerPipe frame length overflow")?;
    if total_len > MAX_COLLAB_WORKER_FRAME_BYTES {
        return Err(format!(
            "WorkerPipe frame length {total_len} exceeds {MAX_COLLAB_WORKER_FRAME_BYTES}"
        ));
    }
    let mut frame_buf = vec![0u8; total_len];
    frame_buf[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
    if hdr.payload_len > 0 {
        reader
            .read_exact(&mut frame_buf[FRAME_HEADER_LEN..])
            .map_err(|e| format!("read WorkerPipe frame body: {e}"))?;
    }
    let (_hdr, env) = decode_worker_frame(&frame_buf, tracker)
        .map_err(|e| format!("decode_worker_frame: {e}"))?;
    Ok(Some(env))
}

fn run_stdio_ipc(cli: &WorkerCli, engine: &mut CollabLiveEngine) -> ExitCode {
    let local_peer = PeerIdentity {
        node_id: cli.local_node_id,
        device_label: "local".to_owned(),
        surface: CollabSurfaceKind::DesktopGui,
        revoked: false,
    };
    engine.register_peer(local_peer.clone());
    if let Some(room) = engine.active_room.as_mut()
        && let Err(err) = room.join(&local_peer)
    {
        eprintln!("srx-collab-worker: local audio room join failed: {err}");
        return ExitCode::from(1);
    }

    let mut next_tx_seq = 0u64;
    let mut rx_tracker = StreamSeqTracker::new();
    let ready = CollabJoinResp {
        joined: true,
        room_id: cli.room_id.clone(),
        peer_count: 1,
    };
    if let Err(err) = emit_json(&mut next_tx_seq, CMD_COLLAB_JOIN, &ready) {
        eprintln!("srx-collab-worker: ready emit failed: {err}");
        return ExitCode::from(1);
    }

    let stdin = io::stdin();
    let mut reader = stdin.lock();
    loop {
        let env = match read_worker_frame(&mut reader, &mut rx_tracker) {
            Ok(Some(e)) => e,
            Ok(None) => break,
            Err(err) => {
                let _ = emit_err(&mut next_tx_seq, err);
                return ExitCode::from(1);
            }
        };

        let send_res = match env.kind {
            CMD_COLLAB_FOLLOW => match serde_json::from_slice::<CollabFollowReq>(&env.body_bytes) {
                Ok(req) => match req.target_node_id {
                    None => {
                        engine.follow.unfollow();
                        emit_json(
                            &mut next_tx_seq,
                            CMD_COLLAB_FOLLOW,
                            &CollabFollowResp {
                                following_node_id: None,
                            },
                        )
                    }
                    Some(target) => match engine.follow.start_following(target) {
                        Ok(()) => emit_json(
                            &mut next_tx_seq,
                            CMD_COLLAB_FOLLOW,
                            &CollabFollowResp {
                                following_node_id: Some(target),
                            },
                        ),
                        Err(err) => emit_err(&mut next_tx_seq, err.to_string()),
                    },
                },
                Err(err) => emit_err(&mut next_tx_seq, format!("bad CollabFollowReq: {err}")),
            },
            CMD_COLLAB_VOICE_STATE => {
                match serde_json::from_slice::<CollabVoiceStateReq>(&env.body_bytes) {
                    Ok(req) => {
                        if req.room_id != cli.room_id {
                            emit_err(
                                &mut next_tx_seq,
                                "room_id does not match active collaboration room",
                            )
                        } else if let Some(room) = engine.active_room.as_mut() {
                            let res = room
                                .set_deafened(&cli.local_node_id, req.deafened)
                                .and_then(|()| {
                                    if !req.deafened {
                                        room.set_muted(&cli.local_node_id, req.muted)
                                    } else {
                                        Ok(())
                                    }
                                });
                            match res {
                                Ok(()) => {
                                    let p = room.participants().get(&cli.local_node_id);
                                    emit_json(
                                        &mut next_tx_seq,
                                        CMD_COLLAB_VOICE_STATE,
                                        &CollabVoiceStateResp {
                                            muted: p.is_some_and(|v| v.muted),
                                            deafened: p.is_some_and(|v| v.deafened),
                                        },
                                    )
                                }
                                Err(err) => emit_err(&mut next_tx_seq, err.to_string()),
                            }
                        } else {
                            emit_err(&mut next_tx_seq, "no active collaboration room")
                        }
                    }
                    Err(err) => {
                        emit_err(&mut next_tx_seq, format!("bad CollabVoiceStateReq: {err}"))
                    }
                }
            }
            CMD_COLLAB_PEER_CURSORS => {
                match serde_json::from_slice::<CollabPeerCursorsReq>(&env.body_bytes) {
                    Ok(req) => {
                        if req.room_id != cli.room_id {
                            emit_err(
                                &mut next_tx_seq,
                                "room_id does not match active collaboration room",
                            )
                        } else {
                            let cursors = engine
                                .follow
                                .cursors()
                                .values()
                                .filter(|c| req.doc_id.as_deref().is_none_or(|d| c.doc_id == d))
                                .map(|c| CollabPeerCursorDto {
                                    node_id: c.node_id,
                                    device_label: c.device_label.clone(),
                                    doc_id: c.doc_id.clone(),
                                    line: u32::try_from(c.line).unwrap_or(u32::MAX),
                                    col: u32::try_from(c.col).unwrap_or(u32::MAX),
                                    updated_lamport: c.updated_lamport,
                                })
                                .collect();
                            emit_json(
                                &mut next_tx_seq,
                                CMD_COLLAB_PEER_CURSORS,
                                &CollabPeerCursorsResp { cursors },
                            )
                        }
                    }
                    Err(err) => {
                        emit_err(&mut next_tx_seq, format!("bad CollabPeerCursorsReq: {err}"))
                    }
                }
            }
            CMD_COLLAB_WORKER_CURSOR_UPSERT => {
                match serde_json::from_slice::<CollabPeerCursorDto>(&env.body_bytes) {
                    Ok(dto) => match engine.follow.update_cursor(PeerCursorState {
                        node_id: dto.node_id,
                        device_label: dto.device_label,
                        doc_id: dto.doc_id,
                        line: dto.line as usize,
                        col: dto.col as usize,
                        selection_end: None,
                        updated_lamport: dto.updated_lamport,
                    }) {
                        Ok(ok) => emit_json(
                            &mut next_tx_seq,
                            CMD_COLLAB_WORKER_CURSOR_UPSERT,
                            &CollabWorkerAck { ok },
                        ),
                        Err(err) => emit_err(&mut next_tx_seq, err.to_string()),
                    },
                    Err(err) => {
                        emit_err(&mut next_tx_seq, format!("bad CollabPeerCursorDto: {err}"))
                    }
                }
            }
            CMD_COLLAB_WORKER_PEER_FOLLOW => {
                match serde_json::from_slice::<CollabWorkerPeerFollowReq>(&env.body_bytes) {
                    Ok(req) => {
                        engine
                            .follow
                            .set_peer_follow(req.follower_node_id, req.target_node_id);
                        emit_json(
                            &mut next_tx_seq,
                            CMD_COLLAB_WORKER_PEER_FOLLOW,
                            &CollabWorkerAck { ok: true },
                        )
                    }
                    Err(err) => emit_err(
                        &mut next_tx_seq,
                        format!("bad CollabWorkerPeerFollowReq: {err}"),
                    ),
                }
            }
            CMD_COLLAB_LEAVE => match serde_json::from_slice::<CollabLeaveReq>(&env.body_bytes) {
                Ok(req) => {
                    if req.room_id != cli.room_id {
                        emit_err(
                            &mut next_tx_seq,
                            "room_id does not match active collaboration room",
                        )
                    } else {
                        engine.leave_room();
                        let _ = emit_json(
                            &mut next_tx_seq,
                            CMD_COLLAB_LEAVE,
                            &CollabLeaveResp {
                                left: true,
                                idle_reap_started: true,
                            },
                        );
                        return ExitCode::SUCCESS;
                    }
                }
                Err(err) => emit_err(&mut next_tx_seq, format!("bad CollabLeaveReq: {err}")),
            },
            other => emit_err(&mut next_tx_seq, format!("unsupported opcode: {other:#x}")),
        };
        if let Err(err) = send_res {
            eprintln!("srx-collab-worker: ipc emit failed: {err}");
            return ExitCode::from(1);
        }
    }

    engine.leave_room();
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let cli = match parse_args() {
        Ok(Some(c)) => c,
        Ok(None) => return ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("srx-collab-worker: {msg}");
            return ExitCode::from(2);
        }
    };

    let mut engine = CollabLiveEngine::new(cli.local_node_id, cli.egress);
    if let Err(err) = engine.join_room(&cli.room_id, cli.relay_url.as_deref(), cli.egress) {
        eprintln!("srx-collab-worker: join refused: {err}");
        return ExitCode::from(1);
    }

    if cli.stdio_ipc {
        return run_stdio_ipc(&cli, &mut engine);
    }

    let deadline = Instant::now() + Duration::from_secs(cli.idle_timeout_s);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    engine.leave_room();
    ExitCode::SUCCESS
}
