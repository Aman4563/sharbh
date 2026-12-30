#![forbid(unsafe_code)]

//! `CMD_LLM_SPEND` writes `spend_reservations` rows for `srx-llm`.

#[cfg(unix)]
mod unix_tests {
    use srx_proto::rpc_kind::CMD_LLM_SPEND;
    use srx_proto::{LlmSpendRequest, LocalRpcClient, SocketPlane};
    use srx_store::KernelStore;
    use srxd::server::serve_daemon;
    use srxd::{DaemonConfig, DaemonRuntime};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Notify;

    const TARGET: &str = "llm:test";

    fn temp_dir(tag: &str) -> PathBuf {
        // Keep the path short: macOS caps Unix socket paths near 104 bytes.
        let dir = std::env::temp_dir().join(format!("srxd-sp-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    fn reserve(leg_id: &str, reserved_micro_usd: u64) -> LlmSpendRequest {
        LlmSpendRequest::Reserve {
            leg_id: leg_id.to_owned(),
            request_id: "req-1".to_owned(),
            target_id: TARGET.to_owned(),
            session_id: Some([7; 16]),
            reserved_micro_usd,
            expires_ns: i64::MAX,
        }
    }

    fn settle(leg_id: &str, settled_micro_usd: u64) -> LlmSpendRequest {
        LlmSpendRequest::Settle {
            leg_id: leg_id.to_owned(),
            settled_micro_usd,
            settled_estimated: false,
        }
    }

    fn call(client: &mut LocalRpcClient, req: &LlmSpendRequest) -> Result<(), String> {
        let body = serde_json::to_vec(req).map_err(|e| e.to_string())?;
        client
            .call_raw(CMD_LLM_SPEND, body)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn spend_rpc_writes_and_finalizes_rows() {
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");
        let rt = Arc::new(
            DaemonRuntime::open(DaemonConfig::zero_config(
                state_dir.clone(),
                work_dir.clone(),
            ))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
        );
        let shutdown = Arc::new(Notify::new());
        let server = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));
        for _ in 0..500 {
            if rt.client_sock.exists() && rt.admin_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        let admin_sock = rt.admin_sock.clone();
        let client_sock = rt.client_sock.clone();
        let done = tokio::task::spawn_blocking(move || {
            let mut admin = LocalRpcClient::connect(&admin_sock, SocketPlane::Admin)
                .unwrap_or_else(|e| panic!("admin: {e}"));

            call(&mut admin, &reserve("leg-a", 500)).unwrap_or_else(|e| panic!("reserve: {e}"));
            assert!(call(&mut admin, &reserve("leg-a", 500)).is_err());
            call(&mut admin, &settle("leg-a", 120)).unwrap_or_else(|e| panic!("settle: {e}"));
            assert!(
                call(&mut admin, &settle("leg-a", 1)).is_err(),
                "settled twice"
            );

            call(&mut admin, &reserve("leg-b", 300)).unwrap_or_else(|e| panic!("reserve: {e}"));
            let release = LlmSpendRequest::Release {
                leg_id: "leg-b".to_owned(),
            };
            call(&mut admin, &release).unwrap_or_else(|e| panic!("release: {e}"));
            assert!(call(&mut admin, &release).is_err(), "released twice");

            assert!(call(&mut admin, &reserve("leg-c", u64::MAX)).is_err());

            let long_leg = "x".repeat(129);
            for bad_leg in ["", long_leg.as_str(), "bad\nleg", "bad\u{202e}leg"] {
                assert!(call(&mut admin, &settle(bad_leg, 1)).is_err());
                assert!(
                    call(
                        &mut admin,
                        &LlmSpendRequest::Release {
                            leg_id: bad_leg.to_owned(),
                        }
                    )
                    .is_err()
                );
            }
            assert!(
                call(
                    &mut admin,
                    &LlmSpendRequest::Reserve {
                        leg_id: "leg-bidi-target".to_owned(),
                        request_id: "req-1".to_owned(),
                        target_id: "llm:\u{202e}evil".to_owned(),
                        session_id: Some([7; 16]),
                        reserved_micro_usd: 1,
                        expires_ns: i64::MAX,
                    }
                )
                .is_err()
            );
            assert!(
                call(
                    &mut admin,
                    &LlmSpendRequest::Reserve {
                        leg_id: "leg-bad-exp".to_owned(),
                        request_id: "req-1".to_owned(),
                        target_id: TARGET.to_owned(),
                        session_id: Some([7; 16]),
                        reserved_micro_usd: 1,
                        expires_ns: 0,
                    }
                )
                .is_err()
            );

            let mut client = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                .unwrap_or_else(|e| panic!("client: {e}"));
            assert!(call(&mut client, &reserve("leg-d", 1)).is_err());

            // Left open so the stored total proves reservations are persisted.
            call(&mut admin, &reserve("leg-e", 30)).unwrap_or_else(|e| panic!("reserve: {e}"));
        })
        .await;
        done.unwrap_or_else(|e| panic!("spend rpc checks: {e}"));

        // The running daemon holds the database custody lock, so read after it stops.
        shutdown.notify_waiters();
        let _ = server.await;
        drop(rt);
        let kernel_db = state_dir.join("srx-kernel.db");
        let mut store = KernelStore::open(&kernel_db);
        for _ in 0..500 {
            if store.is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
            store = KernelStore::open(&kernel_db);
        }
        let total = store
            .unwrap_or_else(|e| panic!("open db: {e}"))
            .sum_target_spend_micro_usd(TARGET)
            .unwrap_or_else(|e| panic!("sum: {e}"));
        // leg-a settled at 120, leg-b released, leg-e still reserved at 30.
        assert_eq!(total.0, 150);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
