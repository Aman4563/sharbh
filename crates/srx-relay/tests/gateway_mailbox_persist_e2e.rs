#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live loopback HTTP persistence E2E test verifying `srx-relay` `serve_gateway` backs
//! `/api/v1/identity/mailbox/*` with `14 d` `0600` `SegmentedMailboxStore` across restarts.

use srx_relay::{BlindMailboxEnvelope, GatewayConfig, serve_gateway};
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-rly-mb-{tag}-{}-{}",
        std::process::id(),
        nanos % 1_000_000_000
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
    dir
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

async fn http_json(
    addr: SocketAddr,
    method: &str,
    path: &str,
    token: &str,
    body: Option<&serde_json::Value>,
) -> (u16, serde_json::Value) {
    let mut stream = TcpStream::connect(addr)
        .await
        .unwrap_or_else(|e| panic!("connect {addr}: {e}"));
    let payload = body
        .map(|v| serde_json::to_vec(v).unwrap_or_else(|e| panic!("encode json: {e}")))
        .unwrap_or_default();
    let req = if payload.is_empty() {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {token}\r\nConnection: close\r\n\r\n"
        )
    } else {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len()
        )
    };
    stream
        .write_all(req.as_bytes())
        .await
        .unwrap_or_else(|e| panic!("write head: {e}"));
    if !payload.is_empty() {
        stream
            .write_all(&payload)
            .await
            .unwrap_or_else(|e| panic!("write body: {e}"));
    }
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .await
        .unwrap_or_else(|e| panic!("read resp: {e}"));
    let text = String::from_utf8_lossy(&raw);
    let (head, resp_body) = text
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("malformed HTTP response: {text}"));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let json = serde_json::from_str(resp_body)
        .unwrap_or_else(|e| panic!("decode json '{resp_body}': {e}"));
    (status, json)
}

async fn start_gateway(
    state_dir: PathBuf,
    token: &str,
) -> (SocketAddr, Arc<Notify>, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let addr = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("local_addr: {e}"));
    let shutdown = Arc::new(Notify::new());
    let cfg = GatewayConfig {
        listen_addr: addr.to_string(),
        state_dir,
        bearer_token: Some(token.to_owned()),
        allow_lan: false,
        allowed_origin: None,
    };
    let stop = Arc::clone(&shutdown);
    let task = tokio::spawn(async move {
        let _ = serve_gateway(cfg, listener, stop).await;
    });
    (addr, shutdown, task)
}

#[tokio::test]
async fn gateway_mailbox_persists_across_restarts_with_0600_segments() {
    let state_dir = temp_dir("persist");
    let token = "tok-mailbox-persist-test";
    let recipient_hex = hex_lower(&[0x42u8; 32]);
    let sender_hex = hex_lower(&[0x99u8; 32]);
    let env_id_hex = hex_lower(&[0xABu8; 16]);
    let padded = BlindMailboxEnvelope::new_padded(
        [0xABu8; 16],
        [0x42u8; 32],
        [0x99u8; 32],
        1,
        br#"{"hello":"world"}"#,
    )
    .unwrap_or_else(|e| panic!("pad ciphertext: {e}"))
    .mls_ciphertext;
    assert_eq!(padded.len(), 4096);
    let ct_hex = hex_lower(&padded);

    // Instance #1: verify persistent mode and deposit with 14 d TTL.
    {
        let (addr, stop, task) = start_gateway(state_dir.clone(), token).await;
        let (st, status) =
            http_json(addr, "GET", "/api/v1/identity/mailbox/status", token, None).await;
        assert_eq!(st, 200);
        assert_eq!(
            status
                .get("persistent")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
        assert_eq!(
            status
                .get("pending_envelopes")
                .and_then(serde_json::Value::as_u64),
            Some(0)
        );

        let dep = serde_json::json!({
            "envelope_id_hex": env_id_hex,
            "recipient_node_id_hex": recipient_hex,
            "sender_node_id_hex": sender_hex,
            "ttl_secs": 1_209_600u64,
            "ciphertext_hex": ct_hex,
        });
        let (ds, dj) = http_json(
            addr,
            "POST",
            "/api/v1/identity/mailbox/deposit",
            token,
            Some(&dep),
        )
        .await;
        assert_eq!(ds, 200, "deposit failed: {dj}");
        assert_eq!(
            dj.get("accepted").and_then(serde_json::Value::as_bool),
            Some(true)
        );

        stop.notify_waiters();
        let _ = task.await;
    }

    // Confirm segment file(s) exist on disk with mode 0600.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mb_dir = state_dir.join("mailbox");
        let mut found = 0usize;
        for entry in fs::read_dir(&mb_dir).unwrap_or_else(|e| panic!("readdir mailbox: {e}")) {
            let entry = entry.unwrap_or_else(|e| panic!("entry: {e}"));
            let meta = fs::metadata(entry.path()).unwrap_or_else(|e| panic!("stat seg: {e}"));
            if meta.is_file() {
                assert_eq!(meta.permissions().mode() & 0o777, 0o600);
                found += 1;
            }
        }
        assert!(found >= 1, "expected at least one 0600 segment file");
    }

    // Instance #2: peek returns exact envelope, then ack removes it durably.
    {
        let (addr, stop, task) = start_gateway(state_dir.clone(), token).await;
        let peek_req = serde_json::json!({
            "recipient_node_id_hex": recipient_hex,
            "after_seq": 0,
            "limit": 16,
        });
        let (ps, pj) = http_json(
            addr,
            "POST",
            "/api/v1/identity/mailbox/peek",
            token,
            Some(&peek_req),
        )
        .await;
        assert_eq!(ps, 200, "peek failed: {pj}");
        let envs = pj
            .get("envelopes")
            .and_then(serde_json::Value::as_array)
            .unwrap_or_else(|| panic!("missing envelopes array"));
        assert_eq!(envs.len(), 1);
        assert_eq!(
            envs[0]
                .get("envelope_id_hex")
                .and_then(serde_json::Value::as_str),
            Some(env_id_hex.as_str())
        );
        assert_eq!(
            envs[0]
                .get("ciphertext_hex")
                .and_then(serde_json::Value::as_str),
            Some(ct_hex.as_str())
        );

        let ack_req = serde_json::json!({
            "recipient_node_id_hex": recipient_hex,
            "envelope_ids_hex": [env_id_hex],
        });
        let (as_, aj) = http_json(
            addr,
            "POST",
            "/api/v1/identity/mailbox/ack",
            token,
            Some(&ack_req),
        )
        .await;
        assert_eq!(as_, 200, "ack failed: {aj}");
        assert_eq!(aj.get("acked").and_then(serde_json::Value::as_u64), Some(1));

        stop.notify_waiters();
        let _ = task.await;
    }

    // Instance #3: envelope remains gone after restart.
    {
        let (addr, stop, task) = start_gateway(state_dir.clone(), token).await;
        let peek_req = serde_json::json!({
            "recipient_node_id_hex": recipient_hex,
            "after_seq": 0,
            "limit": 16,
        });
        let (ps, pj) = http_json(
            addr,
            "POST",
            "/api/v1/identity/mailbox/peek",
            token,
            Some(&peek_req),
        )
        .await;
        assert_eq!(ps, 200);
        assert_eq!(
            pj.get("envelopes")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(0)
        );
        let (st, status) =
            http_json(addr, "GET", "/api/v1/identity/mailbox/status", token, None).await;
        assert_eq!(st, 200);
        assert_eq!(
            status
                .get("pending_envelopes")
                .and_then(serde_json::Value::as_u64),
            Some(0)
        );

        stop.notify_waiters();
        let _ = task.await;
    }

    let _ = fs::remove_dir_all(&state_dir);
}
