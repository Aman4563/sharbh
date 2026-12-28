#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live E2E tests for Phase 1 `srxd` bot proxy, routine worker, and webview Cedar mediation.

#[cfg(unix)]
mod unix_tests {
    use srx_policy::{
        ActionRisk, AgentMode, AutonomyMode, BotProfilePolicyContext, EgressTier, PolicyContext,
        PolicyRequest, SandboxTier, SessionId as PolicySessionId, SurfaceKind, TrustRank,
    };
    use srx_proto::ptc::{CMD_PTC_RESUME, PtcResumeReq};
    use srx_proto::{LocalRpcClient, SessionId, SocketPlane};
    use srxd::bots::{BOT_PROXY_IDLE_TTL_NS, MAX_BROKER_STDIN_JSON_BYTES};
    use srxd::{DaemonConfig, DaemonError, DaemonRuntime, server::serve_daemon};
    use std::path::Path;
    use std::process::{Command, Stdio};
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
            "srxb-{tag}-{}-{}",
            std::process::id(),
            nanos % 1_000_000_000
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    #[tokio::test]
    async fn live_uds_ptc_resume_uses_routine_lane_and_parks_to_zero_rss() {
        let state_dir = temp_dir("rs");
        let work_dir = temp_dir("rw");
        let rt = Arc::new(
            DaemonRuntime::open(DaemonConfig::zero_config(
                state_dir.clone(),
                work_dir.clone(),
            ))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
        );
        let client_sock = rt.client_sock.clone();
        let shutdown = Arc::new(Notify::new());
        let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

        for _ in 0..80 {
            if client_sock.exists() {
                break;
            }
            if server_task.is_finished() {
                let res = server_task.await;
                panic!("serve_daemon exited before creating client.sock: {res:?}");
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(
            client_sock.exists(),
            "client.sock did not appear at {}",
            client_sock.display()
        );

        let client_sock_t = client_sock.clone();
        tokio::task::spawn_blocking(move || {
            let mut client = LocalRpcClient::connect(&client_sock_t, SocketPlane::Client)
                .unwrap_or_else(|e| panic!("connect client: {e}"));
            let req = PtcResumeReq {
                checkpoint_id: [0x21; 16],
                session_id: SessionId([0x42; 16]),
                approval_nonce: [0x77; 32],
                approved: true,
                approval_receipt: None,
                declassification: None,
            };
            let body = postcard::to_allocvec(&req).unwrap_or_else(|e| panic!("enc resume: {e}"));
            let err = match client.call_raw(CMD_PTC_RESUME, body) {
                Ok(_) => panic!("missing checkpoint/disabled PTC must return RPC error"),
                Err(e) => e,
            };
            assert!(
                err.to_string().contains("ptc_error"),
                "unexpected error: {err}"
            );
        })
        .await
        .unwrap_or_else(|e| panic!("blocking client join: {e}"));

        assert_eq!(rt.routine_worker_active_count(), 0);
        assert_eq!(rt.routine_worker_estimated_rss_bytes(), 0);

        shutdown.notify_waiters();
        let _ = tokio::time::timeout(Duration::from_secs(5), server_task).await;
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }

    #[test]
    fn live_bot_pools_reap_and_park_real_os_child_processes() {
        let state_dir = temp_dir("pools-state");
        let work_dir = temp_dir("pools-work");
        let cfg_path = state_dir.join("proxy-config.json");
        std::fs::write(&cfg_path, b"{}").unwrap_or_else(|e| panic!("write cfg: {e}"));
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))
        .unwrap_or_else(|e| panic!("open runtime: {e}"));

        // Input validation guards on spawn_bot_profile_proxy.
        let bad_hex = rt.spawn_bot_profile_proxy(
            Path::new("/bin/true"),
            "not-hex",
            &cfg_path,
            "client-a",
            "slot-1",
            b"{}",
            1_000,
        );
        assert!(matches!(bad_hex, Err(DaemonError::BadRequest(_))));

        let oversized = vec![b'a'; MAX_BROKER_STDIN_JSON_BYTES + 1];
        let valid_hex = "ab".repeat(32);
        let too_big = rt.spawn_bot_profile_proxy(
            Path::new("/bin/true"),
            &valid_hex,
            &cfg_path,
            "client-a",
            "slot-1",
            &oversized,
            1_000,
        );
        assert!(matches!(too_big, Err(DaemonError::BadRequest(_))));

        let missing_bin = rt.spawn_bot_profile_proxy(
            Path::new("/nonexistent/srx-proxy-missing"),
            &valid_hex,
            &cfg_path,
            "client-a",
            "slot-1",
            b"{}",
            1_000,
        );
        assert!(matches!(missing_bin, Err(DaemonError::Io(_))));

        // Real OS child process lifecycle for both pools.
        let proxy_child = Command::new("/bin/sleep")
            .arg("30")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn sleep proxy: {e}"));
        let worker_child = Command::new("/bin/sleep")
            .arg("30")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn sleep worker: {e}"));

        rt.register_bot_proxy_handle("client-a", "slot-live", Some(proxy_child), 16_384, 5_000)
            .unwrap_or_else(|e| panic!("register proxy: {e}"));
        rt.register_routine_worker("client-a", [0x55; 16], Some(worker_child), 32_768)
            .unwrap_or_else(|e| panic!("register worker: {e}"));

        assert_eq!(rt.bot_proxy_active_count(), 1);
        assert_eq!(rt.bot_proxy_estimated_rss_bytes(), 16_384);
        assert_eq!(rt.routine_worker_active_count(), 1);
        assert_eq!(rt.routine_worker_estimated_rss_bytes(), 32_768);

        assert_eq!(
            rt.reap_idle_bot_proxies(5_000 + BOT_PROXY_IDLE_TTL_NS, BOT_PROXY_IDLE_TTL_NS),
            1
        );
        assert_eq!(rt.bot_proxy_active_count(), 0);
        assert_eq!(rt.bot_proxy_estimated_rss_bytes(), 0);

        assert!(rt.park_routine_worker("client-a", [0x55; 16]));
        assert_eq!(rt.routine_worker_active_count(), 0);
        assert_eq!(rt.routine_worker_estimated_rss_bytes(), 0);

        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }

    #[test]
    fn live_daemon_mediates_bot_webview_cedar_inv17() {
        let state_dir = temp_dir("cedar-state");
        let work_dir = temp_dir("cedar-work");
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))
        .unwrap_or_else(|e| panic!("open runtime: {e}"));

        let base_req = PolicyRequest {
            principal_type: "Agent".to_owned(),
            principal_id: "bot-a".to_owned(),
            action: "InvokeTool".to_owned(),
            resource_type: "Tool".to_owned(),
            resource_id: "webview.submit".to_owned(),
            context: PolicyContext {
                session_id: PolicySessionId([0x41; 16]),
                autonomy_mode: AutonomyMode::SupervisedWave,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: EgressTier::AirgapLocal,
                agent_mode: AgentMode::Build,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                source_trust_rank: TrustRank::ToolOutput,
                action_risk: ActionRisk::ReadOnly,
                target_is_pinned_llm_provider: false,
                has_verified_tier3_override: false,
                human_approved: true,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                pinned_allowlist_match: false,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: SurfaceKind::Cli,
                peer_role: "owner".to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                declassification: None,
                expected_source_digest: None,
            },
        };

        // inv-17a: cross-profile without receipt denied.
        let cross = BotProfilePolicyContext {
            active_profile_slug: Some("client-a".to_owned()),
            target_profile_slug: Some("personal".to_owned()),
            has_transfer_receipt: false,
        };
        assert!(matches!(
            rt.mediate_bot_webview_rpc(&base_req, &cross, 100),
            Err(DaemonError::Policy(_))
        ));

        // inv-17b: dirty transfer with receipt denied.
        let mut dirty_req = base_req.clone();
        dirty_req.context.scrubbed_clean = false;
        let dirty_transfer = BotProfilePolicyContext {
            active_profile_slug: Some("client-a".to_owned()),
            target_profile_slug: Some("personal".to_owned()),
            has_transfer_receipt: true,
        };
        assert!(matches!(
            rt.mediate_bot_webview_rpc(&dirty_req, &dirty_transfer, 100),
            Err(DaemonError::Policy(_))
        ));

        // Same-profile clean action permitted.
        let same = BotProfilePolicyContext {
            active_profile_slug: Some("client-a".to_owned()),
            target_profile_slug: Some("client-a".to_owned()),
            has_transfer_receipt: false,
        };
        assert!(rt.mediate_bot_webview_rpc(&base_req, &same, 100).is_ok());

        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
