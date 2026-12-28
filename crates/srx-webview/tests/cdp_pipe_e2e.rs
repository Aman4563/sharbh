#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live multi-process E2E tests for `srx-webview` Tier A `--remote-debugging-pipe` CDP transport.

#[cfg(unix)]
mod unix_cdp_e2e {
    use srx_webview::{
        IsolatedWebviewEngine, TierACdpChildSession, WebviewError, WebviewIpcRequest, WebviewRole,
        dispatch_ipc_request_for_role,
    };
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn find_srx_webview() -> PathBuf {
        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
        for ancestor in exe.ancestors() {
            let cand = ancestor.join("srx-webview");
            if cand.is_file() {
                return cand;
            }
        }
        panic!("missing srx-webview binary (run `cargo build -p srx-webview --bin srx-webview`)");
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-cdp-e2e-{tag}-{}-{}",
            std::process::id(),
            nanos % 1_000_000_000
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        dir
    }

    #[test]
    fn live_cdp_mock_roundtrip_lockdown_and_ephemeral_cleanup() {
        let bin = find_srx_webview();
        let root = temp_dir("prof");
        let mut session =
            TierACdpChildSession::spawn(&bin, true, &root, "cdp-live-1", 1280, 720, None, 1_000)
                .unwrap_or_else(|e| panic!("spawn cdp-mock: {e}"));

        let prof_path = session.profile_path().to_path_buf();
        assert!(prof_path.exists());

        let nav = session
            .navigate("https://portal.example.com/app", 2_000)
            .unwrap_or_else(|e| panic!("navigate: {e}"));
        assert_eq!(
            nav.get("frameId").and_then(serde_json::Value::as_str),
            Some("mock-frame-1")
        );

        let png = session
            .capture_screenshot(3_000)
            .unwrap_or_else(|e| panic!("screenshot: {e}"));
        assert_eq!(png.len(), 68);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");

        let ax = session
            .get_ax_tree(4_000)
            .unwrap_or_else(|e| panic!("ax tree: {e}"));
        assert_eq!(
            ax.get("nodes")
                .and_then(serde_json::Value::as_array)
                .map(Vec::len),
            Some(1)
        );

        assert!(
            session
                .dispatch_input("click", &serde_json::json!({"x": 12, "y": 34}), 5_000)
                .is_ok()
        );
        for bad in [
            serde_json::json!({"key": "c", "modifiers": ["Control"]}),
            serde_json::json!({"key": "F12"}),
            serde_json::json!({"key": "l", "metaKey": true}),
        ] {
            assert!(matches!(
                session.dispatch_input("key", &bad, 6_000),
                Err(WebviewError::PluginFrameDenied(_))
            ));
        }

        drop(session);
        assert!(
            !prof_path.exists(),
            "dropping TierACdpChildSession must kill child and remove 0700 profile dir"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn media_role_denies_tier_a_viewport_opcodes() {
        let engine = IsolatedWebviewEngine::default();
        for req in [
            WebviewIpcRequest::TierAViewportOpen {
                session_id: "m-1".to_owned(),
                url: "https://portal.example.com".to_owned(),
                width: 800,
                height: 600,
            },
            WebviewIpcRequest::TierAViewportFramePull {
                session_id: "m-1".to_owned(),
            },
            WebviewIpcRequest::TierAViewportInput {
                session_id: "m-1".to_owned(),
                kind: "click".to_owned(),
                payload_json: "{}".to_owned(),
            },
            WebviewIpcRequest::TierAViewportClose {
                session_id: "m-1".to_owned(),
            },
        ] {
            let resp = dispatch_ipc_request_for_role(&engine, WebviewRole::Media, req);
            assert!(!resp.ok, "Media role must deny Tier A viewport IPC");
        }
    }
}
