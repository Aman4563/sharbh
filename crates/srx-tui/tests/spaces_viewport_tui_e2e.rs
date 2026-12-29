#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` E2E tests for `srx-tui` `/spaces` (`ADR-0036`) and `/viewport` (`ADR-0037`) RPCs.

#[cfg(unix)]
mod unix_spaces_viewport_tui_e2e {
    use ed25519_dalek::SigningKey;
    use srx_kernel::PathRedactionContext;
    use srx_kernel::collab::spaces::{
        DetachedEpochHeader, MemberDekStanza, SpaceDagOp, sign_space_dag_node,
    };
    use srx_proto::{EXT_TAG_MANDRH_ATTEST, PeerRole, ViewportTakeoverStateDto};
    use srx_tui::{DaemonBridge, TuiApp, dispatch_submitted_line};
    use std::fs;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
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

    fn temp_dir(tag: &str) -> TempDirGuard {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let dir = std::env::temp_dir().join(format!("srx-tv-{tag}-{}-{nanos}", std::process::id()));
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
        panic!("missing {name} binary (build `srxd` and `srx-webview` first)");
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
        tlv[0..2].copy_from_slice(&EXT_TAG_MANDRH_ATTEST.to_le_bytes());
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

    fn wait_for_sock(sock: &std::path::Path) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !sock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "socket did not appear: {}", sock.display());
    }

    fn run_cmd(app: &mut TuiApp, line: &str, bridge: &DaemonBridge) -> String {
        let before = app.chat_lines.len();
        let ctx = PathRedactionContext::default();
        let _ = dispatch_submitted_line(app, line, &ctx, None, Some(bridge));
        app.chat_lines[before..].join("\n")
    }

    #[test]
    fn live_tui_spaces_all_eight_rpcs_over_srxd() {
        let srxd_bin = find_bin("srxd");
        let state = temp_dir("sp-st");
        let work = temp_dir("sp-wk");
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
        wait_for_sock(&state.0.join("client.sock"));

        let bridge = DaemonBridge::new(state.0.clone());
        let mut app = TuiApp::new();

        let out = run_cmd(&mut app, "/spaces list", &bridge);
        assert!(out.contains("count=0"), "expected empty list: {out}");

        let admin_a = SigningKey::from_bytes(&[0x11; 32]);
        let admin_b = SigningKey::from_bytes(&[0x22; 32]);
        let pk_a = admin_a.verifying_key().to_bytes();
        let pk_b = admin_b.verifying_key().to_bytes();

        let hdr1 = DetachedEpochHeader {
            space_id: "team-tui".to_owned(),
            epoch: 1,
            dek_commitment_sha256: [0xA1; 32],
            stanzas: vec![MemberDekStanza {
                member_pk: pk_a,
                envelope_ver: 1,
                stanza_bytes: vec![0x55; 32],
            }],
        };
        let hdr1_sha = hdr1
            .header_sha256()
            .unwrap_or_else(|e| panic!("hdr1 sha: {e}"));
        let genesis = sign_space_dag_node(
            "team-tui",
            vec![],
            &admin_a,
            SpaceDagOp::Genesis {
                space_id: "team-tui".to_owned(),
                epoch: 1,
                epoch_header_sha256: hdr1_sha,
                dek_commitment_sha256: [0xA1; 32],
            },
            100,
        )
        .unwrap_or_else(|e| panic!("genesis: {e}"));

        let create_cmd = format!(
            "/spaces create team-tui {} | {}",
            serde_json::to_string(&genesis).unwrap_or_else(|e| panic!("ser genesis: {e}")),
            serde_json::to_string(&hdr1).unwrap_or_else(|e| panic!("ser hdr1: {e}"))
        );
        let out = run_cmd(&mut app, &create_cmd, &bridge);
        assert!(
            out.contains("created team-tui epoch=1 members=1"),
            "create: {out}"
        );

        let out = run_cmd(&mut app, "/spaces list", &bridge);
        assert!(out.contains("count=1"), "list 1: {out}");
        assert_eq!(app.active_spaces.len(), 1);

        let add_b = sign_space_dag_node(
            "team-tui",
            vec![genesis.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk_b,
                role: PeerRole::Collaborator,
                epoch: 1,
                epoch_header_sha256: hdr1_sha,
            },
            200,
        )
        .unwrap_or_else(|e| panic!("add_b: {e}"));
        let out = run_cmd(
            &mut app,
            &format!(
                "/spaces append team-tui {}",
                serde_json::to_string(&add_b).unwrap_or_else(|e| panic!("ser add_b: {e}"))
            ),
            &bridge,
        );
        assert!(out.contains("appended team-tui"), "append: {out}");

        let grant_b = sign_space_dag_node(
            "team-tui",
            vec![add_b.node_hash],
            &admin_a,
            SpaceDagOp::GrantRole {
                member_pk: pk_b,
                role: PeerRole::Operator,
            },
            300,
        )
        .unwrap_or_else(|e| panic!("grant_b: {e}"));
        let out = run_cmd(
            &mut app,
            &format!(
                "/spaces grant team-tui {}",
                serde_json::to_string(&grant_b).unwrap_or_else(|e| panic!("ser grant_b: {e}"))
            ),
            &bridge,
        );
        assert!(out.contains("granted team-tui"), "grant: {out}");
        assert!(out.contains("members=2"), "grant members: {out}");

        let hdr2 = DetachedEpochHeader {
            space_id: "team-tui".to_owned(),
            epoch: 2,
            dek_commitment_sha256: [0xA2; 32],
            stanzas: vec![
                MemberDekStanza {
                    member_pk: pk_a,
                    envelope_ver: 1,
                    stanza_bytes: vec![0x66; 32],
                },
                MemberDekStanza {
                    member_pk: pk_b,
                    envelope_ver: 1,
                    stanza_bytes: vec![0x77; 32],
                },
            ],
        };
        let hdr2_sha = hdr2
            .header_sha256()
            .unwrap_or_else(|e| panic!("hdr2 sha: {e}"));
        let rot2 = sign_space_dag_node(
            "team-tui",
            vec![grant_b.node_hash],
            &admin_a,
            SpaceDagOp::RotateEpoch {
                new_epoch: 2,
                epoch_header_sha256: hdr2_sha,
                dek_commitment_sha256: [0xA2; 32],
            },
            400,
        )
        .unwrap_or_else(|e| panic!("rot2: {e}"));
        let out = run_cmd(
            &mut app,
            &format!(
                "/spaces rotate team-tui {} | {}",
                serde_json::to_string(&rot2).unwrap_or_else(|e| panic!("ser rot2: {e}")),
                serde_json::to_string(&hdr2).unwrap_or_else(|e| panic!("ser hdr2: {e}"))
            ),
            &bridge,
        );
        assert!(
            out.contains("rotated team-tui") && out.contains("epoch=2"),
            "rotate: {out}"
        );

        let hdr3 = DetachedEpochHeader {
            space_id: "team-tui".to_owned(),
            epoch: 3,
            dek_commitment_sha256: [0xA3; 32],
            stanzas: vec![MemberDekStanza {
                member_pk: pk_a,
                envelope_ver: 1,
                stanza_bytes: vec![0x88; 32],
            }],
        };
        let hdr3_sha = hdr3
            .header_sha256()
            .unwrap_or_else(|e| panic!("hdr3 sha: {e}"));
        let rm_b = sign_space_dag_node(
            "team-tui",
            vec![rot2.node_hash],
            &admin_a,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk_b,
                new_epoch: 3,
                epoch_header_sha256: hdr3_sha,
                new_dek_commitment_sha256: [0xA3; 32],
            },
            500,
        )
        .unwrap_or_else(|e| panic!("rm_b: {e}"));
        let out = run_cmd(
            &mut app,
            &format!(
                "/spaces remove team-tui {} | {}",
                serde_json::to_string(&rm_b).unwrap_or_else(|e| panic!("ser rm_b: {e}")),
                serde_json::to_string(&hdr3).unwrap_or_else(|e| panic!("ser hdr3: {e}"))
            ),
            &bridge,
        );
        assert!(
            out.contains("removed team-tui")
                && out.contains("epoch=3")
                && out.contains("revoked=1"),
            "remove: {out}"
        );

        let out = run_cmd(&mut app, "/spaces sync team-tui", &bridge);
        assert!(
            out.contains("sync team-tui epoch=3 missing=5 has_header=true"),
            "sync: {out}"
        );

        let confirm_cmd = format!(
            "/spaces confirm-edit team-tui {} {} {} tui-op",
            "aa".repeat(16),
            "bb".repeat(32),
            "cc".repeat(32)
        );
        let first = run_cmd(&mut app, &confirm_cmd, &bridge);
        assert!(first.contains("accepted=true"), "confirm 1: {first}");

        let replay = run_cmd(&mut app, &confirm_cmd, &bridge);
        assert!(
            replay.contains("accepted=false"),
            "confirm replay: {replay}"
        );
    }

    #[test]
    fn live_tui_viewport_tier_a_cdp_mock_and_tier_b_fail_closed() {
        let srxd_bin = find_bin("srxd");
        let webview_bin = find_bin("srx-webview");
        let state = temp_dir("va-st");
        let work = temp_dir("va-wk");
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
        wait_for_sock(&state.0.join("client.sock"));

        let bridge = DaemonBridge::new(state.0.clone());
        let mut app = TuiApp::new();

        let out = run_cmd(
            &mut app,
            "/viewport open tui-vp-1 https://portal.example.com/app 1280 720",
            &bridge,
        );
        assert!(out.contains("opened tui-vp-1 tier=TierA"), "open: {out}");

        let out = run_cmd(&mut app, "/viewport pull tui-vp-1", &bridge);
        assert!(
            out.contains("rects=1") && out.contains("bytes=68") && out.contains("png=68"),
            "pull: {out}"
        );

        let out = run_cmd(&mut app, "/viewport takeover tui-vp-1 request", &bridge);
        assert!(out.contains("HumanTakeoverRequested"), "req: {out}");

        let out = run_cmd(&mut app, "/viewport takeover tui-vp-1 accept", &bridge);
        assert!(out.contains("HumanTakeoverActive"), "accept: {out}");
        assert_eq!(
            app.active_viewport.as_ref().map(|v| &v.state),
            Some(&ViewportTakeoverStateDto::HumanTakeoverActive)
        );

        let out = run_cmd(
            &mut app,
            r#"/viewport input tui-vp-1 click {"x":10,"y":10}"#,
            &bridge,
        );
        assert!(out.contains("input tui-vp-1 kind=click"), "click: {out}");

        let out = run_cmd(
            &mut app,
            r#"/viewport input tui-vp-1 key {"key":"F12"}"#,
            &bridge,
        );
        assert!(out.contains("input failed:"), "F12 must fail closed: {out}");

        let out = run_cmd(&mut app, "/viewport resume tui-vp-1", &bridge);
        assert!(
            out.contains("resumed tui-vp-1 state=AgentActive"),
            "resume: {out}"
        );

        let out = run_cmd(&mut app, "/viewport close tui-vp-1", &bridge);
        assert!(out.contains("closed tui-vp-1 closed=true"), "close: {out}");
        assert!(app.active_viewport.is_none());

        let out = run_cmd(
            &mut app,
            "/viewport open tui-vp-b https://untrusted.example.invalid/",
            &bridge,
        );
        assert!(
            out.contains("open failed:"),
            "Tier B without Mandrh must fail closed: {out}"
        );
    }

    #[test]
    fn live_tui_viewport_tier_b_over_mn_viewport_serve() {
        let Some(mn_bin) = locate_mn_bin() else {
            eprintln!(
                "NOTE: skipping live Tier B TUI E2E (set SRX_MANDRH_BIN or build ./mandrh/target/debug/mn)"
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
                "8",
                "--json",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn mn viewport-serve: {e}"));
        wait_for_sock(&mn_sock);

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
        wait_for_sock(&state.0.join("client.sock"));

        let bridge = DaemonBridge::new(state.0.clone());
        let mut app = TuiApp::new();

        let out = run_cmd(
            &mut app,
            "/viewport open tui-tb-1 https://untrusted.example.invalid/app 1280 720",
            &bridge,
        );
        assert!(out.contains("opened tui-tb-1 tier=TierB"), "open: {out}");

        let out = run_cmd(&mut app, "/viewport pull tui-tb-1", &bridge);
        assert!(
            out.contains("tiles=1") && !out.contains("bytes=0 "),
            "pull 1: {out}"
        );

        let out = run_cmd(
            &mut app,
            "/viewport input tui-tb-1 text hello-tui-tierb",
            &bridge,
        );
        assert!(out.contains("input tui-tb-1 kind=text"), "input: {out}");

        let out = run_cmd(&mut app, "/viewport pull tui-tb-1", &bridge);
        assert!(out.contains("tiles=1"), "pull 2: {out}");

        let out = run_cmd(&mut app, "/viewport takeover tui-tb-1 request", &bridge);
        assert!(out.contains("HumanTakeoverRequested"), "req: {out}");

        let out = run_cmd(&mut app, "/viewport takeover tui-tb-1 accept", &bridge);
        assert!(out.contains("HumanTakeoverActive"), "accept: {out}");

        let out = run_cmd(&mut app, "/viewport resume tui-tb-1", &bridge);
        assert!(
            out.contains("resumed tui-tb-1 state=AgentActive"),
            "resume: {out}"
        );

        let out = run_cmd(&mut app, "/viewport close tui-tb-1", &bridge);
        assert!(out.contains("closed tui-tb-1 closed=true"), "close: {out}");

        let out = mn_child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait mn viewport-serve: {e}"));
        assert!(
            out.status.success(),
            "mn stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("\"served\":8"), "stdout: {stdout}");
    }
}
