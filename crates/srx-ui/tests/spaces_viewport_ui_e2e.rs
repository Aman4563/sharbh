#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` E2E tests for `srx-ui` `UiDaemonBridge` Team Spaces (`ADR-0036`) and
//! Split-Tier Browser Takeover Viewport (`ADR-0037`) RPCs.

#[cfg(unix)]
mod unix_spaces_viewport_ui_e2e {
    use ed25519_dalek::SigningKey;
    use srx_kernel::collab::spaces::{
        DetachedEpochHeader, MemberDekStanza, SpaceDagOp, sign_space_dag_node,
    };
    use srx_proto::{
        EXT_TAG_MANDRH_ATTEST, PeerRole, SpaceApprovalEditConfirmReq, SpaceCreateReq,
        SpaceDagAppendReq, SpaceDagSyncReq, SpaceListReq, SpaceMemberRemoveReq, SpaceRoleGrantReq,
        SpaceRotateEpochReq, SurfaceKind, ViewportFramePullReq, ViewportInputSendReq,
        ViewportSessionCloseReq, ViewportSessionOpenReq, ViewportTakeoverReq,
        ViewportTakeoverResumeReq, ViewportTakeoverStateDto, ViewportTierDto,
    };
    use srx_ui::UiDaemonBridge;
    use std::fs;
    use std::path::{Path, PathBuf};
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
        let dir =
            std::env::temp_dir().join(format!("srx-uv-{tag}-{}-{nanos}", std::process::id()));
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
        let default = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../mandrh/target/debug/mn");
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

    fn wait_for_sock(sock: &Path) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !sock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "socket did not appear: {}", sock.display());
    }

    #[test]
    fn live_ui_daemon_bridge_spaces_all_eight_rpcs() {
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

        let bridge = UiDaemonBridge::new(state.0.clone());

        let initial = bridge
            .space_list(&SpaceListReq { limit: Some(32) })
            .unwrap_or_else(|e| panic!("space_list 0: {e}"));
        assert!(initial.spaces.is_empty());

        let admin_a = SigningKey::from_bytes(&[0x11; 32]);
        let admin_b = SigningKey::from_bytes(&[0x22; 32]);
        let pk_a = admin_a.verifying_key().to_bytes();
        let pk_b = admin_b.verifying_key().to_bytes();

        let hdr1 = DetachedEpochHeader {
            space_id: "team-ui".to_owned(),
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
            "team-ui",
            vec![],
            &admin_a,
            SpaceDagOp::Genesis {
                space_id: "team-ui".to_owned(),
                epoch: 1,
                epoch_header_sha256: hdr1_sha,
                dek_commitment_sha256: [0xA1; 32],
            },
            100,
        )
        .unwrap_or_else(|e| panic!("genesis: {e}"));

        let created = bridge
            .space_create(&SpaceCreateReq {
                space_id: "team-ui".to_owned(),
                genesis_node_json: serde_json::to_string(&genesis)
                    .unwrap_or_else(|e| panic!("ser genesis: {e}")),
                epoch_header_json: Some(
                    serde_json::to_string(&hdr1).unwrap_or_else(|e| panic!("ser hdr1: {e}")),
                ),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("space_create: {e}"));
        assert_eq!(created.current_epoch, 1);
        assert_eq!(created.member_count, 1);

        let listed = bridge
            .space_list(&SpaceListReq { limit: Some(32) })
            .unwrap_or_else(|e| panic!("space_list 1: {e}"));
        assert_eq!(listed.spaces.len(), 1);
        assert_eq!(listed.spaces[0].space_id, "team-ui");

        let add_b = sign_space_dag_node(
            "team-ui",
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
        let app_resp = bridge
            .space_dag_append(&SpaceDagAppendReq {
                space_id: "team-ui".to_owned(),
                node_json: serde_json::to_string(&add_b)
                    .unwrap_or_else(|e| panic!("ser add_b: {e}")),
                epoch_header_json: None,
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("space_dag_append: {e}"));
        assert_eq!(app_resp.summary.member_count, 2);

        let grant_b = sign_space_dag_node(
            "team-ui",
            vec![add_b.node_hash],
            &admin_a,
            SpaceDagOp::GrantRole {
                member_pk: pk_b,
                role: PeerRole::Operator,
            },
            300,
        )
        .unwrap_or_else(|e| panic!("grant_b: {e}"));
        let grant_resp = bridge
            .space_role_grant(&SpaceRoleGrantReq {
                space_id: "team-ui".to_owned(),
                node_json: serde_json::to_string(&grant_b)
                    .unwrap_or_else(|e| panic!("ser grant_b: {e}")),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("space_role_grant: {e}"));
        assert_eq!(grant_resp.summary.member_count, 2);

        let hdr2 = DetachedEpochHeader {
            space_id: "team-ui".to_owned(),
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
            "team-ui",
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
        let rot_resp = bridge
            .space_rotate_epoch(&SpaceRotateEpochReq {
                space_id: "team-ui".to_owned(),
                node_json: serde_json::to_string(&rot2).unwrap_or_else(|e| panic!("ser rot2: {e}")),
                epoch_header_json: Some(
                    serde_json::to_string(&hdr2).unwrap_or_else(|e| panic!("ser hdr2: {e}")),
                ),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("space_rotate_epoch: {e}"));
        assert_eq!(rot_resp.summary.current_epoch, 2);

        let hdr3 = DetachedEpochHeader {
            space_id: "team-ui".to_owned(),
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
            "team-ui",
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
        let rm_resp = bridge
            .space_member_remove(&SpaceMemberRemoveReq {
                space_id: "team-ui".to_owned(),
                node_json: serde_json::to_string(&rm_b).unwrap_or_else(|e| panic!("ser rm_b: {e}")),
                epoch_header_json: Some(
                    serde_json::to_string(&hdr3).unwrap_or_else(|e| panic!("ser hdr3: {e}")),
                ),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("space_member_remove: {e}"));
        assert_eq!(rm_resp.summary.current_epoch, 3);
        assert_eq!(rm_resp.summary.revoked_count, 1);

        let synced = bridge
            .space_dag_sync(&SpaceDagSyncReq {
                space_id: "team-ui".to_owned(),
                known_node_hashes_hex: vec![],
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("space_dag_sync: {e}"));
        assert_eq!(synced.missing_nodes_json.len(), 5);
        assert_eq!(synced.current_epoch, 3);
        assert!(synced.current_epoch_header_json.is_some());

        let tv_err = bridge.space_dag_sync(&SpaceDagSyncReq {
            space_id: "team-ui".to_owned(),
            known_node_hashes_hex: vec![],
            actor_role: Some("Operator".to_owned()),
            surface_kind: Some(SurfaceKind::TvKiosk),
        });
        assert!(
            tv_err
                .err()
                .is_some_and(|e| e.to_string().contains("inv-18b-space-kiosk-deny"))
        );

        let confirm_req = SpaceApprovalEditConfirmReq {
            space_id: "team-ui".to_owned(),
            request_id_hex: "aa".repeat(16),
            action_digest_hex: "bb".repeat(32),
            edited_patch_sha256_hex: "cc".repeat(32),
            actor: "srx-ui".to_owned(),
            actor_role: Some("Operator".to_owned()),
            surface_kind: Some(SurfaceKind::DesktopGui),
        };
        let first = bridge
            .space_approval_edit_confirm(&confirm_req)
            .unwrap_or_else(|e| panic!("confirm 1: {e}"));
        assert!(first.accepted);
        assert!(first.audit_seq.is_some());

        let replay = bridge
            .space_approval_edit_confirm(&confirm_req)
            .unwrap_or_else(|e| panic!("confirm replay: {e}"));
        assert!(!replay.accepted);
        assert!(replay.audit_seq.is_none());
    }

    #[test]
    fn live_ui_daemon_bridge_viewport_tier_a_cdp_mock_and_tier_b_fail_closed() {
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

        let bridge = UiDaemonBridge::new(state.0.clone());

        let opened = bridge
            .viewport_open(&ViewportSessionOpenReq {
                session_id: "ui-vp-1".to_owned(),
                url: "https://portal.example.com/app".to_owned(),
                width: Some(1280),
                height: Some(720),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("viewport_open: {e}"));
        assert_eq!(opened.tier, ViewportTierDto::TierA);

        let pulled = bridge
            .viewport_frame_pull(&ViewportFramePullReq {
                session_id: "ui-vp-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("viewport_frame_pull: {e}"));
        assert_eq!(pulled.dirty_rect_count, 1);
        assert_eq!(pulled.byte_len, 68);
        let png = pulled.png_bytes.unwrap_or_default();
        assert_eq!(png.len(), 68);
        assert!(png.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));

        let req_to = bridge
            .viewport_takeover_request(&ViewportTakeoverReq {
                session_id: "ui-vp-1".to_owned(),
                accept: false,
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("takeover request: {e}"));
        assert!(matches!(
            req_to.state,
            ViewportTakeoverStateDto::HumanTakeoverRequested { .. }
        ));

        let acc_to = bridge
            .viewport_takeover_request(&ViewportTakeoverReq {
                session_id: "ui-vp-1".to_owned(),
                accept: true,
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("takeover accept: {e}"));
        assert_eq!(acc_to.state, ViewportTakeoverStateDto::HumanTakeoverActive);

        let input_ok = bridge
            .viewport_input_send(&ViewportInputSendReq {
                session_id: "ui-vp-1".to_owned(),
                kind: "click".to_owned(),
                payload_json: r#"{"x":10,"y":10}"#.to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("input click: {e}"));
        assert_eq!(input_ok.accepted_kind, "click");

        let f12_err = bridge.viewport_input_send(&ViewportInputSendReq {
            session_id: "ui-vp-1".to_owned(),
            kind: "key".to_owned(),
            payload_json: r#"{"key":"F12"}"#.to_owned(),
            actor_role: Some("Operator".to_owned()),
            surface_kind: Some(SurfaceKind::DesktopGui),
        });
        assert!(f12_err.is_err(), "F12 must fail closed");

        let tv_err = bridge.viewport_frame_pull(&ViewportFramePullReq {
            session_id: "ui-vp-1".to_owned(),
            actor_role: Some("Operator".to_owned()),
            surface_kind: Some(SurfaceKind::TvKiosk),
        });
        assert!(
            tv_err
                .err()
                .is_some_and(|e| e.to_string().contains("inv-19b-browser-kiosk-deny"))
        );

        let resumed = bridge
            .viewport_takeover_resume(&ViewportTakeoverResumeReq {
                session_id: "ui-vp-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("resume: {e}"));
        assert_eq!(resumed.state, ViewportTakeoverStateDto::AgentActive);

        let closed = bridge
            .viewport_close(&ViewportSessionCloseReq {
                session_id: "ui-vp-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("close: {e}"));
        assert!(closed.closed);

        let tier_b_err = bridge.viewport_open(&ViewportSessionOpenReq {
            session_id: "ui-vp-b".to_owned(),
            url: "https://untrusted.example.invalid/".to_owned(),
            width: Some(1280),
            height: Some(720),
            actor_role: Some("Operator".to_owned()),
            surface_kind: Some(SurfaceKind::DesktopGui),
        });
        assert!(
            tier_b_err.is_err(),
            "Tier B without Mandrh must fail closed"
        );
    }

    #[test]
    fn live_ui_daemon_bridge_viewport_tier_b_over_mn_viewport_serve() {
        let Some(mn_bin) = locate_mn_bin() else {
            eprintln!(
                "NOTE: skipping live Tier B UI E2E (set SRX_MANDRH_BIN or build ./mandrh/target/debug/mn)"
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

        let bridge = UiDaemonBridge::new(state.0.clone());

        let opened = bridge
            .viewport_open(&ViewportSessionOpenReq {
                session_id: "ui-tb-1".to_owned(),
                url: "https://untrusted.example.invalid/app".to_owned(),
                width: Some(1280),
                height: Some(720),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B open: {e}"));
        assert_eq!(opened.tier, ViewportTierDto::TierB);

        let frame1 = bridge
            .viewport_frame_pull(&ViewportFramePullReq {
                session_id: "ui-tb-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B pull 1: {e}"));
        assert_eq!(frame1.tiles.len(), 1);
        assert!(frame1.tiles[0].qoi_bytes.starts_with(b"qoif"));

        let input_ok = bridge
            .viewport_input_send(&ViewportInputSendReq {
                session_id: "ui-tb-1".to_owned(),
                kind: "text".to_owned(),
                payload_json: "hello-ui-tierb".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B input: {e}"));
        assert_eq!(input_ok.accepted_kind, "text");

        let frame2 = bridge
            .viewport_frame_pull(&ViewportFramePullReq {
                session_id: "ui-tb-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B pull 2: {e}"));
        assert_eq!(frame2.tiles.len(), 1);
        assert_ne!(
            frame2.tiles[0].qoi_bytes, frame1.tiles[0].qoi_bytes,
            "Tier B QOI tile bytes must update after input"
        );

        let _ = bridge
            .viewport_takeover_request(&ViewportTakeoverReq {
                session_id: "ui-tb-1".to_owned(),
                accept: false,
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B req takeover: {e}"));

        let _ = bridge
            .viewport_takeover_request(&ViewportTakeoverReq {
                session_id: "ui-tb-1".to_owned(),
                accept: true,
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B accept takeover: {e}"));

        let resumed = bridge
            .viewport_takeover_resume(&ViewportTakeoverResumeReq {
                session_id: "ui-tb-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B resume: {e}"));
        assert_eq!(resumed.state, ViewportTakeoverStateDto::AgentActive);

        let closed = bridge
            .viewport_close(&ViewportSessionCloseReq {
                session_id: "ui-tb-1".to_owned(),
                actor_role: Some("Operator".to_owned()),
                surface_kind: Some(SurfaceKind::DesktopGui),
            })
            .unwrap_or_else(|e| panic!("Tier B close: {e}"));
        assert!(closed.closed);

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
