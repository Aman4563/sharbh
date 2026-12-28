#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live UDS E2E tests for `v0.4` split-tier browser viewport RPCs (`0x0DA0..=0x0DA5`, `ADR-0037`).

#[cfg(unix)]
mod unix_tests {
    use srx_proto::{
        CMD_VIEWPORT_FRAME_PULL, CMD_VIEWPORT_INPUT_SEND, CMD_VIEWPORT_SESSION_CLOSE,
        CMD_VIEWPORT_SESSION_OPEN, CMD_VIEWPORT_TAKEOVER_REQUEST, CMD_VIEWPORT_TAKEOVER_RESUME,
        CapFlags, LocalRpcClient, ProtoVersion, RpcEnvelope, SocketPlane, SurfaceKind,
        ViewportFramePullReq, ViewportFramePullResp, ViewportInputSendReq, ViewportInputSendResp,
        ViewportSessionCloseReq, ViewportSessionCloseResp, ViewportSessionDto,
        ViewportSessionOpenReq, ViewportTakeoverReq, ViewportTakeoverResumeReq,
        ViewportTakeoverStateDto, ViewportTierDto,
    };
    use srxd::{DaemonConfig, DaemonError, DaemonRuntime, server::serve_daemon};
    use std::sync::Arc;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        // Keep Unix domain socket path well below macOS SUN_LEN (104 bytes).
        let dir = std::env::temp_dir().join(format!(
            "srxv-{tag}-{}-{}",
            std::process::id(),
            nanos % 1_000_000_000
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    fn call_json<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
        client: &mut LocalRpcClient,
        kind: u16,
        req: &Req,
    ) -> Result<Resp, srx_proto::ProtoError> {
        let body = serde_json::to_vec(req).unwrap_or_else(|e| panic!("enc req: {e}"));
        let raw = client.call_raw(kind, body)?;
        Ok(serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("dec resp: {e}")))
    }

    #[tokio::test]
    async fn live_uds_viewport_lifecycle_tier_b_fail_closed_caps_and_kiosk_deny() {
        let state_dir = temp_dir("st");
        let work_dir = temp_dir("wk");
        let rt = Arc::new(
            DaemonRuntime::open(DaemonConfig::zero_config(
                state_dir.clone(),
                work_dir.clone(),
            ))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
        );
        rt.configure_browser_tier_a_allowlist(&["https://portal.example.com"])
            .unwrap_or_else(|e| panic!("allowlist: {e}"));

        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));
        for _ in 0..80 {
            if client_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(client_sock.exists());

        let cs = client_sock.clone();
        tokio::task::spawn_blocking(move || {
            let mut client = LocalRpcClient::connect_with_caps(
                &cs,
                SocketPlane::Client,
                CapFlags::BROWSER_VIEWPORT_V1.bits(),
            )
            .unwrap_or_else(|e| panic!("connect: {e}"));
            assert_ne!(
                client.negotiated_caps() & CapFlags::BROWSER_VIEWPORT_V1.bits(),
                0,
                "BROWSER_VIEWPORT_V1 must negotiate with srxd"
            );

            // Unlisted origin escalates to Tier B and fails closed when Mandrh is absent.
            let tier_b_err = call_json::<_, ViewportSessionDto>(
                &mut client,
                CMD_VIEWPORT_SESSION_OPEN,
                &ViewportSessionOpenReq {
                    session_id: "unlisted-1".to_owned(),
                    url: "https://hostile.example.org/".to_owned(),
                    width: None,
                    height: None,
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            );
            assert!(
                tier_b_err
                    .err()
                    .is_some_and(|e| e.to_string().contains("no silent Tier A downgrade"))
            );

            // Allowlisted origin opens in Tier A.
            let opened: ViewportSessionDto = call_json(
                &mut client,
                CMD_VIEWPORT_SESSION_OPEN,
                &ViewportSessionOpenReq {
                    session_id: "vp-1".to_owned(),
                    url: "https://portal.example.com/login".to_owned(),
                    width: Some(1280),
                    height: Some(720),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("open vp-1: {e}"));
            assert_eq!(opened.tier, ViewportTierDto::TierA);
            assert_eq!(opened.state, ViewportTakeoverStateDto::AgentActive);

            // Second Tier A session allowed; third hits MAX_TIER_A_SESSIONS (2).
            let _: ViewportSessionDto = call_json(
                &mut client,
                CMD_VIEWPORT_SESSION_OPEN,
                &ViewportSessionOpenReq {
                    session_id: "vp-2".to_owned(),
                    url: "https://portal.example.com/home".to_owned(),
                    width: Some(1280),
                    height: Some(720),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("open vp-2: {e}"));
            assert!(
                call_json::<_, ViewportSessionDto>(
                    &mut client,
                    CMD_VIEWPORT_SESSION_OPEN,
                    &ViewportSessionOpenReq {
                        session_id: "vp-3".to_owned(),
                        url: "https://portal.example.com/extra".to_owned(),
                        width: None,
                        height: None,
                        actor_role: Some("Operator".to_owned()),
                        surface_kind: Some(SurfaceKind::DesktopGui),
                    },
                )
                .is_err()
            );

            // Pull frame increments frame_seq.
            let pulled: ViewportFramePullResp = call_json(
                &mut client,
                CMD_VIEWPORT_FRAME_PULL,
                &ViewportFramePullReq {
                    session_id: "vp-1".to_owned(),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("pull: {e}"));
            assert_eq!(pulled.session.frame_seq, 1);

            // TvKiosk denied by inv-19b.
            let tv_err = call_json::<_, ViewportFramePullResp>(
                &mut client,
                CMD_VIEWPORT_FRAME_PULL,
                &ViewportFramePullReq {
                    session_id: "vp-1".to_owned(),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::TvKiosk),
                },
            );
            assert!(
                tv_err
                    .err()
                    .is_some_and(|e| e.to_string().contains("inv-19b-browser-kiosk-deny"))
            );

            // Takeover request -> accept -> input -> resume -> close.
            let req_to: ViewportSessionDto = call_json(
                &mut client,
                CMD_VIEWPORT_TAKEOVER_REQUEST,
                &ViewportTakeoverReq {
                    session_id: "vp-1".to_owned(),
                    accept: false,
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("takeover req: {e}"));
            assert!(matches!(
                req_to.state,
                ViewportTakeoverStateDto::HumanTakeoverRequested { .. }
            ));

            let acc_to: ViewportSessionDto = call_json(
                &mut client,
                CMD_VIEWPORT_TAKEOVER_REQUEST,
                &ViewportTakeoverReq {
                    session_id: "vp-1".to_owned(),
                    accept: true,
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("takeover accept: {e}"));
            assert_eq!(acc_to.state, ViewportTakeoverStateDto::HumanTakeoverActive);

            let input_resp: ViewportInputSendResp = call_json(
                &mut client,
                CMD_VIEWPORT_INPUT_SEND,
                &ViewportInputSendReq {
                    session_id: "vp-1".to_owned(),
                    kind: "click".to_owned(),
                    payload_json: r#"{"x":10,"y":20}"#.to_owned(),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("input: {e}"));
            assert_eq!(input_resp.accepted_kind, "click");

            let resumed: ViewportSessionDto = call_json(
                &mut client,
                CMD_VIEWPORT_TAKEOVER_RESUME,
                &ViewportTakeoverResumeReq {
                    session_id: "vp-1".to_owned(),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("resume: {e}"));
            assert_eq!(resumed.state, ViewportTakeoverStateDto::AgentActive);

            let closed: ViewportSessionCloseResp = call_json(
                &mut client,
                CMD_VIEWPORT_SESSION_CLOSE,
                &ViewportSessionCloseReq {
                    session_id: "vp-1".to_owned(),
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::DesktopGui),
                },
            )
            .unwrap_or_else(|e| panic!("close: {e}"));
            assert!(closed.closed);
        })
        .await
        .unwrap_or_else(|e| panic!("blocking join: {e}"));

        // Worker plane denied on all 6 viewport opcodes.
        for op in [
            CMD_VIEWPORT_SESSION_OPEN,
            CMD_VIEWPORT_FRAME_PULL,
            CMD_VIEWPORT_INPUT_SEND,
            CMD_VIEWPORT_TAKEOVER_REQUEST,
            CMD_VIEWPORT_TAKEOVER_RESUME,
            CMD_VIEWPORT_SESSION_CLOSE,
        ] {
            let env = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: op,
                body_bytes: b"{}".to_vec(),
                ext_bytes: Vec::new(),
            };
            assert!(
                matches!(
                    rt.handle_rpc(SocketPlane::Worker, &env),
                    Err(DaemonError::UnauthorizedPlane(got)) if got == op
                ),
                "worker plane must be denied opcode {op:#06x}"
            );
        }

        shutdown.notify_waiters();
        let _ = tokio::time::timeout(Duration::from_secs(5), server_task).await;
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }

    struct ChildGuard(std::process::Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn find_sibling_bin(name: &str) -> std::path::PathBuf {
        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
        for ancestor in exe.ancestors() {
            let cand = ancestor.join(name);
            if cand.is_file() {
                return cand;
            }
        }
        panic!("missing {name} binary near test exe (build it first)");
    }

    #[test]
    fn live_srxd_delegates_tier_a_to_srx_webview_and_cdp_mock() {
        let state_dir = temp_dir("deleg-st");
        let work_dir = temp_dir("deleg-wk");
        let srxd_bin = find_sibling_bin("srxd");
        let webview_bin = find_sibling_bin("srx-webview");

        let child = std::process::Command::new(&srxd_bin)
            .args([
                "--state-dir",
                &state_dir.to_string_lossy(),
                "--workspace",
                &work_dir.to_string_lossy(),
            ])
            .env("SRX_TIER_A_ALLOWLIST", "https://portal.example.com")
            .env("SRX_TIER_A_CDP_BIN", &webview_bin)
            .env("SRX_TIER_A_CDP_USE_MOCK", "1")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));
        let _guard = ChildGuard(child);

        let client_sock = state_dir.join("client.sock");
        for _ in 0..120 {
            if client_sock.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(client_sock.exists(), "srxd client.sock did not appear");

        let mut client = LocalRpcClient::connect_with_caps(
            &client_sock,
            SocketPlane::Client,
            CapFlags::BROWSER_VIEWPORT_V1.bits(),
        )
        .unwrap_or_else(|e| panic!("connect srxd: {e}"));

        let opened: ViewportSessionDto = call_json(
            &mut client,
            CMD_VIEWPORT_SESSION_OPEN,
            &ViewportSessionOpenReq {
                session_id: "cdp-vp-1".to_owned(),
                url: "https://portal.example.com/dashboard".to_owned(),
                width: Some(1024),
                height: Some(768),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            },
        )
        .unwrap_or_else(|e| panic!("open cdp-vp-1: {e}"));
        assert_eq!(opened.tier, ViewportTierDto::TierA);

        let pulled: ViewportFramePullResp = call_json(
            &mut client,
            CMD_VIEWPORT_FRAME_PULL,
            &ViewportFramePullReq {
                session_id: "cdp-vp-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            },
        )
        .unwrap_or_else(|e| panic!("pull cdp-vp-1: {e}"));
        assert_eq!(pulled.dirty_rect_count, 1);
        assert_eq!(pulled.byte_len, 68);
        assert_eq!(pulled.session.frame_seq, 1);

        // Forbidden shortcut propagates fail-closed from srx-webview back through srxd.
        let bad_input = call_json::<_, ViewportInputSendResp>(
            &mut client,
            CMD_VIEWPORT_INPUT_SEND,
            &ViewportInputSendReq {
                session_id: "cdp-vp-1".to_owned(),
                kind: "key".to_owned(),
                payload_json: r#"{"key":"c","modifiers":["Control"]}"#.to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            },
        );
        assert!(bad_input.is_err(), "Ctrl+C must fail closed through srxd");

        // Benign click succeeds end-to-end.
        let ok_input: ViewportInputSendResp = call_json(
            &mut client,
            CMD_VIEWPORT_INPUT_SEND,
            &ViewportInputSendReq {
                session_id: "cdp-vp-1".to_owned(),
                kind: "click".to_owned(),
                payload_json: r#"{"x":20,"y":40}"#.to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            },
        )
        .unwrap_or_else(|e| panic!("click input: {e}"));
        assert_eq!(ok_input.accepted_kind, "click");

        let closed: ViewportSessionCloseResp = call_json(
            &mut client,
            CMD_VIEWPORT_SESSION_CLOSE,
            &ViewportSessionCloseReq {
                session_id: "cdp-vp-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            },
        )
        .unwrap_or_else(|e| panic!("close cdp-vp-1: {e}"));
        assert!(closed.closed);

        drop(_guard);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
