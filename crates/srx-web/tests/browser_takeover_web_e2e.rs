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
        body_bytes: Vec<u8>,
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
        let sep = b"\r\n\r\n";
        let (head_bytes, resp_body_bytes) = raw
            .windows(sep.len())
            .position(|w| w == sep)
            .map(|idx| (&raw[..idx], &raw[idx + sep.len()..]))
            .unwrap_or((raw.as_slice(), &[]));
        let head = String::from_utf8_lossy(head_bytes).into_owned();
        let body = String::from_utf8_lossy(resp_body_bytes).into_owned();
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|c| c.parse::<u16>().ok())
            .unwrap_or(0);
        RawResp {
            status,
            head,
            body,
            body_bytes: resp_body_bytes.to_vec(),
        }
    }

    fn assert_valid_png(bytes: &[u8], expected_dims: Option<(u32, u32)>) {
        const SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
        assert!(bytes.len() >= 33, "PNG too short: {}", bytes.len());
        assert!(bytes.starts_with(&SIG), "PNG signature invalid");
        let mut pos = 8usize;
        let mut saw_ihdr = false;
        let mut saw_idat = false;
        let mut saw_iend = false;
        while pos + 12 <= bytes.len() {
            let len =
                u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                    as usize;
            let ty = &bytes[pos + 4..pos + 8];
            let end = pos + 12 + len;
            assert!(end <= bytes.len(), "PNG chunk truncated at {pos}");
            let data = &bytes[pos + 8..pos + 8 + len];
            match ty {
                b"IHDR" => {
                    assert_eq!(len, 13, "IHDR must be 13 bytes");
                    let w = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                    let h = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
                    if let Some((ew, eh)) = expected_dims {
                        assert_eq!((w, h), (ew, eh), "PNG dims mismatch");
                    }
                    saw_ihdr = true;
                }
                b"IDAT" => saw_idat = true,
                b"IEND" => saw_iend = true,
                _ => {}
            }
            pos = end;
        }
        assert!(saw_ihdr, "PNG missing IHDR");
        assert!(saw_idat, "PNG missing IDAT");
        assert!(saw_iend, "PNG missing IEND");
        assert_eq!(pos, bytes.len(), "PNG has trailing bytes");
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
                .contains("<dt>dirty_rect_count</dt><dd>1</dd>")
        );
        assert!(get_live.body.contains("<dt>byte_len</dt><dd>68</dd>"));
        assert!(
            get_live
                .body
                .contains("<img src=\"/browser/frame?session=web-vp-1&amp;seq=")
        );

        let frame = call(
            &server,
            addr,
            "GET",
            "/browser/frame?session=web-vp-1",
            &[],
            "",
        );
        assert_eq!(frame.status, 200, "Tier A frame failed: {}", frame.body);
        assert_eq!(header_value(&frame.head, "content-type"), Some("image/png"));
        assert_eq!(
            header_value(&frame.head, "content-security-policy"),
            Some("sandbox")
        );
        assert_eq!(
            header_value(&frame.head, "x-content-type-options"),
            Some("nosniff")
        );
        assert_eq!(
            header_value(&frame.head, "cross-origin-resource-policy"),
            Some("same-origin")
        );
        assert_eq!(header_value(&frame.head, "cache-control"), Some("no-store"));
        assert_valid_png(&frame.body_bytes, None);
        assert_eq!(frame.body_bytes.len(), 68);

        let missing_sid = call(&server, addr, "GET", "/browser/frame", &[], "");
        assert_eq!(missing_sid.status, 400);
        let bad_sid = call(
            &server,
            addr,
            "GET",
            "/browser/frame?session=bad/id",
            &[],
            "",
        );
        assert_eq!(bad_sid.status, 400);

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

    fn locate_mn_bin() -> Option<PathBuf> {
        if let Ok(raw) = std::env::var("SRX_MANDRH_BIN") {
            let p = PathBuf::from(raw);
            if p.is_file() {
                return Some(p);
            }
        }
        let default =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../mandrh/target/debug/mn");
        if default.is_file() {
            return Some(default);
        }
        None
    }

    fn valid_attest_tlv_hex() -> String {
        let mut tlv = [0u8; 45];
        tlv[0..2].copy_from_slice(&srx_proto::EXT_TAG_MANDRH_ATTEST.to_le_bytes());
        tlv[2] = 0;
        tlv[3..5].copy_from_slice(&40u16.to_le_bytes());
        tlv[5..37].fill(0x7E);
        tlv[37] = 1; // MeasuredBoot
        tlv[38] = 2; // HardwareCap
        tlv[39] = 1; // schema_version
        let mut hex = String::with_capacity(90);
        for b in tlv {
            hex.push_str(&format!("{b:02x}"));
        }
        hex
    }

    #[test]
    fn live_tier_b_web_srxd_mn_viewport_serve_e2e() {
        let Some(mn_bin) = locate_mn_bin() else {
            eprintln!(
                "NOTE: skipping live Tier B web E2E (set SRX_MANDRH_BIN or build ./mandrh/target/debug/mn)"
            );
            return;
        };
        let srxd_bin = find_bin("srxd");
        let state = temp_dir("tb-st");
        let work = temp_dir("tb-wk");
        let mn_sock = state.0.join("mn-vp.sock");
        let _ = fs::remove_file(&mn_sock);

        let mn_child = Command::new(&mn_bin)
            .args([
                "viewport-serve",
                "--socket",
                &mn_sock.to_string_lossy(),
                "--allowlist",
                "untrusted.example.invalid",
                "--min-tier",
                "measured",
                "--max-requests",
                "11",
                "--json",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn mn viewport-serve: {e}"));

        let deadline = Instant::now() + Duration::from_secs(10);
        while !mn_sock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        assert!(mn_sock.exists(), "mn viewport-serve socket did not appear");

        // Intentionally omit SRX_TIER_A_ALLOWLIST so untrusted.example.invalid routes to Tier B.
        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args([
                    "--state-dir",
                    &state.0.to_string_lossy(),
                    "--workspace",
                    &work.0.to_string_lossy(),
                ])
                .env("SRX_MANDRH_VIEWPORT_SOCK", &mn_sock)
                .env("SRX_MANDRH_ATTEST_TLV_HEX", valid_attest_tlv_hex())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );

        let srxd_sock = state.0.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !srxd_sock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        assert!(srxd_sock.exists(), "srxd client.sock did not appear");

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

        // 1. GET /browser returns 0 B JS with /spaces cross-link and text/move options.
        let get_page = call(&server, addr, "GET", "/browser", &[], "");
        assert_eq!(get_page.status, 200);
        let lower = get_page.body.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("style="));
        assert!(get_page.body.contains("href=\"/spaces\""));
        assert!(get_page.body.contains("value=\"text\""));
        assert!(get_page.body.contains("value=\"move\""));

        let op_page = call(&server, addr, "POST", "/pair/local", &[], "");
        assert_eq!(op_page.status, 200);
        let op_bearer = format!("Bearer {}", extract_form_token(&op_page.body));
        let form_hdr = [
            ("Authorization", op_bearer.as_str()),
            ("Content-Type", "application/x-www-form-urlencoded"),
        ];

        // 2. Open Tier B session (0x0DA0).
        let open_body = format!(
            "session_id=tb-web-1&url={}&width=1280&height=720",
            pct_encode("https://untrusted.example.invalid/app")
        );
        let opened = call(
            &server,
            addr,
            "POST",
            "/browser/open",
            &form_hdr,
            &open_body,
        );
        assert_eq!(opened.status, 303, "Tier B open failed: {}", opened.body);
        assert_eq!(
            header_value(&opened.head, "location"),
            Some("/browser?session=tb-web-1&msg=opened")
        );

        let get_open = call(&server, addr, "GET", "/browser?session=tb-web-1", &[], "");
        assert_eq!(get_open.status, 200);
        assert!(get_open.body.contains("TierB"));
        assert!(get_open.body.contains("AgentActive"));
        assert!(
            get_open
                .body
                .contains("<dt>dirty_rect_count</dt><dd>1</dd>")
        );
        assert!(!get_open.body.contains("<dt>byte_len</dt><dd>0</dd>"));
        assert!(
            get_open
                .body
                .contains("<img src=\"/browser/frame?session=tb-web-1&amp;seq=")
        );
        assert!(get_open.body.contains("QOI -&gt; PNG"));

        let frame1 = call(
            &server,
            addr,
            "GET",
            "/browser/frame?session=tb-web-1",
            &[],
            "",
        );
        assert_eq!(frame1.status, 200, "Tier B frame1 failed: {}", frame1.body);
        assert_eq!(
            header_value(&frame1.head, "content-type"),
            Some("image/png")
        );
        assert_eq!(
            header_value(&frame1.head, "content-security-policy"),
            Some("sandbox")
        );
        assert_eq!(
            header_value(&frame1.head, "x-content-type-options"),
            Some("nosniff")
        );
        assert_eq!(
            header_value(&frame1.head, "cross-origin-resource-policy"),
            Some("same-origin")
        );
        assert_eq!(
            header_value(&frame1.head, "cache-control"),
            Some("no-store")
        );
        assert_valid_png(&frame1.body_bytes, Some((16, 16)));

        // 3. Pull (0x0DA1).
        let pulled = call(
            &server,
            addr,
            "POST",
            "/browser/pull",
            &form_hdr,
            "session_id=tb-web-1",
        );
        assert_eq!(pulled.status, 303, "Tier B pull failed: {}", pulled.body);
        assert_eq!(
            header_value(&pulled.head, "location"),
            Some("/browser?session=tb-web-1&msg=pulled")
        );

        // 4. Input text (0x0DA2).
        let input_resp = call(
            &server,
            addr,
            "POST",
            "/browser/input",
            &form_hdr,
            "session_id=tb-web-1&kind=text&payload_json=hello-tierb",
        );
        assert_eq!(
            input_resp.status, 303,
            "Tier B input failed: {}",
            input_resp.body
        );
        assert_eq!(
            header_value(&input_resp.head, "location"),
            Some("/browser?session=tb-web-1&msg=input_sent")
        );

        let frame2 = call(
            &server,
            addr,
            "GET",
            "/browser/frame?session=tb-web-1",
            &[],
            "",
        );
        assert_eq!(frame2.status, 200, "Tier B frame2 failed: {}", frame2.body);
        assert_eq!(
            header_value(&frame2.head, "content-type"),
            Some("image/png")
        );
        assert_valid_png(&frame2.body_bytes, Some((16, 16)));
        assert_ne!(
            frame2.body_bytes, frame1.body_bytes,
            "Tier B PNG frame must reflect updated QOI tile pixels after input"
        );

        // 5. Takeover request (0x0DA3, accept=false).
        let req_to = call(
            &server,
            addr,
            "POST",
            "/browser/takeover",
            &form_hdr,
            "session_id=tb-web-1&accept=false",
        );
        assert_eq!(req_to.status, 303);
        assert_eq!(
            header_value(&req_to.head, "location"),
            Some("/browser?session=tb-web-1&msg=takeover_requested")
        );

        // 6. Takeover accept (0x0DA3, accept=true).
        let acc_to = call(
            &server,
            addr,
            "POST",
            "/browser/takeover",
            &form_hdr,
            "session_id=tb-web-1&accept=true",
        );
        assert_eq!(acc_to.status, 303);
        assert_eq!(
            header_value(&acc_to.head, "location"),
            Some("/browser?session=tb-web-1&msg=takeover_active")
        );

        let get_to = call(&server, addr, "GET", "/browser?session=tb-web-1", &[], "");
        assert_eq!(get_to.status, 200);
        assert!(get_to.body.contains("HumanTakeoverActive"));

        // 7. Resume (0x0DA4).
        let resumed = call(
            &server,
            addr,
            "POST",
            "/browser/resume",
            &form_hdr,
            "session_id=tb-web-1",
        );
        assert_eq!(resumed.status, 303);
        assert_eq!(
            header_value(&resumed.head, "location"),
            Some("/browser?session=tb-web-1&msg=resumed")
        );

        // 8. Close (0x0DA5).
        let closed = call(
            &server,
            addr,
            "POST",
            "/browser/close",
            &form_hdr,
            "session_id=tb-web-1",
        );
        assert_eq!(closed.status, 303);
        assert_eq!(
            header_value(&closed.head, "location"),
            Some("/browser?session=tb-web-1&msg=closed")
        );

        let out = mn_child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait mn viewport-serve: {e}"));
        assert!(
            out.status.success(),
            "mn stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("\"served\":11"), "stdout: {stdout}");
    }
}
