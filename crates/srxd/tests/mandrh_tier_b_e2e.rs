#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live cross-process E2E tests for `srxd` -> `mn viewport-serve` `AF_UNIX` Tier B bridge (`ADR-0037`).

#[cfg(unix)]
mod unix_tests {
    use srx_proto::{
        EXT_TAG_MANDRH_ATTEST, SurfaceKind, ViewportFramePullReq, ViewportInputSendReq,
        ViewportSessionCloseReq, ViewportSessionOpenReq, ViewportTakeoverReq,
        ViewportTakeoverResumeReq, ViewportTakeoverStateDto, ViewportTierDto,
    };
    use srxd::mandrh_viewport::MANDRH_ATTEST_TLV_BYTES;
    use srxd::{DaemonConfig, DaemonRuntime};
    use std::path::PathBuf;
    use std::process::{Command, Stdio};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-mn-b-{tag}-{}-{}",
            std::process::id(),
            nanos % 1_000_000_000
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    fn valid_attest_tlv() -> [u8; MANDRH_ATTEST_TLV_BYTES] {
        let mut tlv = [0u8; MANDRH_ATTEST_TLV_BYTES];
        tlv[0..2].copy_from_slice(&EXT_TAG_MANDRH_ATTEST.to_le_bytes());
        tlv[2] = 0;
        tlv[3..5].copy_from_slice(&40u16.to_le_bytes());
        tlv[5..37].fill(0x7E);
        tlv[37] = 1; // AttestTier::MeasuredBoot
        tlv[38] = 2; // MemSafety::HardwareCap
        tlv[39] = 1; // schema_version
        tlv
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

    #[test]
    fn tier_b_bridge_fails_closed_without_attest_or_socket() {
        let state_dir = temp_dir("fc-st");
        let work_dir = temp_dir("fc-wk");
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))
        .unwrap_or_else(|e| panic!("open runtime: {e}"));

        // Unattested socket fails closed (no silent Tier A downgrade).
        let missing_sock = state_dir.join("absent.sock");
        rt.configure_browser_mandrh_viewport_endpoint(Some(missing_sock.clone()), None)
            .unwrap_or_else(|e| panic!("cfg unattested: {e}"));
        let res = rt.handle_viewport_session_open(&ViewportSessionOpenReq {
            session_id: "tb-unattested".to_owned(),
            url: "https://untrusted.example.invalid/".to_owned(),
            width: Some(1280),
            height: Some(720),
            actor_role: Some("Operator".to_owned()),
            surface_kind: Some(SurfaceKind::DesktopGui),
        });
        assert!(res.is_err(), "unattested Tier B must fail closed");

        // Attested but unreachable socket fails closed and rolls back registry entry.
        rt.configure_browser_mandrh_viewport_endpoint(Some(missing_sock), Some(valid_attest_tlv()))
            .unwrap_or_else(|e| panic!("cfg unreachable: {e}"));
        let res2 = rt.handle_viewport_session_open(&ViewportSessionOpenReq {
            session_id: "tb-unreachable".to_owned(),
            url: "https://untrusted.example.invalid/".to_owned(),
            width: Some(1280),
            height: Some(720),
            actor_role: Some("Operator".to_owned()),
            surface_kind: Some(SurfaceKind::DesktopGui),
        });
        assert!(res2.is_err(), "unreachable Tier B socket must fail closed");

        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }

    #[test]
    fn tier_b_bridge_live_mn_viewport_serve_e2e() {
        let Some(mn_bin) = locate_mn_bin() else {
            eprintln!(
                "NOTE: skipping live mn E2E (set SRX_MANDRH_BIN or build ./mandrh/target/debug/mn)"
            );
            return;
        };

        let state_dir = temp_dir("mn-st");
        let work_dir = temp_dir("mn-wk");
        let sock = state_dir.join("mn-vp.sock");
        let _ = std::fs::remove_file(&sock);

        let child = Command::new(&mn_bin)
            .args([
                "viewport-serve",
                "--socket",
                sock.to_str()
                    .unwrap_or_else(|| panic!("non-utf8 sock path")),
                "--allowlist",
                "untrusted.example.invalid",
                "--min-tier",
                "measured",
                "--max-requests",
                "7",
                "--json",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn mn viewport-serve: {e}"));

        for _ in 0..80 {
            if sock.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "mn viewport-serve did not bind socket");

        let rt = DaemonRuntime::open(DaemonConfig::zero_config(
            state_dir.clone(),
            work_dir.clone(),
        ))
        .unwrap_or_else(|e| panic!("open runtime: {e}"));
        rt.configure_browser_mandrh_viewport_endpoint(Some(sock.clone()), Some(valid_attest_tlv()))
            .unwrap_or_else(|e| panic!("configure endpoint: {e}"));

        // 1. Open (0x0DA0)
        let opened = rt
            .handle_viewport_session_open(&ViewportSessionOpenReq {
                session_id: "tb-live-1".to_owned(),
                url: "https://untrusted.example.invalid/app".to_owned(),
                width: Some(1280),
                height: Some(720),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("open: {e}"));
        assert_eq!(opened.tier, ViewportTierDto::TierB);
        assert_eq!(opened.state, ViewportTakeoverStateDto::AgentActive);

        // 2. FramePull (0x0DA1)
        let pulled = rt
            .handle_viewport_frame_pull(&ViewportFramePullReq {
                session_id: "tb-live-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("pull: {e}"));
        assert_eq!(pulled.session.frame_seq, 1);
        assert_eq!(pulled.dirty_rect_count, 1);
        assert!(
            pulled.byte_len >= 22,
            "expected real QOI tile bytes, got {}",
            pulled.byte_len
        );

        // 3. InputSend (0x0DA2) - maps "type" -> "text"
        let input = rt
            .handle_viewport_input_send(&ViewportInputSendReq {
                session_id: "tb-live-1".to_owned(),
                kind: "type".to_owned(),
                payload_json: "hello-mandrh".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("input: {e}"));
        assert_eq!(input.accepted_kind, "type");

        // 4. TakeoverRequest (0x0DA3, accept=false)
        let reqd = rt
            .handle_viewport_takeover_request(&ViewportTakeoverReq {
                session_id: "tb-live-1".to_owned(),
                accept: false,
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("takeover request: {e}"));
        assert!(matches!(
            reqd.state,
            ViewportTakeoverStateDto::HumanTakeoverRequested { .. }
        ));

        // 5. TakeoverRequest (0x0DA3, accept=true)
        let active = rt
            .handle_viewport_takeover_request(&ViewportTakeoverReq {
                session_id: "tb-live-1".to_owned(),
                accept: true,
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("takeover accept: {e}"));
        assert_eq!(active.state, ViewportTakeoverStateDto::HumanTakeoverActive);

        // 6. TakeoverResume (0x0DA4)
        let resumed = rt
            .handle_viewport_takeover_resume(&ViewportTakeoverResumeReq {
                session_id: "tb-live-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("resume: {e}"));
        assert_eq!(resumed.state, ViewportTakeoverStateDto::AgentActive);

        // 7. SessionClose (0x0DA5)
        let closed = rt
            .handle_viewport_session_close(&ViewportSessionCloseReq {
                session_id: "tb-live-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("close: {e}"));
        assert!(closed.closed);

        let output = child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait mn: {e}"));
        assert!(
            output.status.success(),
            "mn stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("\"served\":7"), "stdout: {stdout}");

        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
