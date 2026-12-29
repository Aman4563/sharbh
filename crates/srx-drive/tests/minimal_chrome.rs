//! Phase 5 cross-surface pure-canvas chrome verification (`design/minimal.md`).
//!
//! Confirms `minimal_chrome_vectors.yaml` parity, `INV-SURF-02` repo-override rejection,
//! `VER-SURF-27` unconditional `Zone-0` pierce, `INV-SURF-10`/`INV-SURF-11` TV kiosk lock
//! and `5%` overscan safe rect, and `P-14` accessibility floors across all six surfaces.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use srx_drive::DriveRunner;
use srx_icons::theme::OutputCapability;
use srx_kit::{
    ChromePolicyInput, ChromePolicyOverride, ChromePolicySurface, ChromePosture,
    EphemeralSurfaceMask, FocusFrame, FocusRestoreStack, MinimalShellState, PartRegion,
    TV_STALE_THRESHOLD_SECS, TvSanitizedView, ZenModeState, Zone0PinReason,
    canonical_minimal_chrome_vectors_yaml, overscan_safe_rect, resolve_chrome_policy,
};
use srx_mobile::{
    MOBILE_ANDROID_MIN_TOUCH_TARGET_DP, MOBILE_IOS_MIN_TOUCH_TARGET_PT,
    MOBILE_LEFT_EDGE_OS_EXCLUSION_PT, MobileAppearanceState, MobileChromeScrollState,
};
use srx_proto::{ApprovalCard, ContentDigest, SessionId, Sha256Digest};
use srx_tui::{ApprovalModal, LayoutMode, TuiApp, render_app};
use srx_ui::UserSurfaceConfig;
use srx_web::{
    DOCUMENT_CSP, build_app_css, render_web_canvas_zone0_banner, resolve_web_chrome_policy,
};
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;

const MAX_APP_CSS_GZIP_BYTES: usize = 24 * 1024;

fn render_tui_text(app: &TuiApp, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut term = Terminal::new(backend).unwrap_or_else(|e| panic!("terminal: {e}"));
    term.draw(|f| render_app(f, app))
        .unwrap_or_else(|e| panic!("draw: {e}"));
    let buf = term.backend().buffer();
    let mut out = String::new();
    for y in 0..height {
        for x in 0..width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn gzip_len(bytes: &[u8]) -> usize {
    let mut child = Command::new("gzip")
        .arg("-c")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn gzip: {e}"));
    let mut stdin = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("gzip stdin missing"));
    let owned = bytes.to_vec();
    let writer = thread::spawn(move || stdin.write_all(&owned));
    let output = child
        .wait_with_output()
        .unwrap_or_else(|e| panic!("wait gzip: {e}"));
    writer
        .join()
        .unwrap_or_else(|_| panic!("gzip writer thread panicked"))
        .unwrap_or_else(|e| panic!("gzip write failed: {e}"));
    assert!(output.status.success(), "gzip failed");
    output.stdout.len()
}

#[test]
fn minimal_chrome_golden_vectors_and_inv_surf_02_across_six_surfaces() {
    let expected = include_str!("../../srx-kit/tests/fixtures/minimal_chrome_vectors.yaml");
    assert_eq!(canonical_minimal_chrome_vectors_yaml(), expected);

    for surface in ChromePolicySurface::ALL {
        let default_policy = resolve_chrome_policy(ChromePolicyInput {
            surface,
            ..ChromePolicyInput::default()
        });
        assert_eq!(default_policy.effective_posture, ChromePosture::Canvas);
        assert_eq!(default_policy.mask, EphemeralSurfaceMask::CANVAS);
        assert!(default_policy.tabs_auto_hide);
        assert!(default_policy.status_bar_auto_hide);

        // INV-SURF-02: repo-level chrome overrides are rejected across all six surfaces.
        let repo_policy = resolve_chrome_policy(ChromePolicyInput {
            surface,
            requested_posture: Some(ChromePosture::Pinned),
            from_repo_config: true,
            tabs_auto_hide: Some(false),
            status_bar_auto_hide: Some(false),
            ..ChromePolicyInput::default()
        });
        assert!(repo_policy.repo_override_rejected);
        assert_eq!(repo_policy.effective_posture, ChromePosture::Canvas);
        assert_eq!(repo_policy.mask, EphemeralSurfaceMask::CANVAS);
        assert!(repo_policy.tabs_auto_hide);
        assert!(repo_policy.status_bar_auto_hide);
    }
}

#[test]
fn ver_surf_27_zone0_safety_capsule_pierces_canvas_across_all_surfaces() {
    // 1. OverlayDispatcher LIFO and protected-overlay invariants.
    let report = DriveRunner
        .run_ver_surf_27()
        .unwrap_or_else(|e| panic!("run_ver_surf_27: {e}"));
    assert!(report.passed, "VER-SURF-27 failed: {report:?}");

    // 2. Policy kernel: every Zone0PinReason pierces Canvas on every surface.
    for surface in ChromePolicySurface::ALL {
        for reason in Zone0PinReason::ALL {
            let policy = resolve_chrome_policy(ChromePolicyInput {
                surface,
                requested_posture: Some(ChromePosture::Canvas),
                pin_reasons: reason.bit(),
                ..ChromePolicyInput::default()
            });
            assert!(policy.zone0_pierced);
            assert_eq!(policy.pin_reasons, reason.bit());
        }
    }

    // 3. Desktop (srx-ui): pure-canvas defaults and ZenModeState posture/focus restore.
    let desktop_cfg = UserSurfaceConfig::default();
    assert_eq!(desktop_cfg.chrome_posture, ChromePosture::Canvas);
    assert!(desktop_cfg.tabs_auto_hide);
    assert!(desktop_cfg.status_bar_auto_hide);

    let mut shell = MinimalShellState::default();
    shell.pin_zone0(Zone0PinReason::CloudEgressActive);
    assert!(
        shell
            .resolve_policy(ChromePolicySurface::Desktop, false, false, false)
            .zone0_pierced
    );
    shell.clear_zone0(Zone0PinReason::CloudEgressActive);
    assert!(
        !shell
            .resolve_policy(ChromePolicySurface::Desktop, false, false, false)
            .zone0_pierced
    );

    let mut zen = ZenModeState::default();
    let mut focus = FocusRestoreStack::new();
    let saved_frame = FocusFrame {
        region: PartRegion::WorkspaceRail,
        drawer_tool: None,
        focus_token: 7,
    };
    assert_eq!(
        zen.enter_canvas(ChromePosture::Quiet, &mut focus, saved_frame),
        ChromePosture::Canvas
    );
    assert_eq!(
        zen.exit_canvas(&mut focus),
        Some((ChromePosture::Quiet, saved_frame))
    );

    // 4. TUI (srx-tui): 0 resting status rows, borderless 80x24 panes, Zone-0 pierce, NoColor restore.
    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::TrueColor;
    assert_eq!(app.layout_mode, LayoutMode::Minimal);
    assert_eq!(app.minimal_shell.posture, ChromePosture::Canvas);
    let canvas_text = render_tui_text(&app, 80, 24);
    assert!(!canvas_text.contains("[/] cmd  [Ctrl+P] palette  [Tab] pane  [?] help"));
    assert!(!canvas_text.contains('┌') && !canvas_text.contains('╭'));

    let mut modal = ApprovalModal::new(ApprovalCard {
        request_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        worktree_label: "wt-main".to_owned(),
        agent_label: "agent-1".to_owned(),
        action_digest: ContentDigest([3u8; 32]),
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec!["inv-5-egress-require-approval".to_owned()],
        scope_summary: "exec shell".to_owned(),
        command_preview: "cargo test".to_owned(),
        diff_hunks: Vec::new(),
        impacted_file_count: 1,
        impacted_symbol_count: 1,
        top_impacted_paths: vec!["src/lib.rs".to_owned()],
        action_risk: 2,
        reversible: true,
        tainted: false,
        session_scope_eligible: true,
        prompt_options: vec!["Allow once".to_owned(), "Deny".to_owned()],
        arming_deadzone_ms: 400,
        expires_ns: 9_999_999_999,
    });
    modal.minimized = true;
    app.approval_modal = Some(modal);
    assert!(app.resolved_chrome_policy().zone0_pierced);
    let pierced_text = render_tui_text(&app, 80, 24);
    assert!(pierced_text.contains("[APPROVAL PENDING (Alt+A)]"));

    app.approval_modal = None;
    app.output_cap = OutputCapability::NoColor;
    assert!(app.resolved_chrome_policy().restore_hc_hairlines);
    let nc_text = render_tui_text(&app, 80, 24);
    assert!(nc_text.contains('┌') || nc_text.contains('+'));

    // 5. Web (srx-web): 0 B JS CSP, <= 24 KiB gzip CSS, escaped top-level Zone-0 banner.
    assert!(DOCUMENT_CSP.contains("script-src 'none'"));
    let css = build_app_css();
    assert!(gzip_len(css.as_bytes()) <= MAX_APP_CSS_GZIP_BYTES);
    let web_default = resolve_web_chrome_policy(None, false, 0, false, false);
    assert_eq!(web_default.effective_posture, ChromePosture::Canvas);
    assert!(render_web_canvas_zone0_banner(&web_default, "ignored").is_empty());
    let web_pierced = resolve_web_chrome_policy(
        Some(ChromePosture::Canvas),
        false,
        Zone0PinReason::SafetyCapsulePending.bit(),
        false,
        false,
    );
    let banner = render_web_canvas_zone0_banner(&web_pierced, "<script>alert(1)</script>");
    assert!(banner.starts_with("<section class=\"srx-zone0-capsule\" role=\"alert\""));
    assert!(!banner.contains("<details"));
    assert!(banner.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));

    // 6. Mobile (srx-mobile): touch floors, >= 24 pt left-edge exclusion, scroll-collapse & Zone-0 lock.
    assert_eq!(MOBILE_LEFT_EDGE_OS_EXCLUSION_PT, 24);
    assert!(!MobileChromeScrollState::accepts_reveal_drag_at_x_pt(23));
    assert!(MobileChromeScrollState::accepts_reveal_drag_at_x_pt(24));
    let snap = MobileAppearanceState::default().snapshot();
    assert!(snap.touch_target_ios_pt >= MOBILE_IOS_MIN_TOUCH_TARGET_PT);
    assert!(snap.touch_target_android_dp >= MOBILE_ANDROID_MIN_TOUCH_TARGET_DP);
    assert!(snap.tv_touch_target_pt >= 64);

    let mut scroll = MobileChromeScrollState::new();
    assert_eq!(scroll.posture, ChromePosture::Canvas);
    assert!(scroll.bars_collapsed);
    assert!(!scroll.on_scroll_delta(-24));
    assert!(scroll.on_scroll_delta(32));
    scroll.set_pin_reasons(Zone0PinReason::SafetyCapsulePending.bit());
    assert!(!scroll.bars_collapsed);
    assert!(!scroll.on_scroll_delta(120));
    assert!(scroll.resolved_policy(false, false, false).zone0_pierced);
}

#[test]
fn inv_surf_10_and_11_tv_kiosk_lock_overscan_and_p14_accessibility_floor() {
    // INV-SURF-10: TvKiosk locks read-only with 0 ms reveal and borderless resting tiles.
    let healthy = TvSanitizedView::new("Build Wallboard", "OK", 5, 10, None);
    assert!(healthy.authorize_mutation().is_err());
    assert!(healthy.has_borderless_tiles(false));
    assert!(!healthy.has_borderless_tiles(true));
    assert!(!healthy.has_zone0_safe_area_banner());
    let tv_policy = healthy.chrome_policy(false);
    assert_eq!(tv_policy.override_reason, ChromePolicyOverride::TvKioskLock);
    assert_eq!(tv_policy.reveal_duration_ms, 0);

    let stale = TvSanitizedView::new(
        "Build Wallboard",
        "OK",
        5,
        TV_STALE_THRESHOLD_SECS + 1,
        None,
    );
    assert!(stale.stale);
    assert!(stale.has_zone0_safe_area_banner());
    let stale_policy = stale.chrome_policy(false);
    assert!(stale_policy.zone0_pierced);
    assert_eq!(
        stale_policy.override_reason,
        ChromePolicyOverride::TvKioskLock
    );

    // INV-SURF-11: 5% overscan safe viewport rect for 1920x1080 reserves 96 px x 54 px insets.
    let safe = overscan_safe_rect(1920, 1080);
    assert_eq!(safe.x, 96);
    assert_eq!(safe.y, 54);
    assert_eq!(safe.width, 1920 - 192);
    assert_eq!(safe.height, 1080 - 108);

    // P-14: Accessibility floor restores hairlines, removes motion, and preserves landmarks.
    for surface in ChromePolicySurface::ALL {
        let p = resolve_chrome_policy(ChromePolicyInput {
            surface,
            auto_hc: true,
            reduced_motion: true,
            accesskit_active: true,
            ..ChromePolicyInput::default()
        });
        assert!(p.restore_hc_hairlines);
        assert!(!p.mask.hide_outer_borders);
        assert_eq!(p.reveal_duration_ms, 0);
        assert!(p.accesskit_landmarks_always_reachable);
    }
}
