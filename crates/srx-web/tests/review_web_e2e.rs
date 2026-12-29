#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Zero-JS `srx-web` review routes, cookie + CSRF enforcement, XSS/BiDi escaping, and live `srxd` E2E (`RFC-A`).

#[cfg(unix)]
mod unix_review_web_e2e {
    use srx_proto::{
        CounterexampleCard, EgressTier, EvidenceRef, EvidenceRefKind, EvidenceRefStatus,
        ObligationKind, ProofObligation, ReviewQueueStatusResp, ReviewReceiptCard, ReviewTier,
        WalkthroughPayload,
    };
    use srx_web::{
        DOCUMENT_CSP, ReviewDetailPageModel, ReviewQueueListItem, ReviewQueuePageModel,
        WebSecurityConfig, WebServer, escape_review_html, render_review_detail_page,
        render_review_queue_page,
    };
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
            std::env::temp_dir().join(format!("srx-rev-web-{tag}-{}-{nanos}", std::process::id()));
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
        panic!("missing {name} binary (build `srxd` first)");
    }

    fn send_http(
        addr: SocketAddr,
        method: &str,
        path: &str,
        host: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> RawResp {
        let mut s = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect: {e}"));
        let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
        let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\n");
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
        call_with_host(server, addr, method, path, "127.0.0.1", headers, body)
    }

    fn call_with_host(
        server: &Arc<WebServer>,
        addr: SocketAddr,
        method: &str,
        path: &str,
        host: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> RawResp {
        let srv = Arc::clone(server);
        let h = thread::spawn(move || {
            let _ = srv.serve_once();
        });
        let resp = send_http(addr, method, path, host, headers, body);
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

    fn extract_form_value(html: &str, name: &str) -> String {
        let marker = format!("name=\"{name}\" value=\"");
        let start = html
            .find(&marker)
            .map(|i| i + marker.len())
            .unwrap_or_else(|| panic!("missing form value '{name}' in HTML"));
        let end = html[start..].find('"').map(|i| start + i).unwrap_or(start);
        html[start..end].to_owned()
    }

    #[test]
    fn zero_js_renderers_escape_xss_bidi_and_step_walkthrough() {
        let escaped = escape_review_html("<script>alert('x')</script>\u{202E}ok");
        assert!(!escaped.contains("<script>"));
        assert!(!escaped.contains('\u{202E}'));
        assert!(escaped.contains("&lt;script&gt;"));

        let queue_html = render_review_queue_page(&ReviewQueuePageModel {
            status: ReviewQueueStatusResp {
                repo_id: "sharbh".to_owned(),
                pending_human_count: 2,
                max_pending_human: 5,
                dispatch_paused: false,
                global_epoch: 1,
                repo_epoch: 2,
                effective_frozen: false,
                auto_merge_allowed: false,
            },
            items: vec![ReviewQueueListItem {
                review_id: [0x11; 16],
                change_id: "chg-<img src=x onerror=alert(1)>".to_owned(),
                tier: ReviewTier::AutoVerified,
                trigger_sentence: "Clean\u{202E} formatting.".to_owned(),
                batch_approval_required: true,
            }],
            csrf_token: "a".repeat(64),
            notice: None,
            read_only: false,
        });
        let lower_q = queue_html.to_ascii_lowercase();
        assert!(!lower_q.contains("<script"));
        assert!(!lower_q.contains("style="));
        assert!(queue_html.contains("<details><summary>Auto-Verified (1)</summary>"));
        assert!(queue_html.contains("&lt;img"));
        assert!(!queue_html.contains('\u{202E}'));

        let detail_html = render_review_detail_page(&ReviewDetailPageModel {
            receipt: ReviewReceiptCard {
                review_id: [0x22; 16],
                tier: ReviewTier::WalkthroughRequired,
                trigger_sentence: "Failing witness.".to_owned(),
                claim_proven: "Deterministic witness attached.".to_owned(),
                unverified_assumptions: vec!["Single thread only.".to_owned()],
                batch_approval_required: false,
                policy_epoch: 2,
                effective_frozen: false,
            },
            obligations: vec![ProofObligation {
                obligation_id: [0x33; 16],
                kind: ObligationKind::FormalProof,
                scope_symbol: "scip:a.rs#f".to_owned(),
                satisfied: false,
                evidence_refs: vec![EvidenceRef {
                    kind: EvidenceRefKind::DeterministicWitness,
                    blake3_digest: [0x44; 32],
                    producer_tier: 1,
                    status: EvidenceRefStatus::CounterexampleFound,
                    counterfactual_diff_digest: None,
                }],
                assumption_summary: String::new(),
            }],
            walkthrough: Some(WalkthroughPayload::Counterexample(CounterexampleCard {
                card_id: [0x55; 16],
                concrete_input: "x = -1".to_owned(),
                state_steps: vec![
                    "first step".to_owned(),
                    "second step".to_owned(),
                    "third step".to_owned(),
                ],
                expected: "ok".to_owned(),
                actual: "err".to_owned(),
                replay_argv: vec!["cargo".to_owned(), "test".to_owned()],
                anchor_digest: [0x66; 32],
            })),
            global_epoch: 1,
            repo_epoch: 2,
            proof_bundle_blake3: [0x77; 32],
            wave_digest: [0x88; 32],
            active_step: 1,
            csrf_token: "b".repeat(64),
            notice: None,
            read_only: false,
        });
        assert!(!detail_html.to_ascii_lowercase().contains("<script"));
        assert!(!detail_html.to_ascii_lowercase().contains("style="));
        assert!(detail_html.contains("Step 2 of 3: second step"));
        assert!(detail_html.contains("?step=0"));
        assert!(detail_html.contains("?step=2"));
    }

    #[test]
    fn live_review_web_auth_csrf_headers_and_freeze_round_trip() {
        let srxd_bin = find_bin("srxd");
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

        // 1. Unauthenticated GET and POST return 401.
        assert_eq!(call(&server, addr, "GET", "/review", &[], "").status, 401);
        assert_eq!(
            call(
                &server,
                addr,
                "POST",
                "/review/freeze-autoclear",
                &[("Content-Type", "application/x-www-form-urlencoded")],
                "scope=global&reason=test",
            )
            .status,
            401
        );

        // 2. Host DNS-rebinding rejected with 403.
        assert_eq!(
            call_with_host(&server, addr, "GET", "/review", "evil.example", &[], "").status,
            403
        );

        // 3. Pair Operator session; verify Bearer sets HttpOnly SameSite=Strict cookie.
        let pair = call(&server, addr, "POST", "/pair/local", &[], "");
        assert_eq!(pair.status, 200);
        let token = extract_form_value(&pair.body, "session_token");
        let bearer = format!("Bearer {token}");
        let get_bearer = call(
            &server,
            addr,
            "GET",
            "/review",
            &[("Authorization", &bearer)],
            "",
        );
        assert_eq!(get_bearer.status, 200);
        let set_cookie = header_value(&get_bearer.head, "set-cookie").unwrap_or("");
        assert!(set_cookie.contains("HttpOnly"));
        assert!(set_cookie.contains("SameSite=Strict"));
        assert_eq!(
            header_value(&get_bearer.head, "content-security-policy"),
            Some(DOCUMENT_CSP)
        );
        assert!(!get_bearer.body.to_ascii_lowercase().contains("<script"));
        assert!(!get_bearer.body.to_ascii_lowercase().contains("style="));

        // 4. Cookie-authenticated GET /review returns CSRF token.
        let cookie_hdr = format!("srx_session={token}");
        let get_cookie = call(
            &server,
            addr,
            "GET",
            "/review",
            &[("Cookie", &cookie_hdr)],
            "",
        );
        assert_eq!(get_cookie.status, 200);
        let csrf = extract_form_value(&get_cookie.body, "csrf_token");

        // 5. Cross-site Origin rejected with 403.
        let body = format!("csrf_token={csrf}&scope=global&reason=INC-77");
        let cross_origin = call(
            &server,
            addr,
            "POST",
            "/review/freeze-autoclear",
            &[
                ("Cookie", &cookie_hdr),
                ("Origin", "https://evil.example"),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            &body,
        );
        assert_eq!(cross_origin.status, 403);

        // 6. Bad CSRF rejected with 403.
        let bad_csrf = format!("csrf_token={}&scope=global&reason=INC-77", "0".repeat(64));
        assert_eq!(
            call(
                &server,
                addr,
                "POST",
                "/review/freeze-autoclear",
                &[
                    ("Cookie", &cookie_hdr),
                    ("Content-Type", "application/x-www-form-urlencoded"),
                ],
                &bad_csrf,
            )
            .status,
            403
        );

        // 7. Valid CSRF POST freezes autoclear via live srxd and returns 303 PRG redirect.
        let freeze_resp = call(
            &server,
            addr,
            "POST",
            "/review/freeze-autoclear",
            &[
                ("Cookie", &cookie_hdr),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            &body,
        );
        assert_eq!(freeze_resp.status, 303);
        assert_eq!(
            header_value(&freeze_resp.head, "location"),
            Some("/review?notice=frozen")
        );

        // 8. Replaying same single-use CSRF token fails with 403.
        assert_eq!(
            call(
                &server,
                addr,
                "POST",
                "/review/freeze-autoclear",
                &[
                    ("Cookie", &cookie_hdr),
                    ("Content-Type", "application/x-www-form-urlencoded"),
                ],
                &body,
            )
            .status,
            403
        );

        // 9. Follow-up GET /review reflects live Frozen state from srxd.
        let after = call(
            &server,
            addr,
            "GET",
            "/review",
            &[("Cookie", &cookie_hdr)],
            "",
        );
        assert_eq!(after.status, 200);
        assert!(after.body.contains("frozen: Frozen"));
    }
}
