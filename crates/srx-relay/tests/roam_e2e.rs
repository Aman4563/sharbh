#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` Pi Roam E2E suite for `srx-relay` HTTP Gateway (`FF-241..=FF-248`, Checkpoint `0K`).

#[cfg(unix)]
mod unix_roam_relay_tests {
    use serde_json::{Value, json};
    use srx_relay::{GatewayConfig, serve_gateway};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::sync::Arc;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::Notify;

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let dir = std::env::temp_dir().join(format!("srx-roam-rel-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        dir
    }

    fn find_srxd() -> PathBuf {
        let relay_bin = Path::new(env!("CARGO_BIN_EXE_srx-relay"));
        if let Some(dir) = relay_bin.parent() {
            for cand in [
                dir.join("srxd"),
                dir.parent().map(|p| p.join("srxd")).unwrap_or_default(),
            ] {
                if cand.is_file() {
                    return cand;
                }
            }
        }
        panic!("missing sibling srxd binary (run `cargo build -p srxd --bin srxd`)");
    }

    async fn http_raw(port: u16, raw: &str) -> (String, String) {
        let mut s = TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap_or_else(|e| panic!("connect: {e}"));
        s.write_all(raw.as_bytes())
            .await
            .unwrap_or_else(|e| panic!("write: {e}"));
        let mut out = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(5), s.read_to_end(&mut out))
            .await
            .unwrap_or_else(|_| panic!("http read timeout for: {raw}"));
        let text = String::from_utf8_lossy(&out).into_owned();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        (head.to_owned(), body.to_owned())
    }

    async fn http_get_host(port: u16, path: &str, host: &str, token: &str) -> (String, String) {
        let raw =
            format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {token}\r\n\r\n");
        http_raw(port, &raw).await
    }

    async fn http_post(port: u16, path: &str, token: &str, body: &str) -> (String, String) {
        let raw = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        http_raw(port, &raw).await
    }

    async fn http_post_with_surface(
        port: u16,
        path: &str,
        token: &str,
        surface: &str,
        body: &str,
    ) -> (String, String) {
        let raw = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nX-SRX-Surface: {surface}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        http_raw(port, &raw).await
    }

    #[tokio::test]
    async fn live_relay_roam_plugins_docs_places_invites_handoff_and_guards() {
        let srxd_bin = find_srxd();
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");

        // Seed InstanceFolder plugin + README.md and shadowed SharedFolder copy.
        let inst_dir = state_dir.join("plugins/acme-hello");
        std::fs::create_dir_all(&inst_dir).unwrap_or_else(|e| panic!("mkdir inst: {e}"));
        std::fs::write(
            inst_dir.join("plugin.json"),
            r#"{"name":"acme.hello","version":"1.0.0","title":"Hello","description":"Instance plugin."}"#,
        )
        .unwrap_or_else(|e| panic!("write inst manifest: {e}"));
        std::fs::write(
            inst_dir.join("README.md"),
            "# Hello\n\n## Usage\nRun it.\n\n## Extra\nTail.\n",
        )
        .unwrap_or_else(|e| panic!("write readme: {e}"));
        std::fs::create_dir_all(inst_dir.join("docs"))
            .unwrap_or_else(|e| panic!("mkdir docs: {e}"));
        std::fs::write(
            inst_dir.join("docs/guide.md"),
            "# Guide\n\n## Details\nSubdoc body.\n",
        )
        .unwrap_or_else(|e| panic!("write guide.md: {e}"));

        let shared_dir = state_dir.join("shared-plugins/acme-hello");
        std::fs::create_dir_all(&shared_dir).unwrap_or_else(|e| panic!("mkdir shared: {e}"));
        std::fs::write(
            shared_dir.join("plugin.json"),
            r#"{"name":"acme.hello","version":"0.9.0","title":"Hello Old","description":"Shared copy."}"#,
        )
        .unwrap_or_else(|e| panic!("write shared manifest: {e}"));

        let dep_dir = state_dir.join("plugins/acme-dep");
        std::fs::create_dir_all(&dep_dir).unwrap_or_else(|e| panic!("mkdir dep: {e}"));
        std::fs::write(
            dep_dir.join("plugin.json"),
            r#"{"name":"acme.dep","version":"1.0.0","title":"Dep","description":"Depends on canvas.","requires":["srx.canvas"]}"#,
        )
        .unwrap_or_else(|e| panic!("write dep manifest: {e}"));

        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args([
                    "--state-dir",
                    &state_dir.to_string_lossy(),
                    "--workspace",
                    &work_dir.to_string_lossy(),
                ])
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );
        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !sock.exists() && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap_or_else(|e| panic!("bind: {e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("local_addr: {e}"))
            .port();
        let root_token = "relay-roam-root-token";
        let cfg = GatewayConfig {
            listen_addr: format!("127.0.0.1:{port}"),
            state_dir: state_dir.clone(),
            bearer_token: Some(root_token.to_owned()),
            allow_lan: false,
            allowed_origin: None,
        };
        let shutdown = Arc::new(Notify::new());
        let srv = tokio::spawn(serve_gateway(cfg, listener, Arc::clone(&shutdown)));

        // 1. Plugin list: 44 built-ins + active InstanceFolder + shadowed SharedFolder
        let (h, b) = http_get_host(port, "/api/v1/roam/plugins", "localhost", root_token).await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let pj: Value = serde_json::from_str(&b).unwrap_or_default();
        let plugins = pj["plugins"].as_array().cloned().unwrap_or_default();
        assert!(
            plugins.len() >= 46,
            "expected >=46 plugins, got {}",
            plugins.len()
        );
        assert!(
            plugins
                .iter()
                .any(|p| p["name"] == "acme.hello" && p["verdict"] == 0)
        );
        assert!(
            plugins
                .iter()
                .any(|p| p["name"] == "acme.hello" && p["verdict"] == 2)
        );

        // 2. Toggle required plugin refused; optional plugin toggles off and back on
        let (h, _b) = http_post(
            port,
            "/api/v1/roam/plugins/toggle",
            root_token,
            r#"{"name":"srx.auth","enabled":false,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            !h.starts_with("HTTP/1.1 200 OK"),
            "required plugin must refuse: {h}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/plugins/toggle",
            root_token,
            r#"{"name":"srx.canvas","enabled":false,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"enabled\":false"),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/plugins/toggle",
            root_token,
            r#"{"name":"srx.canvas","enabled":true,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"enabled\":true"),
            "{h} {b}"
        );

        // 3. Apply reloads without restart
        let (h, b) = http_post(port, "/api/v1/roam/plugins/apply", root_token, "{}").await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"reloaded\":true"),
            "{h} {b}"
        );

        // 4. Docs reads real README.md outline and Usage section
        let (h, b) = http_post(
            port,
            "/api/v1/roam/docs",
            root_token,
            r#"{"doc":"acme.hello","outline":true}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("## Usage"),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/docs",
            root_token,
            r#"{"doc":"acme.hello","outline":false,"section":"Usage"}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("Run it.") && !b.contains("Tail."),
            "{h} {b}"
        );

        // 5. Place create, MovePreview dry-run, real move, cycle rejection, archive & restore
        for pid in ["p-a", "p-b"] {
            let body = json!({
                "place_id": pid,
                "parent_id": "global",
                "kind": 1,
                "title": pid,
                "private_flag": false,
                "inherit_things": true,
                "pinned": false,
                "archived": false,
                "updated_ns": 1
            })
            .to_string();
            let (h, b) = http_post(port, "/api/v1/roam/places", root_token, &body).await;
            assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        }
        let (h, b) = http_post(
            port,
            "/api/v1/roam/places/move",
            root_token,
            r#"{"place_id":"p-a","target_parent_id":"p-b","dry_run":true,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"moved\":false"),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/places/move",
            root_token,
            r#"{"place_id":"p-a","target_parent_id":"p-b","dry_run":false,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"moved\":true"),
            "{h} {b}"
        );

        // Cycle rejection: moving parent p-b into its child p-a
        let (h, _b) = http_post(
            port,
            "/api/v1/roam/places/move",
            root_token,
            r#"{"place_id":"p-b","target_parent_id":"p-a","dry_run":false,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            !h.starts_with("HTTP/1.1 200 OK"),
            "cycle move must fail: {h}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/places/archive",
            root_token,
            r#"{"place_id":"p-b","restore":false,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"affected_places\":2"),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/things",
            root_token,
            r#"{"thing_id":"cfg-relay-1","place_id":"global","kind":3,"inherit_mode":1,"title":"Relay Rules","payload_json":"{}","updated_ns":0}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");

        let (h, b) = http_get_host(port, "/api/v1/roam/places", "localhost", root_token).await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        assert!(!b.contains("\"p-b\"") && !b.contains("cfg-relay-1"), "{b}");

        let (h, b) = http_get_host(
            port,
            "/api/v1/roam/places?include_archived=1&all=1",
            "localhost",
            root_token,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        assert!(b.contains("\"p-b\"") && b.contains("cfg-relay-1"), "{b}");

        let (h, b) = http_post(
            port,
            "/api/v1/roam/places/archive",
            root_token,
            r#"{"place_id":"p-b","restore":true,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"archived\":false"),
            "{h} {b}"
        );

        // 6. Invite create (refuse Admin=4), list, revoke
        let (h, _b) = http_post(
            port,
            "/api/v1/roam/invites",
            root_token,
            r#"{"scope_place_id":"global","role":4,"max_uses":1,"ttl_secs":3600,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            !h.starts_with("HTTP/1.1 200 OK"),
            "Admin invite must refuse: {h}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/invites",
            root_token,
            r#"{"scope_place_id":"global","role":2,"max_uses":2,"ttl_secs":3600,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let inv: Value = serde_json::from_str(&b).unwrap_or_default();
        let inv_id = inv["invite_id"].as_str().unwrap_or_default().to_owned();

        let (h, b) = http_get_host(port, "/api/v1/roam/invites", "localhost", root_token).await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains(&inv_id),
            "{h} {b}"
        );

        let (h, b) = http_post(
            port,
            "/api/v1/roam/invites/revoke",
            root_token,
            &json!({ "invite_id": inv_id, "is_tv_kiosk": false }).to_string(),
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");

        // 7. Handoff scrubs fake token + search locates scrubbed summary
        let (h, b) = http_post(
            port,
            "/api/v1/roam/handoff",
            root_token,
            r#"{"session_id":"s-e2e","summary":"handoff-marker ghp_1234567890abcdefghijklmnopqrstuvwx99","is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"secrets_redacted\":true"),
            "{h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/search",
            root_token,
            r#"{"query":"handoff-marker","limit":10}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK")
                && b.contains("handoff-marker")
                && !b.contains("ghp_1234567890"),
            "{h} {b}"
        );

        // 8. DNS-rebinding Host header guard returns 403
        let (h, _b) = http_get_host(port, "/api/v1/roam/plugins", "evil.example", root_token).await;
        assert!(
            h.starts_with("HTTP/1.1 403"),
            "DNS rebinding host must be 403: {h}"
        );

        // 9. TV kiosk paired token is read-only and returns 403 on Roam mutations
        let (tv_h, tv_b) = http_post(
            port,
            "/api/v1/pairs",
            root_token,
            r#"{"surface":"tv","ttl_secs":120}"#,
        )
        .await;
        assert!(tv_h.starts_with("HTTP/1.1 200 OK"), "{tv_h} {tv_b}");
        let tv_j: Value = serde_json::from_str(&tv_b).unwrap_or_default();
        let dev_id = tv_j["id"].as_str().unwrap_or_default().to_owned();
        let tv_tok = tv_j["ticket_code"].as_str().unwrap_or_default().to_owned();
        let (ap_h, ap_b) = http_post(
            port,
            "/api/v1/pairs/approve",
            root_token,
            &json!({ "device_id": dev_id, "approve": true, "actor": "test" }).to_string(),
        )
        .await;
        assert!(ap_h.starts_with("HTTP/1.1 200 OK"), "{ap_h} {ap_b}");

        let (k_post, _kb) = http_post(
            port,
            "/api/v1/roam/plugins/toggle",
            &tv_tok,
            r#"{"name":"srx.canvas","enabled":false,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            k_post.starts_with("HTTP/1.1 403"),
            "tv kiosk must be 403: {k_post}"
        );
        let (k_inv, _kib) = http_get_host(port, "/api/v1/roam/invites", "localhost", &tv_tok).await;
        assert!(
            k_inv.starts_with("HTTP/1.1 403"),
            "tv kiosk GET invites must be 403: {k_inv}"
        );

        // 10. Canvas append, alias "add", list, and undo
        let (h, b) = http_post(
            port,
            "/api/v1/roam/canvas",
            root_token,
            r#"{"place_id":"global","author_id":"e2e","action":"add","tool":2,"payload_json":"{\"text\":\"wave9-note\"}","is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("wave9-note"),
            "{h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/canvas",
            root_token,
            r#"{"place_id":"global","author_id":"e2e","action":"undo","tool":2,"payload_json":"","is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && !b.contains("wave9-note"),
            "{h} {b}"
        );

        // 11. Onboarding bitmask OR and explicit reset: true
        let (h, b) = http_post(
            port,
            "/api/v1/roam/onboarding",
            root_token,
            r#"{"profile_id":"default","completed_mask":1,"current_step":1,"dismissed":false,"updated_ns":10}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"completed_mask\":1"),
            "{h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/onboarding",
            root_token,
            r#"{"profile_id":"default","completed_mask":3,"current_step":2,"dismissed":false,"updated_ns":20}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"completed_mask\":3"),
            "{h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/onboarding",
            root_token,
            r#"{"profile_id":"default","completed_mask":0,"current_step":0,"dismissed":false,"reset":true,"updated_ns":30}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"completed_mask\":0"),
            "{h} {b}"
        );

        // 12. Live steps/session-info counts and updated SQLite wording
        let (h, b) = http_post(
            port,
            "/api/v1/roam/steps",
            root_token,
            r#"{"session_id":"s-e2e"}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK")
                && b.contains("3 active / 0 archived places")
                && b.contains("SQLite STRICT Roam tables active"),
            "{h} {b}"
        );

        // 13. Toggle creates internal override row that must not leak into places/list things
        let (h, _b) = http_post(
            port,
            "/api/v1/roam/plugins/toggle",
            root_token,
            r#"{"name":"srx.canvas","enabled":false,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h}");
        let (h, b) = http_post(
            port,
            "/api/v1/roam/places/list",
            root_token,
            r#"{"include_archived":true,"include_config_things":true,"limit":100}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && !b.contains("plugin:srx.canvas"),
            "internal plugin override leaked into places/list: {h} {b}"
        );

        // 14. Transactional invite redemption increments used_count and rejects reuse past max_uses
        let (h, b) = http_post(
            port,
            "/api/v1/roam/invites",
            root_token,
            r#"{"scope_place_id":"global","role":2,"max_uses":1,"ttl_secs":3600,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let inv2: Value = serde_json::from_str(&b).unwrap_or_default();
        let inv2_slug = inv2["slug"].as_str().unwrap_or_default().to_owned();
        let inv2_id = inv2["invite_id"].as_str().unwrap_or_default().to_owned();
        let (h, b) = http_post(
            port,
            "/api/v1/roam/invites/redeem",
            root_token,
            &json!({
                "place_id": "global",
                "principal_id": "alice-e2e",
                "principal_kind": "User",
                "role": 2,
                "invite_slug": inv2_slug,
                "is_tv_kiosk": false
            })
            .to_string(),
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"accepted\":true"),
            "redeem failed: {h} {b}"
        );
        let (h, b) = http_get_host(port, "/api/v1/roam/invites", "localhost", root_token).await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let list_j: Value = serde_json::from_str(&b).unwrap_or_default();
        let redeemed_row = list_j["invites"]
            .as_array()
            .and_then(|arr| arr.iter().find(|r| r["invite_id"] == inv2_id))
            .unwrap_or(&Value::Null);
        assert_eq!(redeemed_row["used_count"], 1, "expected used_count=1: {b}");
        let (h, _b) = http_post(
            port,
            "/api/v1/roam/invites/redeem",
            root_token,
            &json!({
                "place_id": "global",
                "principal_id": "bob-e2e",
                "principal_kind": "User",
                "role": 2,
                "invite_slug": inv2_slug,
                "is_tv_kiosk": false
            })
            .to_string(),
        )
        .await;
        assert!(
            !h.starts_with("HTTP/1.1 200 OK"),
            "redeem past max_uses must fail: {h}"
        );
        let (h, _b) = http_post(
            port,
            "/api/v1/roam/invites/redeem",
            root_token,
            r#"{"place_id":"global","principal_id":"bob-e2e","principal_kind":"User","role":2,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 400"),
            "redeem without invite_slug must return 400: {h}"
        );

        // 15. Inbox creation (decision="create") -> list -> resolve ("submitted")
        let (h, b) = http_post(
            port,
            "/api/v1/roam/inbox/respond",
            root_token,
            r#"{"request_id":"","decision":"create","title":"Need review","kind":0,"place_id":"global","is_tv_kiosk":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"status\":\"pending\""),
            "inbox create failed: {h} {b}"
        );
        let created_inbox: Value = serde_json::from_str(&b).unwrap_or_default();
        let inbox_id = created_inbox["request_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let (h, b) = http_get_host(port, "/api/v1/roam/inbox", "localhost", root_token).await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains(&inbox_id),
            "inbox list missing created item: {h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/inbox/respond",
            root_token,
            &json!({
                "request_id": inbox_id,
                "decision": "submitted",
                "is_tv_kiosk": false
            })
            .to_string(),
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("\"status\":\"submitted\""),
            "inbox submit failed: {h} {b}"
        );

        // 16. Dependency graph refuses acme.dep while srx.canvas is Off (from step 13), then restores Active
        let (h, b) = http_get_host(port, "/api/v1/roam/plugins", "localhost", root_token).await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let pj_off: Value = serde_json::from_str(&b).unwrap_or_default();
        let dep_off = pj_off["plugins"]
            .as_array()
            .and_then(|arr| arr.iter().find(|p| p["name"] == "acme.dep"))
            .unwrap_or(&Value::Null);
        assert_eq!(
            dep_off["verdict"], 3,
            "expected acme.dep Refused: {dep_off}"
        );
        assert!(
            dep_off["reason"]
                .as_str()
                .unwrap_or("")
                .contains("srx.canvas"),
            "expected reason naming srx.canvas: {dep_off}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/plugins/toggle",
            root_token,
            r#"{"name":"srx.canvas","enabled":true,"is_tv_kiosk":false}"#,
        )
        .await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let (h, b) = http_get_host(port, "/api/v1/roam/plugins", "localhost", root_token).await;
        assert!(h.starts_with("HTTP/1.1 200 OK"), "{h} {b}");
        let pj_on: Value = serde_json::from_str(&b).unwrap_or_default();
        let dep_on = pj_on["plugins"]
            .as_array()
            .and_then(|arr| arr.iter().find(|p| p["name"] == "acme.dep"))
            .unwrap_or(&Value::Null);
        assert_eq!(dep_on["verdict"], 0, "expected acme.dep Active: {dep_on}");

        // 17. Docs index enumerates plugin docs/*.md subdocs and serves them cleanly
        let (h, b) = http_post(port, "/api/v1/roam/docs", root_token, "{}").await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("acme.hello:guide"),
            "docs index missing acme.hello:guide: {h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/docs",
            root_token,
            r#"{"doc":"acme.hello:guide","outline":false}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("Subdoc body."),
            "subdoc body missing: {h} {b}"
        );

        // 18. Presence check-in -> leave -> read-mark HTTP gateway routes
        let (h, b) = http_post(
            port,
            "/api/v1/roam/presence",
            root_token,
            r#"{"session_id":"default","member":{"principal_id":"relay-op","display_name":"RelayOp","is_agent":false,"role":2,"last_seen_ns":0}}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && b.contains("RelayOp"),
            "presence check-in failed: {h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/presence",
            root_token,
            r#"{"session_id":"default","member":{"principal_id":"relay-op","display_name":"","is_agent":false,"role":2,"last_seen_ns":-1}}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK") && !b.contains("RelayOp"),
            "presence leave failed: {h} {b}"
        );
        let (h, b) = http_post(
            port,
            "/api/v1/roam/read-mark",
            root_token,
            r#"{"session_id":"default","principal_id":"relay-op","last_answered_ns":42}"#,
        )
        .await;
        assert!(
            h.starts_with("HTTP/1.1 200 OK"),
            "read-mark failed: {h} {b}"
        );

        // 19. TV kiosk read-only Roam POSTs succeed while mutating Roam POSTs return 403.
        for (path, body) in [
            ("/api/v1/roam/docs", "{}"),
            (
                "/api/v1/roam/presence",
                r#"{"session_id":"default","member":null}"#,
            ),
            (
                "/api/v1/roam/canvas",
                r#"{"place_id":"global","author_id":"tv","action":"list","tool":0,"payload_json":"","is_tv_kiosk":true}"#,
            ),
        ] {
            let (h, b) = http_post_with_surface(port, path, root_token, "tv-kiosk", body).await;
            assert!(
                h.starts_with("HTTP/1.1 200 OK"),
                "kiosk read-only {path} failed: {h} {b}"
            );
        }
        for (path, body) in [
            (
                "/api/v1/roam/presence",
                r#"{"session_id":"default","member":{"principal_id":"tv-u","display_name":"TV","is_agent":false,"role":2,"last_seen_ns":0}}"#,
            ),
            (
                "/api/v1/roam/plugins/toggle",
                r#"{"name":"srx.canvas","enabled":false,"is_tv_kiosk":false}"#,
            ),
        ] {
            let (h, b) = http_post_with_surface(port, path, root_token, "tv-kiosk", body).await;
            assert!(
                h.starts_with("HTTP/1.1 403 Forbidden"),
                "kiosk mutation {path} must return 403: {h} {b}"
            );
        }

        shutdown.notify_waiters();
        let _ = srv.await;
        drop(_srxd);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
