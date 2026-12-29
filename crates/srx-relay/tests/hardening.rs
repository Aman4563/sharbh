#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening tests for bounded hub/SSE/SNI state, pairing rate limiting, and blind mailbox.

use ed25519_dalek::SigningKey;
use srx_relay::{
    BlindMailbox, BlindMailboxEnvelope, BlindTlsRelayServer, InMemoryRelayHub,
    MAX_DEVICE_QUEUE_LEN, MAX_MAILBOX_CIPHERTEXT_BYTES, MAX_SNI_ROUTES, MAX_SSE_SUBSCRIBERS,
    PairingRateLimiter, PushEventKind, RelayConfig, RelayError, RelayPushTransport, SseFanoutHub,
    seal_push_box,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

#[tokio::test]
async fn hub_purges_expired_boxes_and_enforces_device_queue_cap()
-> Result<(), Box<dyn std::error::Error>> {
    let clock = Arc::new(AtomicI64::new(1_000));
    let clock_ref = Arc::clone(&clock);
    let hub =
        InMemoryRelayHub::with_clock(1024, Arc::new(move || clock_ref.load(Ordering::SeqCst)));
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let aead_key = [3u8; 32];
    let device_id = [9u8; 16];

    for i in 0..MAX_DEVICE_QUEUE_LEN {
        let seq = (i + 1) as u64;
        let mut box_id = [0u8; 16];
        box_id[..8].copy_from_slice(&seq.to_le_bytes());
        let mut nonce = [0u8; 12];
        nonce[..8].copy_from_slice(&seq.to_le_bytes());
        let pb = seal_push_box(
            box_id,
            device_id,
            &sk,
            &aead_key,
            nonce,
            2_000,
            PushEventKind::Turn,
            b"ok",
        )?;
        hub.enqueue_push_box(device_id, &pb).await?;
    }

    // Queue at capacity rejects next box.
    let overflow = seal_push_box(
        [0xFF; 16],
        device_id,
        &sk,
        &aead_key,
        [0xFF; 12],
        2_000,
        PushEventKind::Turn,
        b"overflow",
    )?;
    assert_eq!(
        hub.enqueue_push_box(device_id, &overflow).await,
        Err(RelayError::BackpressureExceeded)
    );

    // Advance clock past TTL -> purge frees all slots.
    clock.store(3_000, Ordering::SeqCst);
    assert_eq!(hub.purge_expired().await, MAX_DEVICE_QUEUE_LEN);

    let fresh = seal_push_box(
        [0xFE; 16],
        device_id,
        &sk,
        &aead_key,
        [0xFE; 12],
        5_000,
        PushEventKind::Turn,
        b"fresh",
    )?;
    hub.enqueue_push_box(device_id, &fresh).await?;
    assert_eq!(hub.queued_for_device(device_id).await.len(), 1);
    Ok(())
}

#[test]
fn sse_fanout_hub_prunes_disconnected_and_enforces_subscriber_cap()
-> Result<(), Box<dyn std::error::Error>> {
    let mut hub = SseFanoutHub::new(16);
    let mut first = 0u64;
    for i in 0..MAX_SSE_SUBSCRIBERS {
        let id = hub.try_subscribe()?;
        if i == 0 {
            first = id;
        }
    }
    assert_eq!(hub.live_subscriber_count(), MAX_SSE_SUBSCRIBERS);
    assert_eq!(hub.try_subscribe(), Err(RelayError::BackpressureExceeded));

    // Unsubscribing frees one slot.
    assert!(hub.unsubscribe(first));
    let _replacement = hub.try_subscribe()?;

    // Oversized frame disconnects all slow subscribers, allowing clean re-subscribe.
    let evicted = hub.broadcast(1, b"this payload definitely exceeds 16 bytes");
    assert_eq!(evicted.len(), MAX_SSE_SUBSCRIBERS);
    assert_eq!(hub.live_subscriber_count(), 0);
    let _after_prune = hub.try_subscribe()?;
    assert_eq!(hub.live_subscriber_count(), 1);
    Ok(())
}

#[test]
fn pairing_rate_limiter_enforces_per_client_window_and_resets_after_expiry()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(PairingRateLimiter::new(0, 1_000).is_err());
    assert!(PairingRateLimiter::new(2, 0).is_err());

    let mut limiter = PairingRateLimiter::new(2, 100)?;
    assert!(limiter.check_and_record("", 0).is_err());
    limiter.check_and_record("192.0.2.1", 10)?;
    limiter.check_and_record("192.0.2.1", 20)?;
    assert_eq!(
        limiter.check_and_record("192.0.2.1", 30),
        Err(RelayError::BackpressureExceeded)
    );
    // Distinct client has independent quota.
    limiter.check_and_record("192.0.2.2", 30)?;
    // Window reset restores quota.
    limiter.check_and_record("192.0.2.1", 110)?;
    Ok(())
}

#[test]
fn blind_mailbox_enforces_ttl_dedup_size_cap_and_drain_once()
-> Result<(), Box<dyn std::error::Error>> {
    let mut mb = BlindMailbox::new();
    let rcpt = [1u8; 32];
    let sender = [2u8; 32];

    // Empty and oversized ciphertext rejected.
    assert!(matches!(
        mb.deposit(
            BlindMailboxEnvelope {
                envelope_id: [1u8; 16],
                recipient_node_id: rcpt,
                sender_node_id: sender,
                expires_ns: 500,
                mls_ciphertext: Vec::new(),
            },
            100
        ),
        Err(RelayError::ConfigInvalid { .. })
    ));
    assert!(matches!(
        mb.deposit(
            BlindMailboxEnvelope {
                envelope_id: [2u8; 16],
                recipient_node_id: rcpt,
                sender_node_id: sender,
                expires_ns: 500,
                mls_ciphertext: vec![0xAA; MAX_MAILBOX_CIPHERTEXT_BYTES + 1],
            },
            100
        ),
        Err(RelayError::PushBoxTooLarge { .. })
    ));

    // Expired deposit rejected.
    assert_eq!(
        mb.deposit(
            BlindMailboxEnvelope {
                envelope_id: [3u8; 16],
                recipient_node_id: rcpt,
                sender_node_id: sender,
                expires_ns: 100,
                mls_ciphertext: vec![1, 2, 3],
            },
            100
        ),
        Err(RelayError::NonceReplayed)
    );

    // Valid deposit, duplicate rejection, drain once.
    let env = BlindMailboxEnvelope {
        envelope_id: [4u8; 16],
        recipient_node_id: rcpt,
        sender_node_id: sender,
        expires_ns: 500,
        mls_ciphertext: vec![0xDE, 0xAD, 0xBE, 0xEF],
    };
    mb.deposit(env.clone(), 100)?;
    assert_eq!(mb.deposit(env, 100), Err(RelayError::NonceReplayed));
    assert_eq!(mb.pending_count(), 1);

    let drained = mb.fetch_and_drain(rcpt, 200);
    assert_eq!(drained.len(), 1);
    assert!(mb.fetch_and_drain(rcpt, 200).is_empty());
    assert_eq!(mb.pending_count(), 0);
    Ok(())
}

#[tokio::test]
async fn sni_router_enforces_max_routes_and_supports_route_removal()
-> Result<(), Box<dyn std::error::Error>> {
    let server = BlindTlsRelayServer::new(RelayConfig::default())?;
    let target = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 9443);

    for i in 0..MAX_SNI_ROUTES {
        let host = format!("r{i}.srx.local");
        server.register_route(&host, target).await?;
    }
    assert_eq!(server.route_count().await, MAX_SNI_ROUTES);
    assert_eq!(
        server.register_route("overflow.srx.local", target).await,
        Err(RelayError::BackpressureExceeded)
    );
    // Updating existing route succeeds at cap.
    server.register_route("r0.srx.local", target).await?;

    assert!(server.remove_route("r0.srx.local").await);
    assert!(!server.remove_route("r0.srx.local").await);
    server
        .register_route("replacement.srx.local", target)
        .await?;
    assert_eq!(server.route_count().await, MAX_SNI_ROUTES);
    Ok(())
}

#[tokio::test]
async fn relay_config_proxy_gateway_and_mailbox_hardening() -> Result<(), Box<dyn std::error::Error>>
{
    use srx_proto::EgressTier;
    use srx_relay::{GatewayConfig, connect_via_http_proxy, connect_via_socks5_domain};

    // Upper bounds on RelayConfig.
    let bad_ttl = RelayConfig {
        mailbox_ttl_days: 15,
        ..RelayConfig::default()
    };
    assert!(bad_ttl.validate().is_err());
    let bad_streams = RelayConfig {
        max_streams_per_tenant: 10_001,
        ..RelayConfig::default()
    };
    assert!(bad_streams.validate().is_err());
    let bad_bw = RelayConfig {
        max_bandwidth_mbps: 100_001,
        ..RelayConfig::default()
    };
    assert!(bad_bw.validate().is_err());

    #[cfg(unix)]
    {
        let dir = std::env::temp_dir().join(format!("srx-relay-hard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let real = dir.join("real.toml");
        let link = dir.join("link.toml");
        std::fs::write(&real, b"config_version = 1\n")?;
        std::os::unix::fs::symlink(&real, &link)?;
        assert!(RelayConfig::load_file(&link).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // Proxy target host smuggling & non-ASCII/BiDi/dot-dot rejected before dial.
    let dummy: SocketAddr = "127.0.0.1:9".parse()?;
    for bad_host in ["evil.com:80", "bad..host", "bad\u{202E}host", "-dash.local"] {
        assert!(
            connect_via_http_proxy(EgressTier::InternetRelay, dummy, bad_host, 443)
                .await
                .is_err(),
            "expected http proxy reject: {bad_host}"
        );
        assert!(
            connect_via_socks5_domain(EgressTier::InternetRelay, dummy, bad_host, 443)
                .await
                .is_err(),
            "expected socks5 reject: {bad_host}"
        );
    }

    // GatewayConfig bearer_token hardening.
    for bad_tok in [
        "tok\r\ninjected".to_owned(),
        "tok\u{202E}bidi".to_owned(),
        "t".repeat(513),
        " padded ".to_owned(),
    ] {
        let mut gw = GatewayConfig::loopback(std::env::temp_dir());
        gw.bearer_token = Some(bad_tok);
        assert!(gw.validate().is_err());
    }

    // BlindMailbox rejects zero envelope_id / recipient_node_id / sender_node_id.
    let mut mb = BlindMailbox::new();
    let valid_env = BlindMailboxEnvelope {
        envelope_id: [1u8; 16],
        recipient_node_id: [2u8; 32],
        sender_node_id: [3u8; 32],
        expires_ns: 500,
        mls_ciphertext: vec![9u8; 8],
    };
    assert!(
        mb.deposit(
            BlindMailboxEnvelope {
                envelope_id: [0u8; 16],
                ..valid_env.clone()
            },
            100
        )
        .is_err()
    );
    assert!(
        mb.deposit(
            BlindMailboxEnvelope {
                recipient_node_id: [0u8; 32],
                ..valid_env.clone()
            },
            100
        )
        .is_err()
    );
    assert!(
        mb.deposit(
            BlindMailboxEnvelope {
                sender_node_id: [0u8; 32],
                ..valid_env
            },
            100
        )
        .is_err()
    );
    Ok(())
}

fn build_client_hello_with_extensions(ext: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(64 + ext.len());
    body.extend_from_slice(&[0x03, 0x03]);
    body.extend_from_slice(&[0xAA; 32]);
    body.push(0x00);
    body.extend_from_slice(&2u16.to_be_bytes());
    body.extend_from_slice(&[0x13, 0x01]);
    body.push(0x01);
    body.push(0x00);
    body.extend_from_slice(&(ext.len() as u16).to_be_bytes());
    body.extend_from_slice(ext);

    let hs_len = body.len();
    let mut hs = Vec::with_capacity(4 + hs_len);
    hs.push(0x01);
    hs.push(((hs_len >> 16) & 0xff) as u8);
    hs.push(((hs_len >> 8) & 0xff) as u8);
    hs.push((hs_len & 0xff) as u8);
    hs.extend_from_slice(&body);

    let mut record = Vec::with_capacity(5 + hs.len());
    record.push(0x16);
    record.extend_from_slice(&[0x03, 0x01]);
    record.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    record.extend_from_slice(&hs);
    record
}

fn sni_ext_bytes(names: &[&str]) -> Vec<u8> {
    let mut list = Vec::new();
    for name in names {
        let nb = name.as_bytes();
        list.push(0x00);
        list.extend_from_slice(&(nb.len() as u16).to_be_bytes());
        list.extend_from_slice(nb);
    }
    let mut ext = Vec::with_capacity(6 + list.len());
    ext.extend_from_slice(&0x0000u16.to_be_bytes());
    ext.extend_from_slice(&((2 + list.len()) as u16).to_be_bytes());
    ext.extend_from_slice(&(list.len() as u16).to_be_bytes());
    ext.extend_from_slice(&list);
    ext
}

#[tokio::test]
async fn deep_sni_proxy_config_gateway_and_bridge_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::EgressTier;
    use srx_relay::{
        BotBridgeEvent, BotBridgePlatform, BridgeConfig, GatewayConfig, connect_via_http_proxy,
        connect_via_socks5_domain, parse_client_hello_sni, serve_gateway, validate_sni_hostname,
    };
    use std::path::PathBuf;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::Notify;

    // Secret prefixes rejected; "node.asia" remains valid (case-sensitive ASIA).
    assert!(validate_sni_hostname("node.asia").is_ok());
    for secret_host in [
        "github_pat_abc.srx.local",
        "whsec_abc.srx.local",
        "sk_live_abc.srx.local",
        "rk_live_abc.srx.local",
        "gho_abc.srx.local",
        "aizasy123.srx.local",
    ] {
        assert!(
            validate_sni_hostname(secret_host).is_err(),
            "expected SNI reject for {secret_host}"
        );
    }

    // Duplicate 0x0000 SNI extension rejected.
    let mut dup_ext = sni_ext_bytes(&["a.srx.local"]);
    dup_ext.extend_from_slice(&sni_ext_bytes(&["b.srx.local"]));
    assert!(parse_client_hello_sni(&build_client_hello_with_extensions(&dup_ext)).is_err());

    // Duplicate host_name entry inside one SNI extension rejected.
    let dup_name = sni_ext_bytes(&["a.srx.local", "b.srx.local"]);
    assert!(parse_client_hello_sni(&build_client_hello_with_extensions(&dup_name)).is_err());

    // Non-canonical numeric IPv4 proxy targets rejected.
    let dummy: SocketAddr = "127.0.0.1:9".parse()?;
    for bad_ip in [
        "2130706433",
        "0x7f.0.0.1",
        "0177.0.0.1",
        "127.1",
        "127.0.0.999",
    ] {
        assert!(
            connect_via_http_proxy(EgressTier::InternetRelay, dummy, bad_ip, 443)
                .await
                .is_err(),
            "expected http proxy reject for {bad_ip}"
        );
        assert!(
            connect_via_socks5_domain(EgressTier::InternetRelay, dummy, bad_ip, 443)
                .await
                .is_err(),
            "expected socks5 reject for {bad_ip}"
        );
    }

    // RelayConfig::load_file rejects parent traversal and BiDi paths.
    assert!(RelayConfig::load_file(std::path::Path::new("../relay.toml")).is_err());
    assert!(RelayConfig::load_file(std::path::Path::new("bad\u{202E}relay.toml")).is_err());

    // GatewayConfig rejects bad state_dir and malformed origins.
    for bad_dir in [
        PathBuf::new(),
        PathBuf::from("../state"),
        PathBuf::from("state\u{202E}dir"),
    ] {
        let gw = GatewayConfig::loopback(bad_dir);
        assert!(gw.validate().is_err());
    }
    for bad_origin in [
        "http://evil:0",
        "https://[::1%lo0]:8443",
        "https://bad\u{202E}origin.example",
        "https://evil.com\"quote",
    ] {
        let mut gw = GatewayConfig::loopback(std::env::temp_dir());
        gw.allowed_origin = Some(bad_origin.to_owned());
        assert!(
            gw.validate().is_err(),
            "expected origin reject: {bad_origin}"
        );
    }

    // Live serve_gateway rejects smuggling headers, >128 headers, >64 query params, and BiDi WS session_id.
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let shutdown = Arc::new(Notify::new());
    let mut gw = GatewayConfig::loopback(std::env::temp_dir());
    gw.bearer_token = Some("secret-tok-123".to_owned());
    let srv_stop = Arc::clone(&shutdown);
    let srv_task = tokio::spawn(async move { serve_gateway(gw, listener, srv_stop).await });

    async fn send_raw(addr: SocketAddr, req: &str) -> Result<String, Box<dyn std::error::Error>> {
        let mut stream = TcpStream::connect(addr).await?;
        stream.write_all(req.as_bytes()).await?;
        let mut buf = vec![0u8; 4096];
        let n = stream.read(&mut buf).await?;
        Ok(String::from_utf8_lossy(&buf[..n]).into_owned())
    }

    let r1 = send_raw(
        addr,
        "GET /api/v1/health HTTP/1.1\r\nHost : 127.0.0.1\r\n\r\n",
    )
    .await?;
    assert!(r1.starts_with("HTTP/1.1 400"), "got: {r1}");

    let mut many_hdrs = String::from("GET /api/v1/health HTTP/1.1\r\nHost: 127.0.0.1\r\n");
    for i in 0..129 {
        many_hdrs.push_str(&format!("X-H-{i}: v\r\n"));
    }
    many_hdrs.push_str("\r\n");
    let r2 = send_raw(addr, &many_hdrs).await?;
    assert!(r2.starts_with("HTTP/1.1 400"), "got: {r2}");

    let mut many_q = String::from("GET /api/v1/health?");
    for i in 0..65 {
        if i > 0 {
            many_q.push('&');
        }
        many_q.push_str(&format!("k{i}=v{i}"));
    }
    many_q.push_str(" HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    let r3 = send_raw(addr, &many_q).await?;
    assert!(r3.starts_with("HTTP/1.1 400"), "got: {r3}");

    let ws_req = concat!(
        "GET /api/v1/sessions/ws?id=sess%E2%80%AE1&token=secret-tok-123 HTTP/1.1\r\n",
        "Host: 127.0.0.1\r\n",
        "Upgrade: websocket\r\n",
        "Connection: Upgrade\r\n",
        "Sec-WebSocket-Version: 13\r\n",
        "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
    );
    let r4 = send_raw(addr, ws_req).await?;
    assert!(r4.starts_with("HTTP/1.1 400"), "got: {r4}");

    shutdown.notify_waiters();
    let _ = srv_task.await?;

    // BridgeConfig and BotBridgeEvent reject BiDi and query/fragment smuggling.
    let mut b_cfg = BridgeConfig::loopback(EgressTier::InternetRelay);
    b_cfg.relay_upstream = Some(("relay.example?x=1".to_owned(), 443));
    assert!(b_cfg.validate().is_err());
    b_cfg.relay_upstream = Some(("relay\u{202E}.example".to_owned(), 443));
    assert!(b_cfg.validate().is_err());
    b_cfg.relay_upstream = None;
    b_cfg.state_dir = Some(PathBuf::from("state\u{202E}dir"));
    assert!(b_cfg.validate().is_err());

    let bad_ev = BotBridgeEvent {
        event_id: "ev\u{202E}1".to_owned(),
        platform: BotBridgePlatform::Slack,
        bot_id: "bot-1".to_owned(),
        channel_id: "chan-1".to_owned(),
        sender_id: "user-1".to_owned(),
        timestamp_secs: 1,
        payload_json: "{}".to_owned(),
        hmac_hex: "aa".to_owned(),
    };
    assert!(bad_ev.validate().is_err());

    Ok(())
}

#[tokio::test]
async fn reconciled_relay_unique_hardening_guards() -> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::EgressTier;
    use srx_relay::{
        BotBridgeEvent, BotBridgePlatform, BridgeConfig, BridgeResponse, GatewayConfig,
        connect_via_http_proxy, connect_via_socks5_domain, parse_host_port, seal_push_box_x25519,
        serve_bridge, serve_gateway, validate_sni_hostname, verify_push_box_envelope,
    };
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::Notify;

    // 1. RelayConfig::parse_toml rejects oversized and invisible-format TOML.
    assert!(RelayConfig::parse_toml("config_version = 1\n# \u{200B}\n").is_err());
    assert!(RelayConfig::parse_toml(&"a".repeat(64 * 1024 + 1)).is_err());

    // 2. Proxy port-0, label bounds, SOCKS5 bracketed IPv6, and HTTP response NUL.
    let zero_proxy: SocketAddr = "127.0.0.1:0".parse()?;
    assert!(
        connect_via_http_proxy(EgressTier::InternetRelay, zero_proxy, "example.com", 443)
            .await
            .is_err()
    );
    assert!(
        connect_via_socks5_domain(EgressTier::InternetRelay, zero_proxy, "example.com", 443)
            .await
            .is_err()
    );
    let dummy: SocketAddr = "127.0.0.1:9".parse()?;
    assert!(
        connect_via_socks5_domain(EgressTier::InternetRelay, dummy, "[::1]", 443)
            .await
            .is_err()
    );
    let long_label = format!("{}.example.com", "a".repeat(64));
    for bad in [long_label.as_str(), "a.-b.com", "a.b-.com"] {
        assert!(
            connect_via_http_proxy(EgressTier::InternetRelay, dummy, bad, 443)
                .await
                .is_err()
        );
    }
    let nul_listener = TcpListener::bind("127.0.0.1:0").await?;
    let nul_addr = nul_listener.local_addr()?;
    tokio::spawn(async move {
        if let Ok((mut s, _)) = nul_listener.accept().await {
            let mut buf = [0u8; 256];
            let _ = s.read(&mut buf).await;
            let _ = s.write_all(b"HTTP/1.1 200 OK\0\r\n\r\n").await;
        }
    });
    assert!(
        connect_via_http_proxy(EgressTier::InternetRelay, nul_addr, "example.com", 443)
            .await
            .is_err()
    );

    // 3. SNI rejects literal IPv4 and port-0 route target.
    assert!(validate_sni_hostname("127.0.0.1").is_err());
    let sni_srv = BlindTlsRelayServer::new(RelayConfig::default())?;
    assert!(
        sni_srv
            .register_route(
                "ok.srx.local",
                SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0)
            )
            .await
            .is_err()
    );

    // 4. Gateway rejects symlink state_dir, semicolon origin, POST CSRF, .. & // targets,
    //    duplicate Sec-Fetch-Site, non-ASCII header value, and invalid WS UTF-8 (1007).
    let mut semi_gw = GatewayConfig::loopback(std::env::temp_dir());
    semi_gw.allowed_origin = Some("https://app.example;evil".to_owned());
    assert!(semi_gw.validate().is_err());
    #[cfg(unix)]
    {
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::time::{SystemTime, UNIX_EPOCH};

        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("srx-gw-sym2-{}-{nanos}-{seq}", std::process::id()));
        let real = dir.join("real");
        let link = dir.join("link");
        std::fs::create_dir_all(&real)?;
        std::os::unix::fs::symlink(&real, &link)?;
        assert!(GatewayConfig::loopback(link).validate().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    let gw_listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = gw_listener.local_addr()?.port();
    let mut gw = GatewayConfig::loopback(std::env::temp_dir());
    gw.listen_addr = format!("127.0.0.1:{port}");
    gw.bearer_token = Some("secret-tok".to_owned());
    let gw_stop = Arc::new(Notify::new());
    let gw_task = tokio::spawn(serve_gateway(gw, gw_listener, Arc::clone(&gw_stop)));

    async fn http_req(port: u16, raw: &str) -> String {
        let Ok(mut s) = TcpStream::connect(("127.0.0.1", port)).await else {
            return String::new();
        };
        let _ = s.write_all(raw.as_bytes()).await;
        let mut buf = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(2), s.read_to_end(&mut buf)).await;
        String::from_utf8_lossy(&buf).into_owned()
    }

    let csrf = http_req(
        port,
        "POST /api/v1/runs HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer secret-tok\r\nOrigin: https://evil.example\r\nContent-Length: 2\r\n\r\n{}",
    )
    .await;
    assert!(csrf.starts_with("HTTP/1.1 403 Forbidden"), "csrf={csrf}");

    for target in ["/api/v1/../health", "/api//v1/health"] {
        let resp = http_req(
            port,
            &format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n"),
        )
        .await;
        assert!(resp.starts_with("HTTP/1.1 400 Bad Request"));
    }
    let dup_sfs = http_req(
        port,
        "GET /api/v1/health HTTP/1.1\r\nHost: localhost\r\nSec-Fetch-Site: same-origin\r\nSec-Fetch-Site: cross-site\r\n\r\n",
    )
    .await;
    assert!(dup_sfs.starts_with("HTTP/1.1 400 Bad Request"));
    let non_ascii_hdr = http_req(
        port,
        "GET /api/v1/health HTTP/1.1\r\nHost: localhost\r\nX-Test: bad\u{202E}val\r\n\r\n",
    )
    .await;
    assert!(non_ascii_hdr.starts_with("HTTP/1.1 400 Bad Request"));

    let mut ws = TcpStream::connect(("127.0.0.1", port)).await?;
    ws.write_all(
        b"GET /api/v1/sessions/ws?id=sess-1&token=secret-tok HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
    )
    .await?;
    let mut buf = vec![0u8; 512];
    let n = tokio::time::timeout(Duration::from_secs(2), ws.read(&mut buf)).await??;
    assert!(String::from_utf8_lossy(&buf[..n]).starts_with("HTTP/1.1 101"));
    let mask = [0x11u8, 0x22, 0x33, 0x44];
    let invalid_utf8 = [0xFFu8, 0xFEu8];
    let mut frame = vec![0x81u8, 0x80 | (invalid_utf8.len() as u8)];
    frame.extend_from_slice(&mask);
    for (i, b) in invalid_utf8.iter().enumerate() {
        frame.push(b ^ mask[i % 4]);
    }
    ws.write_all(&frame).await?;
    let mut close_buf = [0u8; 64];
    let cn = tokio::time::timeout(Duration::from_secs(2), ws.read(&mut close_buf)).await??;
    assert!(cn >= 4);
    assert_eq!(close_buf[0], 0x88);
    assert_eq!(u16::from_be_bytes([close_buf[2], close_buf[3]]), 1007);
    gw_stop.notify_waiters();
    let _ = gw_task.await;

    // 5. Bridge rejects unbracketed IPv6, oversized hmac_hex, NUL, and deep JSON.
    assert!(parse_host_port("fe80::1:443").is_err());
    let big_hmac_ev = BotBridgeEvent {
        event_id: "ev-1".to_owned(),
        platform: BotBridgePlatform::Slack,
        bot_id: "bot".to_owned(),
        channel_id: "ch".to_owned(),
        sender_id: "u".to_owned(),
        timestamp_secs: 1,
        payload_json: "{}".to_owned(),
        hmac_hex: "aa".repeat(65),
    };
    assert!(big_hmac_ev.validate().is_err());

    let br_listener = TcpListener::bind("127.0.0.1:0").await?;
    let br_addr = br_listener.local_addr()?;
    let br_stop = Arc::new(Notify::new());
    let br_task = tokio::spawn(serve_bridge(
        BridgeConfig::loopback(EgressTier::LanVpnMesh),
        br_listener,
        Arc::clone(&br_stop),
    ));
    for payload in [
        b"{\"op\":\"ping\"}\0\n".to_vec(),
        format!("{}1{}\n", "[".repeat(40), "]".repeat(40)).into_bytes(),
    ] {
        let mut s = TcpStream::connect(br_addr).await?;
        s.write_all(&payload).await?;
        let mut line = String::new();
        let mut reader = BufReader::new(s);
        let _ = reader.read_line(&mut line).await?;
        let resp: BridgeResponse = serde_json::from_str(&line)?;
        assert!(!resp.ok);
    }
    br_stop.notify_waiters();
    let _ = br_task.await;

    // 6. Push SSE escapes bare `\r`, rejects zero IDs/keys, weak/off-curve challenge pubkey,
    //    zero nonce / empty ciphertext inline reply, and oversized / invisible rate-limiter keys.
    let mut fanout = SseFanoutHub::new(256);
    let sub = fanout.subscribe();
    let _ = fanout.broadcast(1, b"ok\revent: spoof\r\ndata: x");
    let sse_frame = fanout.poll(sub)?.ok_or("missing sse frame")?;
    assert_eq!(
        String::from_utf8_lossy(&sse_frame),
        "id: 1\ndata: ok\ndata: event: spoof\ndata: data: x\n\n"
    );

    let sk = SigningKey::from_bytes(&[7u8; 32]);
    assert!(
        seal_push_box(
            [0u8; 16],
            [1u8; 16],
            &sk,
            &[2u8; 32],
            [3u8; 12],
            2_000,
            PushEventKind::Turn,
            b"x"
        )
        .is_err()
    );
    assert!(
        seal_push_box(
            [1u8; 16],
            [1u8; 16],
            &sk,
            &[0u8; 32],
            [3u8; 12],
            2_000,
            PushEventKind::Turn,
            b"x"
        )
        .is_err()
    );
    assert!(
        seal_push_box_x25519(
            [1u8; 16],
            [1u8; 16],
            &sk,
            &[0u8; 32],
            2_000,
            PushEventKind::Turn,
            b"x"
        )
        .is_err()
    );
    let mut zero_id_box = seal_push_box(
        [1u8; 16],
        [2u8; 16],
        &sk,
        &[3u8; 32],
        [4u8; 12],
        2_000,
        PushEventKind::Turn,
        b"x",
    )?;
    zero_id_box.box_id = [0u8; 16];
    assert_eq!(
        verify_push_box_envelope(&zero_id_box, 1_000),
        Err(RelayError::ChallengeFailed)
    );

    let hub = InMemoryRelayHub::with_clock(1024, Arc::new(|| 1_000));
    assert_eq!(
        hub.issue_challenge([0u8; 32]).await,
        Err(RelayError::ChallengeFailed)
    );
    let off_curve = (2u8..=255)
        .map(|b| {
            let mut k = [0u8; 32];
            k[0] = b;
            k
        })
        .find(|k| ed25519_dalek::VerifyingKey::from_bytes(k).is_err())
        .ok_or("expected an off-curve ed25519 encoding")?;
    assert_eq!(
        hub.issue_challenge(off_curve).await,
        Err(RelayError::ChallengeFailed)
    );
    assert_eq!(
        hub.submit_inline_reply([1u8; 16], [0u8; 16], b"x").await,
        Err(RelayError::ChallengeFailed)
    );
    assert!(matches!(
        hub.submit_inline_reply([1u8; 16], [2u8; 16], b"").await,
        Err(RelayError::ConfigInvalid { .. })
    ));

    let mut limiter = PairingRateLimiter::new(5, 1_000)?;
    assert!(limiter.check_and_record(&"x".repeat(257), 100).is_err());
    assert!(limiter.check_and_record("ip\u{200B}1", 100).is_err());
    Ok(())
}

#[tokio::test]
async fn ff003_wildcard_preview_sni_validates_opaque_labels_and_forwards_ciphertext()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_relay::{
        build_test_client_hello, is_valid_opaque_preview_sni, validate_preview_base_domain,
    };
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};

    let base = "preview.example.dev";
    let valid_sni = "f-0123456789abcdef01234567.preview.example.dev";
    assert!(validate_preview_base_domain(base).is_ok());
    assert!(validate_preview_base_domain("localhost").is_err());
    assert!(is_valid_opaque_preview_sni(valid_sni, base).is_ok());
    assert!(
        is_valid_opaque_preview_sni("f-0123456789abcdef01234567.localhost", "localhost").is_err()
    );

    for bad in [
        "feature-branch.preview.example.dev",
        "a.f-0123456789abcdef01234567.preview.example.dev",
        "f-0123456789abcdef0123456.preview.example.dev",
        "f-0123456789abcdef01234567.other.example.dev",
        "f-0123456789abcdef0123456g.preview.example.dev",
        "f-000000000000000000000000.preview.example.dev",
    ] {
        assert!(
            is_valid_opaque_preview_sni(bad, base).is_err(),
            "expected rejection for {bad}"
        );
    }

    let backend = TcpListener::bind("127.0.0.1:0").await?;
    let backend_addr = backend.local_addr()?;
    let relay = BlindTlsRelayServer::new(RelayConfig::default())?;
    assert!(
        relay
            .register_wildcard_preview_route("branch-leak.preview.example.dev", base, backend_addr)
            .await
            .is_err()
    );
    relay
        .register_wildcard_preview_route(valid_sni, base, backend_addr)
        .await?;

    let hello = build_test_client_hello(valid_sni);
    let expected = hello.clone();
    let backend_task = tokio::spawn(async move {
        let (mut sock, _) = backend.accept().await?;
        let mut received = vec![0u8; expected.len()];
        sock.read_exact(&mut received).await?;
        assert_eq!(received, expected);
        sock.write_all(b"OK_OPAQUE").await?;
        Ok::<(), std::io::Error>(())
    });

    let relay_listener = TcpListener::bind("127.0.0.1:0").await?;
    let relay_addr = relay_listener.local_addr()?;
    let relay_clone = relay.clone();
    let relay_task = tokio::spawn(async move {
        let (inbound, _) = relay_listener
            .accept()
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        relay_clone.handle_stream(inbound).await
    });

    let mut client = TcpStream::connect(relay_addr).await?;
    client.write_all(&hello).await?;
    let mut ack = [0u8; 9];
    client.read_exact(&mut ack).await?;
    assert_eq!(&ack, b"OK_OPAQUE");
    drop(client);
    backend_task.await??;
    let _ = relay_task.await;
    Ok(())
}

#[test]
fn cli_serve_dry_run_validates_ff003_wildcard_preview_routes() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-relay");
    let ok = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-route",
            "f-0123456789abcdef01234567.preview.example.com=127.0.0.1:4443",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-relay: {e}"));
    assert!(
        ok.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let ok_out = String::from_utf8_lossy(&ok.stdout);
    assert!(ok_out.contains("preview_routes=1"), "stdout: {ok_out}");

    // Non-opaque preview label must fail closed.
    let bad_label = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-route",
            "leaky-app.preview.example.com=127.0.0.1:4443",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn bad_label: {e}"));
    assert!(!bad_label.status.success());

    // Cross-zone SNI must fail closed.
    let bad_zone = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-route",
            "f-0123456789abcdef01234567.other.example.com=127.0.0.1:4443",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn bad_zone: {e}"));
    assert!(!bad_zone.status.success());

    // --preview-route without --preview-zone must fail closed.
    let missing_zone = Command::new(bin)
        .args([
            "serve",
            "--preview-route",
            "f-0123456789abcdef01234567.preview.example.com=127.0.0.1:4443",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn missing_zone: {e}"));
    assert!(!missing_zone.status.success());

    // Single-label --preview-zone must fail closed even with zero routes.
    let single_label = Command::new(bin)
        .args(["serve", "--preview-zone", "localhost", "--dry-run"])
        .output()
        .unwrap_or_else(|e| panic!("spawn single_label: {e}"));
    assert!(!single_label.status.success());

    // Duplicate --preview-route SNIs (case-insensitive) must fail closed.
    let dup_route = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-route",
            "f-0123456789abcdef01234567.preview.example.com=127.0.0.1:4443",
            "--preview-route",
            "F-0123456789ABCDEF01234567.preview.example.com=127.0.0.1:4444",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn dup_route: {e}"));
    assert!(!dup_route.status.success());

    // Port 0 target must fail closed.
    let port_zero = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-route",
            "f-0123456789abcdef01234567.preview.example.com=127.0.0.1:0",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn port_zero: {e}"));
    assert!(!port_zero.status.success());

    // All-zero opaque label must fail closed.
    let zero_label = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-route",
            "f-000000000000000000000000.preview.example.com=127.0.0.1:4443",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn zero_label: {e}"));
    assert!(!zero_label.status.success());

    // Invisible/BiDi characters in --preview-zone must fail closed and be scrubbed from stderr.
    let bidi_zone = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview\u{202e}.example.com",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn bidi_zone: {e}"));
    assert!(!bidi_zone.status.success());
    let bidi_err = String::from_utf8_lossy(&bidi_zone.stderr);
    assert!(
        !bidi_err.contains('\u{202e}'),
        "stderr leaked BiDi: {bidi_err}"
    );
}

fn sample_ff003_state_json(active_port: u16, now_ns: i64) -> serde_json::Value {
    let active_label = "f-0123456789abcdef01234567";
    let active_fqdn = format!("{active_label}.preview.example.com");
    let expired_label = "f-abcdef0123456789abcdef01";
    let expired_fqdn = format!("{expired_label}.preview.example.com");
    let other_label = "f-111122223333444455556666";
    let other_fqdn = format!("{other_label}.other.example.org");
    serde_json::json!({
        "schema_version": 1,
        "leases": {
            active_fqdn.clone(): {
                "forward_uuid_hex": "0123456789abcdef0123456789abcdef",
                "host_id": "devbox-1",
                "local_port": active_port,
                "opaque_label": active_label,
                "fqdn": active_fqdn,
                "https_origin": format!("https://{active_label}.preview.example.com"),
                "cookie_token_sha256_hex": "a".repeat(64),
                "created_ns": now_ns - 1_000_000_000,
                "expires_ns": now_ns + 60_000_000_000,
            },
            expired_fqdn.clone(): {
                "forward_uuid_hex": "abcdef0123456789abcdef0123456789",
                "host_id": "devbox-1",
                "local_port": 8081,
                "opaque_label": expired_label,
                "fqdn": expired_fqdn,
                "https_origin": format!("https://{expired_label}.preview.example.com"),
                "cookie_token_sha256_hex": "b".repeat(64),
                "created_ns": now_ns - 60_000_000_000,
                "expires_ns": now_ns - 1_000_000_000,
            },
            other_fqdn.clone(): {
                "forward_uuid_hex": "11112222333344445555666677778888",
                "host_id": "devbox-2",
                "local_port": 8082,
                "opaque_label": other_label,
                "fqdn": other_fqdn,
                "https_origin": format!("https://{other_label}.other.example.org"),
                "cookie_token_sha256_hex": "c".repeat(64),
                "created_ns": now_ns - 1_000_000_000,
                "expires_ns": now_ns + 60_000_000_000,
            }
        }
    })
}

#[tokio::test]
async fn ff003_state_dir_loads_active_leases_and_forwards_live_blind_tls()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_relay::{PREVIEW_LEASES_STATE_FILE, build_test_client_hello};
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};

    let now_ns = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos())
        .unwrap_or(1_700_000_000_000_000_000);
    let backend = TcpListener::bind("127.0.0.1:0").await?;
    let backend_port = backend.local_addr()?.port();
    let backend_task = tokio::spawn(async move {
        let (mut sock, _) = backend.accept().await?;
        let mut buf = [0u8; 4096];
        let n = sock.read(&mut buf).await?;
        sock.write_all(&buf[..n]).await?;
        Ok::<Vec<u8>, std::io::Error>(buf[..n].to_vec())
    });

    let dir = std::env::temp_dir().join(format!(
        "srx-relay-ff003-{}-{}",
        std::process::id(),
        now_ns
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let state_path = dir.join(PREVIEW_LEASES_STATE_FILE);
    std::fs::write(
        &state_path,
        serde_json::to_vec(&sample_ff003_state_json(backend_port, now_ns))?,
    )?;

    let server = BlindTlsRelayServer::new(RelayConfig::default())?;
    let loaded = server
        .load_wildcard_preview_routes_from_state_dir(
            &dir,
            "preview.example.com",
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            now_ns,
        )
        .await?;
    assert_eq!(loaded, 1, "expected only 1 active zone-matched lease");

    // Live blind-TLS forwarding check for the active lease.
    let relay_listener = TcpListener::bind("127.0.0.1:0").await?;
    let relay_addr = relay_listener.local_addr()?;
    let srv_clone = server.clone();
    let relay_task = tokio::spawn(async move {
        let (inbound, _) = relay_listener
            .accept()
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        srv_clone.handle_stream(inbound).await
    });

    let mut hello = build_test_client_hello("f-0123456789abcdef01234567.preview.example.com");
    let marker = b"blind-tls-ciphertext-marker";
    hello.extend_from_slice(marker);
    let mut client = TcpStream::connect(relay_addr).await?;
    client.write_all(&hello).await?;
    client.shutdown().await?;

    let mut echoed = Vec::new();
    client.read_to_end(&mut echoed).await?;
    assert_eq!(echoed, hello, "relay altered forwarded blind-TLS bytes");
    let backend_seen = backend_task.await??;
    assert_eq!(backend_seen, hello);
    relay_task.await??;

    // Forbidden backend IP fails closed.
    assert!(
        server
            .load_wildcard_preview_routes_from_state_dir(
                &dir,
                "preview.example.com",
                IpAddr::V4(Ipv4Addr::new(169, 254, 169, 254)),
                now_ns,
            )
            .await
            .is_err()
    );

    // Parent traversal fails closed.
    let traversal = dir.join("..").join("escape");
    assert!(
        server
            .load_wildcard_preview_routes_from_state_dir(
                &traversal,
                "preview.example.com",
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                now_ns,
            )
            .await
            .is_err()
    );

    // Tampered non-HTTPS origin fails closed.
    let mut bad = sample_ff003_state_json(backend_port, now_ns);
    bad["leases"]["f-0123456789abcdef01234567.preview.example.com"]["https_origin"] =
        serde_json::json!("http://f-0123456789abcdef01234567.preview.example.com");
    std::fs::write(&state_path, serde_json::to_vec(&bad)?)?;
    assert!(
        server
            .load_wildcard_preview_routes_from_state_dir(
                &dir,
                "preview.example.com",
                IpAddr::V4(Ipv4Addr::LOCALHOST),
                now_ns,
            )
            .await
            .is_err()
    );

    // Symlink fails closed on Unix.
    #[cfg(unix)]
    {
        let real = dir.join("real.json");
        std::fs::write(
            &real,
            serde_json::to_vec(&sample_ff003_state_json(backend_port, now_ns))?,
        )?;
        let _ = std::fs::remove_file(&state_path);
        std::os::unix::fs::symlink(&real, &state_path)?;
        assert!(
            server
                .load_wildcard_preview_routes_from_state_dir(
                    &dir,
                    "preview.example.com",
                    IpAddr::V4(Ipv4Addr::LOCALHOST),
                    now_ns,
                )
                .await
                .is_err()
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn cli_serve_dry_run_loads_preview_state_dir_leases() {
    use srx_relay::PREVIEW_LEASES_STATE_FILE;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(1_700_000_000_000_000_000);
    let dir = std::env::temp_dir().join(format!(
        "srx-relay-cli-ff003-{}-{}",
        std::process::id(),
        now_ns
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    std::fs::write(
        dir.join(PREVIEW_LEASES_STATE_FILE),
        serde_json::to_vec(&sample_ff003_state_json(8080, now_ns))
            .unwrap_or_else(|e| panic!("encode: {e}")),
    )
    .unwrap_or_else(|e| panic!("write: {e}"));

    let bin = env!("CARGO_BIN_EXE_srx-relay");
    let out = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-state-dir",
            &dir.to_string_lossy(),
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-relay: {e}"));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("preview_routes=1"),
        "expected preview_routes=1 in stdout, got: {stdout}"
    );

    // Valid --preview-reload-ms with --preview-state-dir succeeds and prints reload_ms.
    let dir2 = std::env::temp_dir().join(format!(
        "srx-relay-cli-ff003-rl-{}-{}",
        std::process::id(),
        now_ns
    ));
    let _ = std::fs::remove_dir_all(&dir2);
    std::fs::create_dir_all(&dir2).unwrap_or_else(|e| panic!("mkdir2: {e}"));
    std::fs::write(
        dir2.join(PREVIEW_LEASES_STATE_FILE),
        serde_json::to_vec(&sample_ff003_state_json(8080, now_ns))
            .unwrap_or_else(|e| panic!("encode2: {e}")),
    )
    .unwrap_or_else(|e| panic!("write2: {e}"));
    let ok_rl = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-state-dir",
            &dir2.to_string_lossy(),
            "--preview-reload-ms",
            "250",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn ok_rl: {e}"));
    assert!(
        ok_rl.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok_rl.stderr)
    );
    let ok_rl_stdout = String::from_utf8_lossy(&ok_rl.stdout);
    assert!(
        ok_rl_stdout.contains("reload_ms=250"),
        "expected reload_ms=250, got: {ok_rl_stdout}"
    );

    // Out-of-range --preview-reload-ms fails closed.
    let low_rl = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-state-dir",
            &dir2.to_string_lossy(),
            "--preview-reload-ms",
            "10",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn low_rl: {e}"));
    assert!(!low_rl.status.success(), "expected low reload-ms to fail");
    let _ = std::fs::remove_dir_all(&dir2);

    // --preview-reload-ms without --preview-state-dir fails closed.
    let missing_dir = Command::new(bin)
        .args([
            "serve",
            "--preview-zone",
            "preview.example.com",
            "--preview-reload-ms",
            "500",
            "--dry-run",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn missing_dir: {e}"));
    assert!(
        !missing_dir.status.success(),
        "expected reload-ms without state-dir to fail"
    );
}

#[tokio::test]
async fn ff003_hot_reloader_adds_routes_evicts_revoked_and_preserves_static_routes()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_relay::{PREVIEW_LEASES_STATE_FILE, build_test_client_hello};
    use std::collections::BTreeSet;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::Notify;

    let static_sni = "f-aaaaaaaaaaaaaaaaaaaaaaaa.preview.example.com";
    let dynamic_sni = "f-0123456789abcdef01234567.preview.example.com";

    // Echo backend 1 for static route.
    let b1 = TcpListener::bind("127.0.0.1:0").await?;
    let b1_port = b1.local_addr()?.port();
    let b1_task = tokio::spawn(async move {
        let (mut sock, _) = b1.accept().await?;
        let mut buf = [0u8; 4096];
        let n = sock.read(&mut buf).await?;
        sock.write_all(&buf[..n]).await?;
        Ok::<(), std::io::Error>(())
    });

    // Echo backend 2 for dynamically reloaded route.
    let b2 = TcpListener::bind("127.0.0.1:0").await?;
    let b2_port = b2.local_addr()?.port();
    let b2_task = tokio::spawn(async move {
        let (mut sock, _) = b2.accept().await?;
        let mut buf = [0u8; 4096];
        let n = sock.read(&mut buf).await?;
        sock.write_all(&buf[..n]).await?;
        Ok::<(), std::io::Error>(())
    });

    let now_ns = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos())
        .unwrap_or(1_700_000_000_000_000_000);
    let dir = std::env::temp_dir().join(format!(
        "srx-relay-hot-{}-{}",
        std::process::id(),
        now_ns
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;

    let server = BlindTlsRelayServer::new(RelayConfig::default())?;
    server
        .register_wildcard_preview_route(
            static_sni,
            "preview.example.com",
            SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), b1_port),
        )
        .await?;
    let mut static_snis = BTreeSet::new();
    static_snis.insert(static_sni.to_owned());

    let shutdown = Arc::new(Notify::new());
    let reloader = server.spawn_preview_state_reloader(
        dir.clone(),
        "preview.example.com".to_owned(),
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        static_snis,
        Duration::from_millis(100),
        Arc::clone(&shutdown),
    );

    // 1. Dynamic SNI is not routable before file exists.
    let relay_listener = TcpListener::bind("127.0.0.1:0").await?;
    let relay_addr = relay_listener.local_addr()?;
    let dyn_hello = build_test_client_hello(dynamic_sni);
    {
        let srv = server.clone();
        let l_accept = tokio::spawn(async move {
            let (inbound, _) = relay_listener
                .accept()
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            srv.handle_stream(inbound).await
        });
        let mut c = TcpStream::connect(relay_addr).await?;
        c.write_all(&dyn_hello).await?;
        c.shutdown().await?;
        assert!(l_accept.await?.is_err(), "unknown dynamic SNI must fail");
    }

    // 2. Write active lease file and wait for hot-reloader to add it.
    let state_path = dir.join(PREVIEW_LEASES_STATE_FILE);
    std::fs::write(
        &state_path,
        serde_json::to_vec(&sample_ff003_state_json(b2_port, now_ns))?,
    )?;
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline && server.route_count().await < 2 {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(server.route_count().await, 2, "reloader did not add lease");

    // Verify dynamic route forwards live to backend 2.
    let relay_listener2 = TcpListener::bind("127.0.0.1:0").await?;
    let relay_addr2 = relay_listener2.local_addr()?;
    {
        let srv = server.clone();
        let t = tokio::spawn(async move {
            let (inbound, _) = relay_listener2
                .accept()
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            srv.handle_stream(inbound).await
        });
        let mut msg = dyn_hello.clone();
        msg.extend_from_slice(b"hot-reload-ok");
        let mut c = TcpStream::connect(relay_addr2).await?;
        c.write_all(&msg).await?;
        c.shutdown().await?;
        let mut echoed = Vec::new();
        c.read_to_end(&mut echoed).await?;
        assert_eq!(echoed, msg);
        t.await??;
        b2_task.await??;
    }

    // 3. Write empty lease set (revoke) and confirm eviction while static route remains live.
    std::fs::write(
        &state_path,
        serde_json::to_vec(&serde_json::json!({ "schema_version": 1, "leases": {} }))?,
    )?;
    let deadline2 = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline2 && server.route_count().await > 1 {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(
        server.route_count().await,
        1,
        "reloader did not evict revoked lease"
    );

    let relay_listener3 = TcpListener::bind("127.0.0.1:0").await?;
    let relay_addr3 = relay_listener3.local_addr()?;
    {
        let srv = server.clone();
        let t = tokio::spawn(async move {
            let (inbound, _) = relay_listener3
                .accept()
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            srv.handle_stream(inbound).await
        });
        let mut c = TcpStream::connect(relay_addr3).await?;
        c.write_all(&dyn_hello).await?;
        c.shutdown().await?;
        assert!(t.await?.is_err(), "revoked dynamic SNI must fail");
    }

    let relay_listener4 = TcpListener::bind("127.0.0.1:0").await?;
    let relay_addr4 = relay_listener4.local_addr()?;
    {
        let srv = server.clone();
        let t = tokio::spawn(async move {
            let (inbound, _) = relay_listener4
                .accept()
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            srv.handle_stream(inbound).await
        });
        let mut msg = build_test_client_hello(static_sni);
        msg.extend_from_slice(b"static-still-live");
        let mut c = TcpStream::connect(relay_addr4).await?;
        c.write_all(&msg).await?;
        c.shutdown().await?;
        let mut echoed = Vec::new();
        c.read_to_end(&mut echoed).await?;
        assert_eq!(echoed, msg);
        t.await??;
        b1_task.await??;
    }

    // 4. Clean shutdown.
    shutdown.notify_one();
    reloader.await?;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
