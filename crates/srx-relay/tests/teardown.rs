//! Dropping the gateway future releases its daemon event subscription.
#![cfg(unix)]

use srx_proto::{
    CMD_EVENTS_SUBSCRIBE, FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion,
    RpcEnvelope, ServerHello, SocketPlane, StreamSeqTracker, read_wire_frame, write_wire_frame,
};
use srx_relay::{GatewayConfig, serve_gateway};
use std::io::Read;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use tokio::sync::Notify;

/// Accepts one subscription, reports it, then reports the peer's close.
fn serve_subscription(mut stream: UnixStream, events: &Sender<&'static str>) -> Option<()> {
    let mut seq = StreamSeqTracker::new();
    let (_h, hello) = read_wire_frame(&mut stream, true, &mut seq).ok()?;
    (hello.kind == KIND_CLIENT_HELLO).then_some(())?;
    let server_hello = ServerHello {
        negotiated: ProtoVersion::CURRENT,
        daemon_nonce: [0x45u8; 32],
        requires_reconnect_mac: false,
        session_caps: 0,
    };
    let reply = |stream: &mut UnixStream, kind, flags, n, body_bytes, handshake| {
        let env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind,
            body_bytes,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(stream, SocketPlane::Client, flags, n, &env, handshake).ok()
    };
    reply(
        &mut stream,
        KIND_SERVER_HELLO,
        FrameFlags::empty(),
        0,
        postcard::to_allocvec(&server_hello).ok()?,
        true,
    )?;
    read_wire_frame(&mut stream, true, &mut seq).ok()?;
    let (_h, env) = read_wire_frame(&mut stream, false, &mut seq).ok()?;
    (env.kind == CMD_EVENTS_SUBSCRIBE).then_some(())?;
    reply(
        &mut stream,
        CMD_EVENTS_SUBSCRIBE,
        FrameFlags::RESPONSE,
        1,
        b"{}".to_vec(),
        false,
    )?;
    events.send("subscribed").ok()?;
    let mut sink = [0u8; 256];
    while matches!(stream.read(&mut sink), Ok(n) if n > 0) {}
    events.send("closed").ok()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dropping_the_gateway_closes_the_event_subscription() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let state_dir = std::env::temp_dir().join(format!("srx-teardown-{nanos}"));
    std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let uds = UnixListener::bind(state_dir.join("client.sock"))
        .unwrap_or_else(|e| panic!("bind uds: {e}"));
    let (events_tx, events) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for conn in uds.incoming().flatten() {
            let events_tx = events_tx.clone();
            std::thread::spawn(move || serve_subscription(conn, &events_tx));
        }
    });

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind http: {e}"));
    let mut cfg = GatewayConfig::loopback(state_dir.clone());
    cfg.listen_addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .to_string();
    cfg.bearer_token = Some("teardown-tok".to_owned());
    let shutdown = Arc::new(Notify::new());
    let gateway = tokio::spawn(serve_gateway(cfg, listener, Arc::clone(&shutdown)));
    let wait = Duration::from_secs(5);
    assert_eq!(events.recv_timeout(wait), Ok("subscribed"));

    // Abort without a shutdown notification, as a failed caller does.
    gateway.abort();
    let outcome = events.recv_timeout(wait);
    // Release the reader before the assert, so a failure cannot hang the runtime.
    shutdown.notify_waiters();
    let _ = std::fs::remove_dir_all(&state_dir);
    assert_eq!(outcome, Ok("closed"));
}
