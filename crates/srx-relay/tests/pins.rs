//! P-256 device pins and revocations survive a gateway restart (`#1481`).
#![cfg(unix)]

use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair};
use srx_proto::{
    ApprovalDecideSignedReq, CMD_APPROVAL_DECIDE, CMD_APPROVAL_LIST, CMD_EVENTS_SUBSCRIBE,
    CMD_PAIR_LIST, CMD_PAIR_REVOKE, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO,
    PairedDeviceRecord, PendingApprovalRecord, ProtoVersion, RpcEnvelope, ServerHello, SocketPlane,
    StreamSeqTracker, read_wire_frame, write_wire_frame,
};
use srx_relay::{GatewayConfig, RelayError, serve_gateway};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tokio::task::JoinHandle;

const DEVICE: &str = "dev-ios";
const EXPIRED_DEVICE: &str = "old-0";
const TOKEN: &str = "pin-tok";
const PIN_FILE: &str = "pins/p256.json";

/// Fake `srxd`: serves the pair list, pending approvals, and records decisions.
struct Daemon {
    state_dir: PathBuf,
    revoked: Arc<Mutex<bool>>,
    decisions: Arc<AtomicUsize>,
}

impl Daemon {
    fn spawn(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let state_dir = std::env::temp_dir().join(format!("srx-pin-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&state_dir);
        std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        let listener = std::os::unix::net::UnixListener::bind(state_dir.join("client.sock"))
            .unwrap_or_else(|e| panic!("bind uds: {e}"));
        let revoked = Arc::new(Mutex::new(false));
        let decisions = Arc::new(AtomicUsize::new(0));
        let (revoked_c, decisions_c) = (Arc::clone(&revoked), Arc::clone(&decisions));
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let revoked = Arc::clone(&revoked_c);
                let decisions = Arc::clone(&decisions_c);
                std::thread::spawn(move || serve_daemon_conn(conn, &revoked, &decisions));
            }
        });
        Self {
            state_dir,
            revoked,
            decisions,
        }
    }

    fn set_revoked(&self, value: bool) {
        *self.revoked.lock().unwrap_or_else(|e| e.into_inner()) = value;
    }

    fn decisions(&self) -> usize {
        self.decisions.load(Ordering::SeqCst)
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.state_dir);
    }
}

fn serve_daemon_conn(
    mut stream: std::os::unix::net::UnixStream,
    revoked: &Mutex<bool>,
    decisions: &AtomicUsize,
) {
    let mut recv_seq = StreamSeqTracker::new();
    let Ok((_h, hello)) = read_wire_frame(&mut stream, true, &mut recv_seq) else {
        return;
    };
    if hello.kind != KIND_CLIENT_HELLO {
        return;
    }
    let server_hello = ServerHello {
        negotiated: ProtoVersion::CURRENT,
        daemon_nonce: [0x44u8; 32],
        requires_reconnect_mac: false,
        session_caps: 0,
    };
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind: KIND_SERVER_HELLO,
        body_bytes: postcard::to_allocvec(&server_hello).unwrap_or_default(),
        ext_bytes: Vec::new(),
    };
    if write_wire_frame(
        &mut stream,
        SocketPlane::Client,
        FrameFlags::empty(),
        0,
        &env,
        true,
    )
    .is_err()
        || read_wire_frame(&mut stream, true, &mut recv_seq).is_err()
    {
        return;
    }
    let mut send_seq = 1u64;
    while let Ok((_h, env)) = read_wire_frame(&mut stream, false, &mut recv_seq) {
        // Refuse the event stream so no blocking reader outlives a failed test.
        if env.kind == CMD_EVENTS_SUBSCRIBE {
            return;
        }
        let body = match env.kind {
            CMD_PAIR_LIST => {
                let record = PairedDeviceRecord {
                    id: DEVICE.to_owned(),
                    surface: "mobile".to_owned(),
                    ticket_code: "SRX-PAIR-PIN".to_owned(),
                    revoked: *revoked.lock().unwrap_or_else(|e| e.into_inner()),
                    approved: true,
                    created_ns: 0,
                    expires_ns: i64::MAX / 2,
                };
                // `srxd` keeps every pairing, so the list also holds expired ones.
                let expired = PairedDeviceRecord {
                    id: EXPIRED_DEVICE.to_owned(),
                    expires_ns: 1,
                    revoked: false,
                    ..record.clone()
                };
                serde_json::to_vec(&vec![record, expired]).unwrap_or_default()
            }
            CMD_PAIR_REVOKE => {
                *revoked.lock().unwrap_or_else(|e| e.into_inner()) = true;
                b"{}".to_vec()
            }
            CMD_APPROVAL_LIST => {
                let list: Vec<PendingApprovalRecord> = (0..8)
                    .map(|i| PendingApprovalRecord {
                        id: format!("appr-{i}"),
                        session_id: None,
                        title: "pin".to_owned(),
                        scope: "exec".to_owned(),
                        status: "pending".to_owned(),
                        created_ns: 0,
                        decided_ns: None,
                        thread_id: None,
                        action_digest: None,
                        action_risk: None,
                        payload_blake3: None,
                        assurance_ext: None,
                    })
                    .collect();
                serde_json::to_vec(&list).unwrap_or_default()
            }
            CMD_APPROVAL_DECIDE => {
                decisions.fetch_add(1, Ordering::SeqCst);
                br#"{"status":"approved"}"#.to_vec()
            }
            _ => b"[]".to_vec(),
        };
        let resp = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: env.kind,
            body_bytes: body,
            ext_bytes: Vec::new(),
        };
        if write_wire_frame(
            &mut stream,
            SocketPlane::Client,
            FrameFlags::RESPONSE,
            send_seq,
            &resp,
            false,
        )
        .is_err()
        {
            return;
        }
        send_seq = send_seq.saturating_add(1);
    }
}

struct Gateway {
    port: u16,
    shutdown: Arc<Notify>,
    task: JoinHandle<Result<(), RelayError>>,
}

impl Gateway {
    async fn start(state_dir: &Path) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap_or_else(|e| panic!("bind http: {e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("addr: {e}"))
            .port();
        let mut cfg = GatewayConfig::loopback(state_dir.to_path_buf());
        cfg.listen_addr = format!("127.0.0.1:{port}");
        cfg.bearer_token = Some(TOKEN.to_owned());
        let shutdown = Arc::new(Notify::new());
        let task = tokio::spawn(serve_gateway(cfg, listener, Arc::clone(&shutdown)));
        Self {
            port,
            shutdown,
            task,
        }
    }

    async fn stop(mut self) {
        self.shutdown.notify_waiters();
        self.shutdown.notify_one();
        let _ = (&mut self.task).await;
    }

    /// Returns `true` when startup failed instead of serving.
    async fn refused_to_start(mut self) -> bool {
        let outcome = tokio::time::timeout(Duration::from_secs(5), &mut self.task).await;
        matches!(outcome, Ok(Ok(Err(_))))
    }

    async fn post(&self, path: &str, body: &str) -> String {
        let request = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {TOKEN}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let exchange = async {
            let mut stream = TcpStream::connect(("127.0.0.1", self.port))
                .await
                .unwrap_or_else(|e| panic!("connect: {e}"));
            stream
                .write_all(request.as_bytes())
                .await
                .unwrap_or_else(|e| panic!("write: {e}"));
            let mut out = Vec::new();
            let _ = stream.read_to_end(&mut out).await;
            String::from_utf8_lossy(&out).into_owned()
        };
        tokio::time::timeout(Duration::from_secs(15), exchange)
            .await
            .unwrap_or_else(|_| panic!("timed out: {path}"))
    }

    async fn approve(&self, device: &Device, n: u8) -> String {
        self.post("/api/v1/approvals/decide-signed", &device.signed(n))
            .await
    }
}

struct Device {
    key: EcdsaKeyPair,
}

impl Device {
    fn new() -> Self {
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
            .unwrap_or_else(|_| panic!("pkcs8"));
        let key = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
            .unwrap_or_else(|_| panic!("from_pkcs8"));
        Self { key }
    }

    fn signed(&self, n: u8) -> String {
        let approval_id = format!("appr-{n}");
        let nonce = format!("nonce-{n}");
        let msg = format!("srx-approve-v1|{approval_id}|true|{DEVICE}|{nonce}");
        let sig = self
            .key
            .sign(&SystemRandom::new(), msg.as_bytes())
            .unwrap_or_else(|_| panic!("sign"));
        serde_json::to_string(&ApprovalDecideSignedReq {
            approval_id,
            allow: true,
            actor: "ios".to_owned(),
            device_id: DEVICE.to_owned(),
            nonce,
            key_alg: "p256".to_owned(),
            pubkey_hex: hex(self.key.public_key().as_ref()),
            signature_hex: hex(sig.as_ref()),
            biometric_verified: true,
        })
        .unwrap_or_else(|e| panic!("encode: {e}"))
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn assert_status(resp: &str, status: &str) {
    assert!(
        resp.starts_with(&format!("HTTP/1.1 {status}")),
        "expected {status}, got {resp}"
    );
}

#[tokio::test]
async fn pinned_key_survives_restart_and_changed_key_is_rejected() {
    let daemon = Daemon::spawn("pin");
    let (original, impostor) = (Device::new(), Device::new());

    let gateway = Gateway::start(&daemon.state_dir).await;
    assert_status(&gateway.approve(&original, 0).await, "200");
    gateway.stop().await;

    let gateway = Gateway::start(&daemon.state_dir).await;
    let rejected = gateway.approve(&impostor, 1).await;
    assert_status(&rejected, "403");
    assert!(
        rejected.contains("does not match pinned device key"),
        "{rejected}"
    );
    assert_eq!(daemon.decisions(), 1);
    assert_status(&gateway.approve(&original, 2).await, "200");
    gateway.stop().await;

    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(daemon.state_dir.join(PIN_FILE))
        .unwrap_or_else(|e| panic!("pin file: {e}"));
    assert_eq!(meta.permissions().mode() & 0o777, 0o600);
}

#[tokio::test]
async fn gateway_revocation_survives_restart_even_if_daemon_forgets_it() {
    let daemon = Daemon::spawn("revoke");
    let device = Device::new();

    let gateway = Gateway::start(&daemon.state_dir).await;
    assert_status(&gateway.approve(&device, 0).await, "200");
    let revoke = gateway
        .post(
            "/api/v1/pairs/revoke",
            &format!(r#"{{"device_id":"{DEVICE}"}}"#),
        )
        .await;
    assert_status(&revoke, "200");
    gateway.stop().await;

    daemon.set_revoked(false);
    let gateway = Gateway::start(&daemon.state_dir).await;
    for key in [&device, &Device::new()] {
        let rejected = gateway.approve(key, 1).await;
        assert_status(&rejected, "403");
        assert!(rejected.contains("revoked"), "{rejected}");
    }
    assert_eq!(daemon.decisions(), 1);
    gateway.stop().await;
}

#[tokio::test]
async fn daemon_side_revocation_is_recorded_when_the_gateway_observes_it() {
    let daemon = Daemon::spawn("observe");
    let device = Device::new();

    let gateway = Gateway::start(&daemon.state_dir).await;
    assert_status(&gateway.approve(&device, 0).await, "200");
    daemon.set_revoked(true);
    assert_status(&gateway.approve(&device, 1).await, "403");
    gateway.stop().await;

    daemon.set_revoked(false);
    let gateway = Gateway::start(&daemon.state_dir).await;
    assert_status(&gateway.approve(&device, 2).await, "403");
    assert_eq!(daemon.decisions(), 1);
    gateway.stop().await;
}

#[tokio::test]
async fn corrupt_or_unreadable_pin_state_refuses_startup() {
    let daemon = Daemon::spawn("corrupt");
    let path = daemon.state_dir.join(PIN_FILE);
    std::fs::create_dir_all(daemon.state_dir.join("pins")).unwrap_or_else(|e| panic!("mkdir: {e}"));

    for bad in [
        "",
        "{not json",
        r#"{"version":2,"pins":{}}"#,
        r#"{"version":1,"pins":{"dev-ios":{"key":"04zz"}}}"#,
        r#"{"version":1,"pins":{},"extra":true}"#,
    ] {
        std::fs::write(&path, bad).unwrap_or_else(|e| panic!("write: {e}"));
        let gateway = Gateway::start(&daemon.state_dir).await;
        assert!(gateway.refused_to_start().await, "served with {bad:?}");
    }

    std::fs::remove_file(&path).unwrap_or_else(|e| panic!("rm: {e}"));
    let decoy = daemon.state_dir.join("decoy.json");
    std::fs::write(&decoy, r#"{"version":1,"pins":{}}"#).unwrap_or_else(|e| panic!("write: {e}"));
    std::os::unix::fs::symlink(&decoy, &path).unwrap_or_else(|e| panic!("symlink: {e}"));
    let gateway = Gateway::start(&daemon.state_dir).await;
    assert!(
        gateway.refused_to_start().await,
        "served with symlinked pins"
    );
}

#[tokio::test]
async fn pin_state_corrupted_while_serving_rejects_approvals() {
    let daemon = Daemon::spawn("live");
    let device = Device::new();

    let gateway = Gateway::start(&daemon.state_dir).await;
    assert_status(&gateway.approve(&device, 0).await, "200");
    std::fs::write(daemon.state_dir.join(PIN_FILE), "{broken")
        .unwrap_or_else(|e| panic!("corrupt: {e}"));
    assert_status(&gateway.approve(&device, 1).await, "503");
    assert_status(&gateway.approve(&Device::new(), 2).await, "503");
    assert_eq!(daemon.decisions(), 1);
    gateway.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_pin_lock_denies_instead_of_stalling_the_gateway() {
    let daemon = Daemon::spawn("locked");
    let device = Device::new();

    let gateway = Gateway::start(&daemon.state_dir).await;
    assert_status(&gateway.approve(&device, 0).await, "200");
    let holder = std::fs::File::options()
        .append(true)
        .open(daemon.state_dir.join("pins/p256.lock"))
        .unwrap_or_else(|e| panic!("open lock: {e}"));
    holder.lock().unwrap_or_else(|e| panic!("lock: {e}"));
    assert_status(&gateway.approve(&device, 1).await, "503");
    drop(holder);
    assert_status(&gateway.approve(&device, 1).await, "200");
    gateway.stop().await;
}

#[tokio::test]
async fn an_expired_pairing_gives_up_its_slot_when_the_pin_store_is_full() {
    // Fill all 4,096 slots. The daemon reports `old-0` as expired.
    let daemon = Daemon::spawn("full");
    let key = hex(Device::new().key.public_key().as_ref());
    let pins: Vec<String> = (0..4_096)
        .map(|i| format!(r#""old-{i}":{{"key":"{key}"}}"#))
        .collect();
    std::fs::create_dir_all(daemon.state_dir.join("pins")).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let pin_path = daemon.state_dir.join(PIN_FILE);
    std::fs::write(
        &pin_path,
        format!(r#"{{"version":1,"pins":{{{}}}}}"#, pins.join(",")),
    )
    .unwrap_or_else(|e| panic!("write: {e}"));
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&pin_path, std::fs::Permissions::from_mode(0o600))
            .unwrap_or_else(|e| panic!("chmod: {e}"));
    }

    let gateway = Gateway::start(&daemon.state_dir).await;
    assert_status(&gateway.approve(&Device::new(), 0).await, "200");
    gateway.stop().await;

    let stored = std::fs::read_to_string(daemon.state_dir.join(PIN_FILE))
        .unwrap_or_else(|e| panic!("read: {e}"));
    assert!(!stored.contains(r#""old-0""#), "expired entry was kept");
    assert!(stored.contains(r#""old-1""#), "unlisted entry was dropped");
}

#[tokio::test]
async fn signed_approvals_work_after_1000_pairings_via_paged_pair_list() {
    use srx_proto::{
        INLINE_PAYLOAD_CAP, PairListPageReq, PairListPageResp, ProtoError, encode_frame,
    };

    const TOTAL: usize = 1_050;
    const TARGET_IDX: usize = 1_040;
    const TARGET_TICKET: &str = "SRX-LASTPAGE";

    let mut pairs = Vec::with_capacity(TOTAL);
    for i in 0..TOTAL {
        let is_target = i == TARGET_IDX;
        pairs.push(PairedDeviceRecord {
            id: if is_target {
                DEVICE.to_owned()
            } else {
                format!("pair-{i:04}")
            },
            surface: "mobile".to_owned(),
            ticket_code: if is_target {
                TARGET_TICKET.to_owned()
            } else {
                format!("SRX-{i:08X}")
            },
            revoked: !is_target && i % 7 == 0,
            approved: is_target || i % 3 == 0,
            created_ns: 1_000_000 - i64::try_from(i).unwrap_or(0),
            expires_ns: if is_target { i64::MAX / 2 } else { 1 },
        });
    }

    // Reproduce the original failure: one unpaged reply exceeds INLINE_PAYLOAD_CAP (64 KiB).
    let unpaged = serde_json::to_vec(&pairs).unwrap_or_else(|e| panic!("unpaged encode: {e}"));
    assert!(
        unpaged.len() > INLINE_PAYLOAD_CAP,
        "expected unpaged 1,050-pairing list > 64 KiB, got {} bytes",
        unpaged.len()
    );
    let oversized_env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind: CMD_PAIR_LIST,
        body_bytes: unpaged,
        ext_bytes: Vec::new(),
    };
    assert!(matches!(
        encode_frame(
            SocketPlane::Client,
            FrameFlags::empty(),
            1,
            &oversized_env,
            false
        ),
        Err(ProtoError::InlineCapExceeded { .. })
    ));

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let state_dir = std::env::temp_dir().join(format!("srx-pp-{nanos}"));
    let _ = std::fs::remove_dir_all(&state_dir);
    std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let listener = std::os::unix::net::UnixListener::bind(state_dir.join("client.sock"))
        .unwrap_or_else(|e| panic!("bind uds: {e}"));
    let pairs_arc = Arc::new(Mutex::new(pairs));
    let decisions = Arc::new(AtomicUsize::new(0));
    let pairs_c = Arc::clone(&pairs_arc);
    let decisions_c = Arc::clone(&decisions);
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let pairs = Arc::clone(&pairs_c);
            let decisions = Arc::clone(&decisions_c);
            std::thread::spawn(move || {
                let mut stream = conn;
                let mut recv_seq = StreamSeqTracker::new();
                let Ok((_h, hello)) = read_wire_frame(&mut stream, true, &mut recv_seq) else {
                    return;
                };
                if hello.kind != KIND_CLIENT_HELLO {
                    return;
                }
                let server_hello = ServerHello {
                    negotiated: ProtoVersion::CURRENT,
                    daemon_nonce: [0x55u8; 32],
                    requires_reconnect_mac: false,
                    session_caps: 0,
                };
                let env = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: KIND_SERVER_HELLO,
                    body_bytes: postcard::to_allocvec(&server_hello).unwrap_or_default(),
                    ext_bytes: Vec::new(),
                };
                if write_wire_frame(
                    &mut stream,
                    SocketPlane::Client,
                    FrameFlags::empty(),
                    0,
                    &env,
                    true,
                )
                .is_err()
                    || read_wire_frame(&mut stream, true, &mut recv_seq).is_err()
                {
                    return;
                }
                let mut send_seq = 1u64;
                while let Ok((_h, env)) = read_wire_frame(&mut stream, false, &mut recv_seq) {
                    if env.kind == CMD_EVENTS_SUBSCRIBE {
                        return;
                    }
                    let body = match env.kind {
                        CMD_PAIR_LIST => {
                            let req: PairListPageReq =
                                serde_json::from_slice(&env.body_bytes).unwrap_or_default();
                            let limit = usize::try_from(req.limit.unwrap_or(128).clamp(1, 128))
                                .unwrap_or(128);
                            let all = pairs.lock().unwrap_or_else(|e| e.into_inner());
                            let start = match (req.after_created_ns, req.after_id.as_deref()) {
                                (Some(ns), Some(id)) => all
                                    .iter()
                                    .position(|p| {
                                        p.created_ns < ns
                                            || (p.created_ns == ns && p.id.as_str() < id)
                                    })
                                    .unwrap_or(all.len()),
                                _ => 0,
                            };
                            let end = (start + limit).min(all.len());
                            let slice = all[start..end].to_vec();
                            let has_more = end < all.len();
                            let (next_created_ns, next_id) = if has_more {
                                slice
                                    .last()
                                    .map(|p| (Some(p.created_ns), Some(p.id.clone())))
                                    .unwrap_or((None, None))
                            } else {
                                (None, None)
                            };
                            let resp = PairListPageResp {
                                items: slice,
                                next_created_ns,
                                next_id,
                                has_more,
                                total_count: all.len() as u64,
                            };
                            serde_json::to_vec(&resp).unwrap_or_default()
                        }
                        CMD_PAIR_REVOKE => {
                            let mut all = pairs.lock().unwrap_or_else(|e| e.into_inner());
                            if let Some(p) = all.iter_mut().find(|p| p.id == DEVICE) {
                                p.revoked = true;
                            }
                            b"{}".to_vec()
                        }
                        CMD_APPROVAL_LIST => {
                            let list: Vec<PendingApprovalRecord> = (0..2)
                                .map(|i| PendingApprovalRecord {
                                    id: format!("appr-{i}"),
                                    session_id: None,
                                    title: "paged".to_owned(),
                                    scope: "exec".to_owned(),
                                    status: "pending".to_owned(),
                                    created_ns: 0,
                                    decided_ns: None,
                                    thread_id: None,
                                    action_digest: None,
                                    action_risk: None,
                                    payload_blake3: None,
                                    assurance_ext: None,
                                })
                                .collect();
                            serde_json::to_vec(&list).unwrap_or_default()
                        }
                        CMD_APPROVAL_DECIDE => {
                            decisions.fetch_add(1, Ordering::SeqCst);
                            b"{\"status\":\"allowed\"}".to_vec()
                        }
                        _ => b"{}".to_vec(),
                    };
                    let reply = RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: env.kind,
                        body_bytes: body,
                        ext_bytes: Vec::new(),
                    };
                    if write_wire_frame(
                        &mut stream,
                        SocketPlane::Client,
                        FrameFlags::empty(),
                        send_seq,
                        &reply,
                        false,
                    )
                    .is_err()
                    {
                        return;
                    }
                    send_seq += 1;
                }
            });
        }
    });

    let gateway = Gateway::start(&state_dir).await;
    let device = Device::new();

    // 1. P-256 signed approval from the device on the final page succeeds.
    assert_status(&gateway.approve(&device, 0).await, "200");
    assert_eq!(decisions.load(Ordering::SeqCst), 1);

    // 2. Bearer auth via pairing ticket on the final page succeeds and redacts tickets.
    let get_req = format!(
        "GET /api/v1/pairs HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {TARGET_TICKET}\r\nConnection: close\r\n\r\n"
    );
    let mut stream = TcpStream::connect(("127.0.0.1", gateway.port))
        .await
        .unwrap_or_else(|e| panic!("connect: {e}"));
    stream
        .write_all(get_req.as_bytes())
        .await
        .unwrap_or_else(|e| panic!("write: {e}"));
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw).await;
    let resp_str = String::from_utf8_lossy(&raw);
    assert_status(&resp_str, "200");
    let body_idx = resp_str
        .find("\r\n\r\n")
        .unwrap_or_else(|| panic!("missing HTTP body separator"));
    let list: Vec<PairedDeviceRecord> = serde_json::from_str(&resp_str[body_idx + 4..])
        .unwrap_or_else(|e| panic!("invalid GET /api/v1/pairs JSON: {e}"));
    assert_eq!(list.len(), TOTAL);
    assert!(list.iter().any(|p| p.id == DEVICE));
    assert!(list.iter().all(|p| p.ticket_code == "[redacted]"));

    // 3. Revoking the device blocks subsequent signed approvals across 1,050 paged entries.
    let revoke = gateway
        .post(
            "/api/v1/pairs/revoke",
            &format!(r#"{{"device_id":"{DEVICE}"}}"#),
        )
        .await;
    assert_status(&revoke, "200");
    assert_status(&gateway.approve(&device, 1).await, "403");
    assert_eq!(decisions.load(Ordering::SeqCst), 1);

    gateway.stop().await;
    let _ = std::fs::remove_dir_all(&state_dir);
}
