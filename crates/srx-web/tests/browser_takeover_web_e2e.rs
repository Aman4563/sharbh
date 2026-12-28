#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live 4-process E2E verification for zero-JS `srx-web` Browser Takeover (`ADR-0037`).
//!
//! Spawns `WebServer` -> `srxd` -> `srx-webview` -> `srx-webview cdp-mock`.

#[cfg(unix)]
mod unix_browser_takeover_web_e2e {
    use srx_proto::EgressTier;
    use srx_web::{WebSecurityConfig, WebServer};
    use std::fs;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    struct TempDirGuard(PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct RawResp {
        status: u16,
        head: String,
        body: String,
    }

    fn temp_dir(tag: &str) -> TempDirGuard {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let dir =
            std::env::temp_dir().join(format!("srx-bt-web-{tag}-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        TempDirGuard(dir)
    }

    fn find_bin(name: &str) -> PathBuf {
        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
        for ancestor in exe.ancestors() {
            let cand = ancestor.join(name);
            if cand.is_file() {
                return cand;
            }
        }
        panic!("missing {name} binary (build `srx-webview` and `srxd` first)");
    }

    fn send_http(
        addr: SocketAddr,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> RawResp {
        let mut s = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
        let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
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

    fn header_value<'a>(head: &'a str, name: &str) -> Option<&'a str> {
        head.lines().find_map(|ln| {
            let (k, v) = ln.split_once(':')?;
            if k.eq_ignore_ascii_case(name) {
                Some(v.trim())
            } else {
                None
            }
        })
    }

    fn extract_form_token(html: &str) -> String {
        let marker = "name=\"session_token\" value=\"";
        let start = html
            .find(marker)
            .map(|i| i + marker.len())
            .unwrap_or_else(|| panic!("missing session_token in HTML"));
        let end = html[start..].find('"').map(|i| start + i).unwrap_or(start);
        html[start..end].to_owned()
    }

    fn pct_encode(raw: &str) -> String {
        let mut out = String::with_capacity(raw.len());
        for b in raw.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    #[test]
    fn live_zero_js_browser_takeover_flow_over_cdp_mock() {
        let srxd_bin = find_bin("srxd");
        let webview_bin = find_bin("srx-webview");
        let state = temp_dir("st");
        let work = temp_dir("wk");
        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args([
                    "--state-dir",
                    &state.0.to_string_lossy(),
                    "--workspace",
                    &work.0.to_string_lossy(),
                ])
                .env("SRX_TIER_A_ALLOWLIST", "https://portal.example.com")
                .env("SRX_TIER_A_CDP_BIN", &webview_bin)
                .env("SRX_TIER_A_CDP_USE_MOCK", "1")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );

        let sock = state.0.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !sock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        let server = Arc::new(
            WebServer::bind(WebSecurityConfig {
                bind: "127.0.0.1:0".to_owned(),
                root_dir: None,
                workspace_dir: Some(work.0.clone()),
                state_dir: Some(state.0.clone()),
                relay_urls: Vec::new(),
                egress: EgressTier::AirgapLocal,
                allow_remote: false,
                surface_config_path: None,
            })
            .unwrap_or_else(|e| panic!("bind web server: {e}")),
        );
        let addr = server.local_addr();

        // 1. GET /browser returns 200 with strict zero-JS CSP.
        let get_empty = call(&server, addr, "GET", "/browser", &[], "");
        assert_eq!(get_empty.status, 200);
        let csp = header_value(&get_empty.head, "content-security-policy").unwrap_or("");
        assert!(
            csp.contains("script-src 'none'"),
            "CSP missing script-src 'none': {csp}"
        );
        assert!(
            csp.contains("form-action 'self'"),
            "CSP missing form-action 'self': {csp}"
        );
        let lower_empty = get_empty.body.to_ascii_lowercase();
        assert!(!lower_empty.contains("<script"));
        assert!(!lower_empty.contains("style="));

        // 2. Unauthenticated POST and cross-origin POST both return 403.
        let unauth = call(
            &server,
            addr,
            "POST",
            "/browser/open",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            "session_id=web-vp-1&url=https%3A%2F%2Fportal.example.com%2Fapp",
        );
        assert_eq!(unauth.status, 403);

        let op_page = call(&server, addr, "POST", "/pair/local", &[], "");
        assert_eq!(op_page.status, 200);
        let op_bearer = format!("Bearer {}", extract_form_token(&op_page.body));
        let form_hdr = [
            ("Authorization", op_bearer.as_str()),
            ("Content-Type", "application/x-www-form-urlencoded"),
        ];
        let xorigin_hdr = [
            ("Authorization", op_bearer.as_str()),
            ("Content-Type", "application/x-www-form-urlencoded"),
            ("Origin", "https://evil.example"),
        ];
        let xorigin = call(
            &server,
            addr,
            "POST",
            "/browser/open",
            &xorigin_hdr,
            "session_id=web-vp-1&url=https%3A%2F%2Fportal.example.com%2Fapp",
        );
        assert_eq!(xorigin.status, 403);

        // 3. Authenticated Operator full lifecycle across WebServer -> srxd -> srx-webview -> cdp-mock.
        let open_body = format!(
            "session_id=web-vp-1&url={}&width=1280&height=720",
            pct_encode("https://portal.example.com/app")
        );
        let opened = call(
            &server,
            addr,
            "POST",
            "/browser/open",
            &form_hdr,
            &open_body,
        );
        assert_eq!(opened.status, 303, "open failed: {}", opened.body);
        assert_eq!(
            header_value(&opened.head, "location"),
            Some("/browser?session=web-vp-1&msg=opened")
        );

        let get_live = call(&server, addr, "GET", "/browser?session=web-vp-1", &[], "");
        assert_eq!(get_live.status, 200);
        assert!(get_live.body.contains("TierA"));
        assert!(
            get_live
                .body
                .contains("<tr><th>dirty_rect_count</th><td>1</td></tr>")
        );
        assert!(
            get_live
                .body
                .contains("<tr><th>byte_len</th><td>68</td></tr>")
        );

        let req_to = call(
            &server,
            addr,
            "POST",
            "/browser/takeover",
            &form_hdr,
            "session_id=web-vp-1&accept=false",
        );
        assert_eq!(req_to.status, 303);

        let acc_to = call(
            &server,
            addr,
            "POST",
            "/browser/takeover",
            &form_hdr,
            "session_id=web-vp-1&accept=true",
        );
        assert_eq!(acc_to.status, 303);

        let get_to = call(&server, addr, "GET", "/browser?session=web-vp-1", &[], "");
        assert_eq!(get_to.status, 200);
        assert!(get_to.body.contains("HumanTakeoverActive"));

        let click_body = format!(
            "session_id=web-vp-1&kind=click&payload_json={}",
            pct_encode(r#"{"x":10,"y":10}"#)
        );
        let click_resp = call(
            &server,
            addr,
            "POST",
            "/browser/input",
            &form_hdr,
            &click_body,
        );
        assert_eq!(click_resp.status, 303, "click failed: {}", click_resp.body);

        let f12_body = format!(
            "session_id=web-vp-1&kind=key&payload_json={}",
            pct_encode(r#"{"key":"F12"}"#)
        );
        let f12_resp = call(
            &server,
            addr,
            "POST",
            "/browser/input",
            &form_hdr,
            &f12_body,
        );
        assert!(
            matches!(f12_resp.status, 400 | 403),
            "F12 must fail closed, got {}: {}",
            f12_resp.status,
            f12_resp.body
        );

        let resumed = call(
            &server,
            addr,
            "POST",
            "/browser/resume",
            &form_hdr,
            "session_id=web-vp-1",
        );
        assert_eq!(resumed.status, 303);

        let closed = call(
            &server,
            addr,
            "POST",
            "/browser/close",
            &form_hdr,
            "session_id=web-vp-1",
        );
        assert_eq!(closed.status, 303);

        // 4. Unallowlisted origin escalates to Tier B and fails closed (no silent Tier A downgrade).
        let tier_b_body = format!(
            "session_id=web-vp-b&url={}",
            pct_encode("https://untrusted.example.com/")
        );
        let tier_b = call(
            &server,
            addr,
            "POST",
            "/browser/open",
            &form_hdr,
            &tier_b_body,
        );
        assert!(
            matches!(tier_b.status, 400 | 403),
            "Tier B must fail closed, got {}: {}",
            tier_b.status,
            tier_b.body
        );
    }
}
