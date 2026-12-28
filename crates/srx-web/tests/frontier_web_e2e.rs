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
}
