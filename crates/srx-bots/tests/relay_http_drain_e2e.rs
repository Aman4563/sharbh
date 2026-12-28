#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live multi-process E2E test verifying:
//! `srx-relay::serve_gateway` (14 d SegmentedMailboxStore across restart)
//! -> `srx-bots` HTTP `peek`/`ack` drain loop + `srx-bots webhook drain --json` CLI
//! -> `srx-bots.db` step intents + encrypted CAS offload + DLQ
//! -> live `srxd` `CMD_RUN_CREATE` / `CMD_TASK_CREATE` / `CMD_RUN_LIST`.

#[cfg(unix)]
mod unix_relay_http_drain_e2e {
    use hmac::{Hmac, Mac};
    use sha2::{Digest, Sha256};
    use srx_bots::{
        BotStateStore, RelayHttpDrainConfig, RelayWebhookDrainer, RelayedWebhookPayload,
        WebhookConfig, WebhookProviderProfile, WebhookVerifier, create_profile_space,
        drain_relay_to_profile, encode_chunk_frame, list_step_intents,
        profile_space::derive_profile_subkey_hkdf,
    };
    use srx_proto::{CMD_RUN_LIST, LocalRpcClient, RunRecord, SocketPlane};
    use srx_relay::{BlindMailboxEnvelope, GatewayConfig, serve_gateway, split_webhook_chunks};
    use std::fs;
    use std::net::SocketAddr;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::sync::Arc;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::Notify;

    type HmacSha256 = Hmac<Sha256>;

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
        let dir = std::env::temp_dir().join(format!("srx-hd-{tag}-{}-{nanos}", std::process::id()));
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
        panic!("missing {name} binary (build `srxd` and `srx-bots` first)");
    }

    fn hex_lower(bytes: &[u8]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
        out
    }

    fn slack_sig(secret: &[u8], ts: i64, body: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(secret).unwrap_or_else(|e| panic!("hmac: {e}"));
        let ts_str = ts.to_string();
        mac.update(b"v0:");
        mac.update(ts_str.as_bytes());
        mac.update(b":");
        mac.update(body);
        format!("v0={}", hex_lower(&mac.finalize().into_bytes()))
    }

    fn github_sig(secret: &[u8], body: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(secret).unwrap_or_else(|e| panic!("hmac: {e}"));
        mac.update(body);
        format!("sha256={}", hex_lower(&mac.finalize().into_bytes()))
    }

    async fn http_post_json(
        addr: SocketAddr,
        path: &str,
        token: &str,
        body: &serde_json::Value,
    ) -> (u16, serde_json::Value) {
        let mut stream = TcpStream::connect(addr)
            .await
            .unwrap_or_else(|e| panic!("connect {addr}: {e}"));
        let payload = serde_json::to_vec(body).unwrap_or_else(|e| panic!("encode json: {e}"));
        let req = format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len()
        );
        stream
            .write_all(req.as_bytes())
            .await
            .unwrap_or_else(|e| panic!("write head: {e}"));
        stream
            .write_all(&payload)
            .await
            .unwrap_or_else(|e| panic!("write body: {e}"));
        let mut raw = Vec::new();
        stream
            .read_to_end(&mut raw)
            .await
            .unwrap_or_else(|e| panic!("read resp: {e}"));
        let text = String::from_utf8_lossy(&raw);
        let (_, resp_body) = text
            .split_once("\r\n\r\n")
            .unwrap_or_else(|| panic!("bad HTTP resp: {text}"));
        let status = text
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);
        let json = serde_json::from_str(resp_body)
            .unwrap_or_else(|e| panic!("decode json '{resp_body}': {e}"));
        (status, json)
    }

    async fn start_gateway(
        state_dir: PathBuf,
        token: &str,
    ) -> (SocketAddr, Arc<Notify>, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap_or_else(|e| panic!("bind: {e}"));
        let addr = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("local_addr: {e}"));
        let shutdown = Arc::new(Notify::new());
        let cfg = GatewayConfig {
            listen_addr: addr.to_string(),
            state_dir,
            bearer_token: Some(token.to_owned()),
            allow_lan: false,
            allowed_origin: None,
        };
        let stop = Arc::clone(&shutdown);
        let task = tokio::spawn(async move {
            let _ = serve_gateway(cfg, listener, stop).await;
        });
        (addr, shutdown, task)
    }

    #[tokio::test]
    async fn live_relay_http_drain_persists_cas_dispatches_srxd_and_runs_cli() {
        let srxd_bin = find_bin("srxd");
        let bots_bin = find_bin("srx-bots");
        let daemon_state = temp_dir("dm-st");
        let daemon_work = temp_dir("dm-wk");
        let relay_state = temp_dir("rly");
        let bots_state = temp_dir("bots");
        let secrets_dir = temp_dir("sec");

        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args([
                    "--state-dir",
                    &daemon_state.0.to_string_lossy(),
                    "--workspace",
                    &daemon_work.0.to_string_lossy(),
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );
        let client_sock = daemon_state.0.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !client_sock.exists() && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(client_sock.exists(), "srxd client.sock did not appear");

        let token = "tok-live-relay-drain-e2e";
        let secret = b"whsec_live_relay_drain_signing_key".to_vec();
        let recipient = [0x42u8; 32];
        let recipient_hex = hex_lower(&recipient);
        let sender = [0x99u8; 32];
        let sender_hex = hex_lower(&sender);
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(1_700_000_000);
        let now_ns = now_secs * 1_000_000_000;

        // 1. Start gateway #1 and deposit chunked 130 KiB GitHub + Slack + forged Slack.
        let (addr1, stop1, task1) = start_gateway(relay_state.0.clone(), token).await;
        let gh_body = vec![b'G'; 130 * 1024];
        let gh_payload = RelayedWebhookPayload {
            provider: WebhookProviderProfile::GitHub,
            signature_header: github_sig(&secret, &gh_body),
            timestamp_secs: None,
            delivery_key: Some("11111111-2222-3333-4444-555555555555".to_owned()),
            received_ns: now_ns,
            raw_body: gh_body,
        };
        let gh_bytes = serde_json::to_vec(&gh_payload).unwrap_or_else(|e| panic!("ser gh: {e}"));
        let (gh_chunks, gh_manifest) =
            split_webhook_chunks(&gh_bytes).unwrap_or_else(|e| panic!("split gh: {e}"));
        assert_eq!(gh_chunks.len(), 7);

        for (idx, chunk) in gh_chunks.iter().enumerate() {
            let wrap_bytes =
                encode_chunk_frame(&gh_manifest, idx as u8, gh_chunks.len() as u8, chunk);
            let padded = BlindMailboxEnvelope::new_padded(
                [0x10 + idx as u8; 16],
                recipient,
                sender,
                now_ns + 1_000_000_000_000,
                &wrap_bytes,
            )
            .unwrap_or_else(|e| panic!("pad chunk {idx}: {e}"));
            let dep = serde_json::json!({
                "envelope_id_hex": hex_lower(&[0x10 + idx as u8; 16]),
                "recipient_node_id_hex": recipient_hex,
                "sender_node_id_hex": sender_hex,
                "ttl_secs": 1_209_600u64,
                "ciphertext_hex": hex_lower(&padded.mls_ciphertext),
            });
            let (st, resp) =
                http_post_json(addr1, "/api/v1/identity/mailbox/deposit", token, &dep).await;
            assert_eq!(st, 200, "deposit gh chunk {idx}: {resp}");
        }

        let slack_body = br#"{"event":{"type":"app_mention","text":"deploy check"}}"#.to_vec();
        let slack_payload = RelayedWebhookPayload {
            provider: WebhookProviderProfile::Slack,
            signature_header: slack_sig(&secret, now_secs, &slack_body),
            timestamp_secs: Some(now_secs),
            delivery_key: Some("Ev01SLACK".to_owned()),
            received_ns: now_ns,
            raw_body: slack_body,
        };
        let slack_bytes =
            serde_json::to_vec(&slack_payload).unwrap_or_else(|e| panic!("ser slack: {e}"));
        let slack_padded = BlindMailboxEnvelope::new_padded(
            [0x20u8; 16],
            recipient,
            sender,
            now_ns + 1_000_000_000_000,
            &slack_bytes,
        )
        .unwrap_or_else(|e| panic!("pad slack: {e}"));
        let (st, resp) = http_post_json(
            addr1,
            "/api/v1/identity/mailbox/deposit",
            token,
            &serde_json::json!({
                "envelope_id_hex": hex_lower(&[0x20u8; 16]),
                "recipient_node_id_hex": recipient_hex,
                "sender_node_id_hex": sender_hex,
                "ttl_secs": 1_209_600u64,
                "ciphertext_hex": hex_lower(&slack_padded.mls_ciphertext),
            }),
        )
        .await;
        assert_eq!(st, 200, "deposit slack: {resp}");

        let forged_payload = RelayedWebhookPayload {
            provider: WebhookProviderProfile::Slack,
            signature_header: format!("v0={}", "00".repeat(32)),
            timestamp_secs: Some(now_secs),
            delivery_key: Some("Ev01FORGED".to_owned()),
            received_ns: now_ns,
            raw_body: br#"{"event":"forged"}"#.to_vec(),
        };
        let forged_bytes =
            serde_json::to_vec(&forged_payload).unwrap_or_else(|e| panic!("ser forged: {e}"));
        let forged_padded = BlindMailboxEnvelope::new_padded(
            [0x30u8; 16],
            recipient,
            sender,
            now_ns + 1_000_000_000_000,
            &forged_bytes,
        )
        .unwrap_or_else(|e| panic!("pad forged: {e}"));
        let (st, resp) = http_post_json(
            addr1,
            "/api/v1/identity/mailbox/deposit",
            token,
            &serde_json::json!({
                "envelope_id_hex": hex_lower(&[0x30u8; 16]),
                "recipient_node_id_hex": recipient_hex,
                "sender_node_id_hex": sender_hex,
                "ttl_secs": 1_209_600u64,
                "ciphertext_hex": hex_lower(&forged_padded.mls_ciphertext),
            }),
        )
        .await;
        assert_eq!(st, 200, "deposit forged: {resp}");

        // Restart gateway BEFORE draining to prove 14 d persistence!
        stop1.notify_waiters();
        let _ = task1.await;
        let (addr2, stop2, task2) = start_gateway(relay_state.0.clone(), token).await;

        // 2. Drain via library API against live gateway #2 and live srxd.
        let bots_base = bots_state.0.clone();
        let dm_dir = daemon_state.0.clone();
        let secret_clone = secret.clone();
        let report = tokio::task::spawn_blocking(move || {
            let handle = create_profile_space(&bots_base, "ops-bot")
                .unwrap_or_else(|e| panic!("create profile: {e}"));
            let store_arc = Arc::new(
                BotStateStore::open(&handle.db_path).unwrap_or_else(|e| panic!("open store: {e}")),
            );
            let mut wh_cfg =
                WebhookConfig::new(secret_clone.clone()).unwrap_or_else(|e| panic!("cfg: {e}"));
            wh_cfg.max_body_bytes = 1024 * 1024;
            let mut drainer =
                RelayWebhookDrainer::new(WebhookVerifier::with_state_store(wh_cfg, store_arc));
            let seed: [u8; 32] = Sha256::digest(&secret_clone).into();
            let subkey = derive_profile_subkey_hkdf(&seed, "ops-bot")
                .unwrap_or_else(|e| panic!("hkdf: {e}"));
            let drain_cfg = RelayHttpDrainConfig {
                relay_addr: addr2.to_string(),
                bearer_token: token.to_owned(),
                recipient_node_id: recipient,
                batch_limit: 16,
                max_batches: 8,
                allow_remote: false,
                daemon_state_dir: Some(dm_dir),
            };
            let rep = drain_relay_to_profile(&drain_cfg, &handle, &subkey, &mut drainer, now_ns)
                .unwrap_or_else(|e| panic!("drain: {e}"));
            let intents =
                list_step_intents(&handle.store).unwrap_or_else(|e| panic!("intents: {e}"));
            let dlq = handle
                .store
                .list_webhook_dlq(10)
                .unwrap_or_else(|e| panic!("dlq: {e}"));
            let cas_files = fs::read_dir(&handle.cas_dir)
                .unwrap_or_else(|e| panic!("readdir cas: {e}"))
                .filter_map(Result::ok)
                .count();
            let empty_rep =
                drain_relay_to_profile(&drain_cfg, &handle, &subkey, &mut drainer, now_ns + 1_000)
                    .unwrap_or_else(|e| panic!("drain 2: {e}"));
            (rep, intents.len(), dlq.len(), cas_files, empty_rep)
        })
        .await
        .unwrap_or_else(|e| panic!("join drain: {e}"));

        let (rep, intent_count, dlq_count, cas_files, empty_rep) = report;
        assert_eq!(rep.verified_webhooks, 2);
        assert_eq!(rep.rejected_envelopes, 1);
        assert_eq!(rep.acked_envelopes, 9);
        assert_eq!(rep.dispatched_routines.len(), 2);
        for d in &rep.dispatched_routines {
            assert!(d.daemon_run_id.is_some());
            assert!(d.daemon_task_id.is_some());
        }
        assert_eq!(intent_count, 2);
        assert_eq!(dlq_count, 1);
        assert!(
            cas_files >= 1,
            "expected encrypted CAS blob for 130 KiB payload"
        );
        assert_eq!(empty_rep.peeked_envelopes, 0);

        // Confirm both bot runs exist in live srxd via CMD_RUN_LIST.
        let sock_check = client_sock.clone();
        let runs: Vec<RunRecord> = tokio::task::spawn_blocking(move || {
            let mut client = LocalRpcClient::connect(&sock_check, SocketPlane::Client)
                .unwrap_or_else(|e| panic!("connect srxd: {e}"));
            let raw = client
                .call_raw(CMD_RUN_LIST, Vec::new())
                .unwrap_or_else(|e| panic!("CMD_RUN_LIST: {e}"));
            serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("decode runs: {e}"))
        })
        .await
        .unwrap_or_else(|e| panic!("join run list: {e}"));
        assert!(
            runs.iter()
                .filter(|r| r.name.starts_with("bot:ops-bot:"))
                .count()
                >= 2,
            "expected >= 2 bot runs in srxd, got {runs:?}"
        );

        // 3. Deposit one more Slack webhook and drain it via `srx-bots webhook drain --json` CLI.
        let slack2_body = br#"{"event":{"type":"app_mention","text":"cli check"}}"#.to_vec();
        let slack2_payload = RelayedWebhookPayload {
            provider: WebhookProviderProfile::Slack,
            signature_header: slack_sig(&secret, now_secs, &slack2_body),
            timestamp_secs: Some(now_secs),
            delivery_key: Some("Ev02SLACKCLI".to_owned()),
            received_ns: now_ns,
            raw_body: slack2_body,
        };
        let slack2_bytes =
            serde_json::to_vec(&slack2_payload).unwrap_or_else(|e| panic!("ser slack2: {e}"));
        let slack2_padded = BlindMailboxEnvelope::new_padded(
            [0x40u8; 16],
            recipient,
            sender,
            now_ns + 1_000_000_000_000,
            &slack2_bytes,
        )
        .unwrap_or_else(|e| panic!("pad slack2: {e}"));
        let (st, _) = http_post_json(
            addr2,
            "/api/v1/identity/mailbox/deposit",
            token,
            &serde_json::json!({
                "envelope_id_hex": hex_lower(&[0x40u8; 16]),
                "recipient_node_id_hex": recipient_hex,
                "sender_node_id_hex": sender_hex,
                "ttl_secs": 1_209_600u64,
                "ciphertext_hex": hex_lower(&slack2_padded.mls_ciphertext),
            }),
        )
        .await;
        assert_eq!(st, 200);

        let token_path = secrets_dir.0.join("token");
        let secret_path = secrets_dir.0.join("secret");
        fs::write(&token_path, token).unwrap_or_else(|e| panic!("write token: {e}"));
        fs::write(&secret_path, &secret).unwrap_or_else(|e| panic!("write secret: {e}"));

        let daemon_dir_arg = daemon_state.0.to_string_lossy().into_owned();
        let bots_dir_arg = bots_state.0.to_string_lossy().into_owned();
        let relay_addr_arg = addr2.to_string();
        let token_path_arg = token_path.to_string_lossy().into_owned();
        let secret_path_arg = secret_path.to_string_lossy().into_owned();
        let recipient_hex_arg = recipient_hex.clone();
        let cli_out = tokio::task::spawn_blocking(move || {
            Command::new(&bots_bin)
                .args([
                    "webhook",
                    "drain",
                    "ops-bot",
                    "--relay-addr",
                    &relay_addr_arg,
                    "--token-file",
                    &token_path_arg,
                    "--recipient-hex",
                    &recipient_hex_arg,
                    "--secret-file",
                    &secret_path_arg,
                    "--daemon-state-dir",
                    &daemon_dir_arg,
                    "--state-dir",
                    &bots_dir_arg,
                    "--json",
                ])
                .output()
                .unwrap_or_else(|e| panic!("run srx-bots webhook drain: {e}"))
        })
        .await
        .unwrap_or_else(|e| panic!("join cli drain: {e}"));
        assert!(
            cli_out.status.success(),
            "srx-bots webhook drain failed: {}",
            String::from_utf8_lossy(&cli_out.stderr)
        );
        let cli_json: serde_json::Value = serde_json::from_slice(&cli_out.stdout)
            .unwrap_or_else(|e| panic!("decode cli json: {e}"));
        assert_eq!(
            cli_json
                .get("verified_webhooks")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );
        assert_eq!(
            cli_json
                .get("acked_envelopes")
                .and_then(serde_json::Value::as_u64),
            Some(1)
        );

        stop2.notify_waiters();
        let _ = task2.await;
    }
}
