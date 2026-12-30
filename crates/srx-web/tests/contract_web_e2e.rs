#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Zero-JS `srx-web` cross-repo contract routes, CSP, CSRF, and live `srxd` E2E (`RFC-B`).

#[cfg(unix)]
mod unix_contract_web_e2e {
    use srx_proto::{
        BLAST_RADIUS_REVERSIBLE, ContractBatchCreateReq, ContractBatchGetResp, ContractRepoDraft,
        ContractStage, ContractTargetKind, EgressTier,
    };
    use srx_web::{
        ContractDetailPageModel, ContractListPageModel, DOCUMENT_CSP, WebSecurityConfig, WebServer,
        render_contract_detail_page, render_contract_list_page,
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
            std::env::temp_dir().join(format!("srx-ctr-web-{tag}-{}-{nanos}", std::process::id()));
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

    fn extract_form_value(html: &str, field: &str) -> Option<String> {
        let needle = format!("name=\"{field}\" value=\"");
        let start = html.find(&needle)? + needle.len();
        let end = html[start..].find('"')?;
        Some(html[start..start + end].to_owned())
    }

    fn hex_16(bytes: &[u8; 16]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn contracts_ssr_escapes_html_and_shows_blast_radius() {
        let list_html = render_contract_list_page(&ContractListPageModel {
            batches: Vec::new(),
            notice: Some("<script>alert(1)</script>".to_owned()),
            read_only: true,
        });
        assert!(list_html.contains("&lt;script&gt;"));
        assert!(!list_html.contains("<script>"));

        let detail = ContractBatchGetResp {
            summary: srx_proto::ContractBatchSummary {
                batch_id: [0x11; 16],
                project_id: [0x22; 16],
                contract_tx_id: [0x33; 16],
                target_kind: ContractTargetKind::OpenApi,
                stage: ContractStage::Expand,
                state: srx_proto::ContractBatchState::Draft,
                repo_count: 1,
                skew_ok: false,
                revert_verified: false,
                manifest_cas_blake3: [0x44; 32],
                updated_ns: 1_000,
            },
            repos: Vec::new(),
            skew_matrix: Vec::new(),
            traceparent: "00-0123456789abcdef0123456789abcdef-0123456789abcdef-01".to_owned(),
        };
        let detail_html = render_contract_detail_page(&ContractDetailPageModel {
            detail,
            csrf_token: "tok-123".to_owned(),
            notice: None,
            read_only: false,
        });
        assert!(detail_html.contains(BLAST_RADIUS_REVERSIBLE));
        assert!(detail_html.contains("OpenAPI schema"));
        assert!(detail_html.contains("csrf_token"));
    }

    #[test]
    fn contracts_web_routes_enforce_auth_csp_csrf_and_live_srxd_prg() {
        let state = temp_dir("state");
        let ws = temp_dir("ws");
        let sock = state.0.join("client.sock");
        let srxd = find_bin("srxd");
        let _child = ChildGuard(
            Command::new(&srxd)
                .args(["--state-dir"])
                .arg(&state.0)
                .args(["--workspace"])
                .arg(&ws.0)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );
        let deadline = Instant::now() + Duration::from_secs(15);
        while !sock.exists() {
            assert!(Instant::now() < deadline, "srxd client.sock timed out");
            thread::sleep(Duration::from_millis(50));
        }
        let project_id = [0xAB; 16];
        {
            let status = Command::new("sqlite3")
                .arg(state.0.join("srx-kernel.db"))
                .arg("INSERT INTO multi_repo_projects (project_id, group_id, root_path, repo_rel_paths_json, icon_digest, created_ns) VALUES (X'abababababababababababababababab', NULL, '/tmp/trika', '[\"sharbh\"]', NULL, 100);")
                .status()
                .unwrap_or_else(|e| panic!("sqlite3 seed failed: {e}"));
            assert!(status.success(), "sqlite3 seed exited non-zero: {status}");
        }
        let create_req = ContractBatchCreateReq {
            idempotency_key: [0xCD; 16],
            project_id,
            target_kind: ContractTargetKind::OpenApi,
            repos: vec![ContractRepoDraft {
                repo_id: "sharbh".to_owned(),
                repo_rel_path: "crates/srx-proto".to_owned(),
                target_branch: "main".to_owned(),
                stage: ContractStage::Expand,
                oid_algo: 1,
                depends_on: Vec::new(),
                command_argv: None,
            }],
            summary: "Web E2E contract".to_owned(),
        };
        let created_val = srx_web::daemon::frontier_daemon_call_json(
            &state.0,
            srx_proto::rpc_kind::CMD_CONTRACT_BATCH_CREATE,
            &serde_json::to_value(create_req).unwrap_or_else(|e| panic!("json: {e}")),
        )
        .unwrap_or_else(|e| panic!("create contract: {e}"));
        let created: ContractBatchGetResp =
            serde_json::from_value(created_val).unwrap_or_else(|e| panic!("decode: {e}"));
        let batch_hex = hex_16(&created.summary.batch_id);

        let cfg = WebSecurityConfig {
            egress: EgressTier::AirgapLocal,
            state_dir: Some(state.0.clone()),
            ..WebSecurityConfig::default()
        };
        let server =
            Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind web: {e}")));
        let addr = server.local_addr();

        // Unauthenticated GET /contracts -> 401.
        let unauth = call(&server, addr, "GET", "/contracts", &[], "");
        assert_eq!(unauth.status, 401);

        // Pair locally and extract session cookie.
        let pair = call(
            &server,
            addr,
            "POST",
            "/pair/local",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            "role=Operator&label=web-e2e",
        );
        assert_eq!(pair.status, 200);
        let tok = extract_form_value(&pair.body, "session_token")
            .unwrap_or_else(|| panic!("missing session_token"));
        let cookie_hdr = format!("srx_session={tok}");

        let list = call(
            &server,
            addr,
            "GET",
            "/contracts",
            &[("Cookie", &cookie_hdr)],
            "",
        );
        assert_eq!(list.status, 200);
        assert!(list.head.contains(DOCUMENT_CSP));
        assert!(list.body.contains(&batch_hex));

        let detail = call(
            &server,
            addr,
            "GET",
            &format!("/contracts/{batch_hex}"),
            &[("Cookie", &cookie_hdr)],
            "",
        );
        assert_eq!(detail.status, 200);
        assert!(detail.head.contains(DOCUMENT_CSP));
        let csrf = extract_form_value(&detail.body, "csrf_token")
            .unwrap_or_else(|| panic!("missing csrf_token"));

        // Bad CSRF -> 403.
        let bad_csrf = call(
            &server,
            addr,
            "POST",
            &format!("/contracts/{batch_hex}/verify"),
            &[
                ("Cookie", &cookie_hdr),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            "csrf_token=wrong",
        );
        assert_eq!(bad_csrf.status, 403);

        // Valid verify POST -> 303 See Other.
        let verify_ok = call(
            &server,
            addr,
            "POST",
            &format!("/contracts/{batch_hex}/verify"),
            &[
                ("Cookie", &cookie_hdr),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            &format!("csrf_token={csrf}"),
        );
        assert_eq!(verify_ok.status, 303);

        // Re-fetch CSRF and advance Expand -> 303.
        let d2 = call(
            &server,
            addr,
            "GET",
            &format!("/contracts/{batch_hex}"),
            &[("Cookie", &cookie_hdr)],
            "",
        );
        let csrf2 =
            extract_form_value(&d2.body, "csrf_token").unwrap_or_else(|| panic!("missing csrf2"));
        let adv_ok = call(
            &server,
            addr,
            "POST",
            &format!("/contracts/{batch_hex}/advance"),
            &[
                ("Cookie", &cookie_hdr),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            &format!("csrf_token={csrf2}&stage=Expand&confirm=true"),
        );
        assert_eq!(adv_ok.status, 303);

        // Re-fetch CSRF and revert -> 303.
        let d3 = call(
            &server,
            addr,
            "GET",
            &format!("/contracts/{batch_hex}"),
            &[("Cookie", &cookie_hdr)],
            "",
        );
        let csrf3 =
            extract_form_value(&d3.body, "csrf_token").unwrap_or_else(|| panic!("missing csrf3"));
        let rev_ok = call(
            &server,
            addr,
            "POST",
            &format!("/contracts/{batch_hex}/revert"),
            &[
                ("Cookie", &cookie_hdr),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            &format!("csrf_token={csrf3}&reason=Web+rollback+check"),
        );
        assert_eq!(rev_ok.status, 303);
    }
}
