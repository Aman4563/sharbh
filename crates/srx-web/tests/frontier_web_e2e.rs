#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Zero-JS strict-CSP integration tests for `srx-web` `/frontier` routes (`ADR-0038`).

#[cfg(unix)]
mod unix_frontier_web_e2e {
    use srx_proto::EgressTier;
    use srx_web::{DOCUMENT_CSP, WebSecurityConfig, WebServer, parse_frontier_hex_16};
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    struct RawResp {
        status: u16,
        head: String,
        body: String,
    }

    fn send_http(
        addr: SocketAddr,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> RawResp {
        let mut s = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let mut req = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n");
        for (k, v) in headers {
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        if !body.is_empty() {
            req.push_str(&format!("Content-Length: {}\r\n", body.len()));
        }
        req.push_str("Connection: close\r\n\r\n");
        req.push_str(body);
        s.write_all(req.as_bytes())
            .unwrap_or_else(|e| panic!("write: {e}"));
        let mut raw = Vec::new();
        let _ = s.read_to_end(&mut raw);
        let text = String::from_utf8_lossy(&raw).into_owned();
        let (head, resp_body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|c| c.parse::<u16>().ok())
            .unwrap_or(0);
        RawResp {
            status,
            head: head.to_owned(),
            body: resp_body.to_owned(),
        }
    }

    fn call(
        server: &Arc<WebServer>,
        addr: SocketAddr,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> RawResp {
        let srv = Arc::clone(server);
        let h = thread::spawn(move || {
            let _ = srv.serve_once();
        });
        let resp = send_http(addr, method, path, headers, body);
        let _ = h.join();
        resp
    }

    #[test]
    fn parse_frontier_hex_16_validates_strictly() {
        let ok = parse_frontier_hex_16("00112233445566778899aabbccddeeff")
            .unwrap_or_else(|e| panic!("expected ok: {e}"));
        assert_eq!(ok[0], 0x00);
        assert_eq!(ok[15], 0xff);
        assert!(parse_frontier_hex_16("0011").is_err());
        assert!(parse_frontier_hex_16("zzzz2233445566778899aabbccddeeff").is_err());
        assert!(parse_frontier_hex_16("00112233445566778899aabbccddee\u{202E}f").is_err());
    }

    #[test]
    fn frontier_get_is_zero_js_strict_csp_and_post_requires_operator() {
        let cfg = WebSecurityConfig {
            bind: "127.0.0.1:0"
                .parse()
                .unwrap_or_else(|e| panic!("addr: {e}")),
            egress: EgressTier::AirgapLocal,
            state_dir: None,
            ..WebSecurityConfig::default()
        };
        let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
        let addr = server.local_addr();

        let get_resp = call(
            &server,
            addr,
            "GET",
            "/frontier?msg=ok%20%3Cscript%3Ealert(1)%3C/script%3E",
            &[],
            "",
        );
        assert_eq!(get_resp.status, 200);
        assert!(get_resp.head.contains(DOCUMENT_CSP));
        let lower = get_resp.body.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("style="));
        assert!(get_resp.body.contains("Frontier Verified Execution"));
        assert!(
            get_resp
                .body
                .contains("action=\"/frontier/outbox/discard\"")
        );
        assert!(get_resp.body.contains("action=\"/frontier/rules/promote\""));
        assert!(
            get_resp
                .body
                .contains("action=\"/frontier/rules/quarantine\"")
        );

        // Unauthenticated POSTs must fail closed with 403 Forbidden.
        for path in [
            "/frontier/outbox/discard",
            "/frontier/rules/promote",
            "/frontier/rules/quarantine",
        ] {
            let post_resp = call(
                &server,
                addr,
                "POST",
                path,
                &[("Content-Type", "application/x-www-form-urlencoded")],
                "rule_id=r1",
            );
            assert_eq!(post_resp.status, 403, "expected 403 for {path}");
        }
    }

    #[test]
    fn frontier_live_uds_get_and_operator_mutations_round_trip()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_proto::{
            FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
            SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
        };
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let state_dir =
            std::path::PathBuf::from(format!("/tmp/srx-fw-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&state_dir)?;
        let sock = state_dir.join("client.sock");
        let listener = UnixListener::bind(&sock)?;

        let recorded: Arc<Mutex<Vec<(u16, serde_json::Value)>>> = Arc::new(Mutex::new(Vec::new()));
        let recorded_bg = Arc::clone(&recorded);
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);

        let bg = thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    break;
                };
                let mut rx = StreamSeqTracker::new();
                let Ok((_, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                    continue;
                };
                if hello.kind != KIND_CLIENT_HELLO {
                    continue;
                }
                let mut sh_bytes = Vec::with_capacity(36);
                sh_bytes.extend_from_slice(&[1u8, 0u8]);
                sh_bytes.extend_from_slice(&[7u8; 32]);
                sh_bytes.extend_from_slice(&[0u8, 0u8]);
                let sh = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: KIND_SERVER_HELLO,
                    body_bytes: sh_bytes,
                    ext_bytes: Vec::new(),
                };
                if write_wire_frame(
                    &mut stream,
                    SocketPlane::Client,
                    FrameFlags::empty(),
                    0,
                    &sh,
                    true,
                )
                .is_err()
                {
                    continue;
                }
                if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                    continue;
                }
                let Ok((_, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                    continue;
                };
                let req_json: serde_json::Value =
                    serde_json::from_slice(&req.body_bytes).unwrap_or(serde_json::Value::Null);
                if let Ok(mut log) = recorded_bg.lock() {
                    log.push((req.kind, req_json.clone()));
                }
                let body = match req.kind {
                    rpc_kind::CMD_RULE_LIST => serde_json::json!({
                        "rules": [{
                            "rule_id": "no_unsafe_exec",
                            "state": "draft",
                            "trust_rank": "verified_artifact"
                        }]
                    }),
                    rpc_kind::CMD_REPLAY_TAPE_INSPECT => serde_json::json!({
                        "turns": [{
                            "turn_seq": 3,
                            "exec_mode": "stub_replayed"
                        }]
                    }),
                    rpc_kind::CMD_OUTBOX_LIST => serde_json::json!({
                        "entries": [{
                            "tool_name": "shell_exec",
                            "state": "trapped",
                            "mcp_read_only_hint_ignored": true
                        }]
                    }),
                    rpc_kind::CMD_OUTBOX_DISCARD => serde_json::json!({
                        "discarded_count": 2
                    }),
                    rpc_kind::CMD_RULE_PROMOTE => serde_json::json!({
                        "rule": {
                            "rule_id": req_json["rule_id"],
                            "state": "active"
                        }
                    }),
                    rpc_kind::CMD_RULE_QUARANTINE => serde_json::json!({
                        "rule": {
                            "rule_id": req_json["rule_id"],
                            "state": "quarantined"
                        }
                    }),
                    _ => serde_json::json!({}),
                };
                let resp = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: req.kind,
                    body_bytes: serde_json::to_vec(&body).unwrap_or_default(),
                    ext_bytes: Vec::new(),
                };
                let _ = write_wire_frame(
                    &mut stream,
                    SocketPlane::Client,
                    FrameFlags::empty(),
                    1,
                    &resp,
                    false,
                );
            }
        });

        let server = Arc::new(WebServer::bind(WebSecurityConfig {
            bind: "127.0.0.1:0".to_owned(),
            egress: EgressTier::AirgapLocal,
            state_dir: Some(state_dir.clone()),
            ..WebSecurityConfig::default()
        })?);
        let addr = server.local_addr();

        let session_hex = "11111111111111111111111111111111";
        let branch_hex = "22222222222222222222222222222222";
        let get_resp = call(
            &server,
            addr,
            "GET",
            &format!("/frontier?session={session_hex}&branch={branch_hex}"),
            &[],
            "",
        );
        assert_eq!(get_resp.status, 200);
        assert!(get_resp.head.contains(DOCUMENT_CSP));
        let lower = get_resp.body.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("style="));
        assert!(get_resp.body.contains("connected"));
        assert!(get_resp.body.contains("stub_replayed"));
        assert!(get_resp.body.contains("shell_exec"));
        assert!(get_resp.body.contains("no_unsafe_exec"));

        let minted = call(&server, addr, "POST", "/api/v1/pair/mint", &[], "");
        assert_eq!(minted.status, 200);
        let mv: serde_json::Value = serde_json::from_str(&minted.body)?;
        let claim_body = serde_json::json!({ "ticket": mv["ticket"] }).to_string();
        let claimed = call(
            &server,
            addr,
            "POST",
            "/api/v1/pair/claim",
            &[("Content-Type", "application/json")],
            &claim_body,
        );
        assert_eq!(claimed.status, 200);
        let cv: serde_json::Value = serde_json::from_str(&claimed.body)?;
        let token = cv["session_token"].as_str().unwrap_or("");
        assert!(!token.is_empty());
        let bearer = format!("Bearer {token}");

        let discard_resp = call(
            &server,
            addr,
            "POST",
            "/frontier/outbox/discard",
            &[
                ("Authorization", &bearer),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            &format!("session_id={session_hex}&keep_branch_id={branch_hex}"),
        );
        assert_eq!(
            discard_resp.status, 303,
            "discard body: {}",
            discard_resp.body
        );
        assert!(discard_resp.head.contains("msg=discarded"));

        let promote_resp = call(
            &server,
            addr,
            "POST",
            "/frontier/rules/promote",
            &[
                ("Authorization", &bearer),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            "rule_id=no_unsafe_exec&detector_id=ast-exec&clean_control_digest=1111111111111111111111111111111111111111111111111111111111111111&planted_positive_digest=2222222222222222222222222222222222222222222222222222222222222222&clean_control_ok=1&planted_positive_ok=1&bucket_deterministic=1",
        );
        assert_eq!(
            promote_resp.status, 303,
            "promote body: {}",
            promote_resp.body
        );
        assert!(promote_resp.head.contains("msg=promoted"));

        let quarantine_resp = call(
            &server,
            addr,
            "POST",
            "/frontier/rules/quarantine",
            &[
                ("Authorization", &bearer),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            "rule_id=no_unsafe_exec",
        );
        assert_eq!(
            quarantine_resp.status, 303,
            "quarantine body: {}",
            quarantine_resp.body
        );
        assert!(quarantine_resp.head.contains("msg=quarantined"));

        let calls = recorded
            .lock()
            .map_err(|_| "recorded mutex poisoned")?
            .clone();
        assert!(
            calls.iter().any(|(op, _)| *op == rpc_kind::CMD_RULE_LIST),
            "expected CMD_RULE_LIST"
        );
        assert!(
            calls
                .iter()
                .any(|(op, _)| *op == rpc_kind::CMD_REPLAY_TAPE_INSPECT),
            "expected CMD_REPLAY_TAPE_INSPECT"
        );
        assert!(
            calls.iter().any(|(op, _)| *op == rpc_kind::CMD_OUTBOX_LIST),
            "expected CMD_OUTBOX_LIST"
        );
        let discard_call = calls
            .iter()
            .find(|(op, _)| *op == rpc_kind::CMD_OUTBOX_DISCARD)
            .ok_or("missing CMD_OUTBOX_DISCARD")?;
        assert_eq!(
            discard_call.1["session_id"].as_array().map(Vec::len),
            Some(16)
        );
        assert_eq!(
            discard_call.1["keep_branch_id"].as_array().map(Vec::len),
            Some(16)
        );
        let promote_call = calls
            .iter()
            .find(|(op, _)| *op == rpc_kind::CMD_RULE_PROMOTE)
            .ok_or("missing CMD_RULE_PROMOTE")?;
        assert_eq!(promote_call.1["rule_id"], "no_unsafe_exec");
        assert_eq!(promote_call.1["clean_control_ok"], true);
        assert_eq!(promote_call.1["planted_positive_ok"], true);
        assert_eq!(
            promote_call.1["liveness_receipt"]["detector_id"],
            "ast-exec"
        );
        assert_eq!(
            promote_call.1["liveness_receipt"]["bucket_deterministic"],
            true
        );
        assert_eq!(
            promote_call.1["liveness_receipt"]["clean_control_digest"]
                .as_array()
                .map(Vec::len),
            Some(32)
        );
        assert_eq!(
            promote_call.1["liveness_receipt"]["planted_positive_digest"]
                .as_array()
                .map(Vec::len),
            Some(32)
        );
        let quarantine_call = calls
            .iter()
            .find(|(op, _)| *op == rpc_kind::CMD_RULE_QUARANTINE)
            .ok_or("missing CMD_RULE_QUARANTINE")?;
        assert_eq!(quarantine_call.1["rule_id"], "no_unsafe_exec");

        stop.store(true, Ordering::Release);
        let _ = UnixStream::connect(&sock);
        let _ = bg.join();
        let _ = std::fs::remove_dir_all(&state_dir);
        Ok(())
    }
}
