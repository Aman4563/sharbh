//! Phase 4 pure-canvas scroll-collapse, touch-floor, and frozen C-ABI tests (`design/minimal.md`).

use srx_kit::{ChromePolicyOverride, ChromePosture, Zone0PinReason};
use srx_mobile::{
    MOBILE_ANDROID_MIN_TOUCH_TARGET_DP, MOBILE_IOS_MIN_TOUCH_TARGET_PT,
    MOBILE_LEFT_EDGE_OS_EXCLUSION_PT, MobileAppearanceState, MobileChromeScrollState,
};

#[test]
fn scroll_collapse_respects_canvas_default_and_zone0_pin() {
    let mut state = MobileChromeScrollState::new();
    assert_eq!(state.posture, ChromePosture::Canvas);
    assert!(state.bars_collapsed);

    // Pull up reveals, scroll down collapses.
    assert!(!state.on_scroll_delta(-24));
    assert!(state.on_scroll_delta(32));

    // Active Zone-0 SafetyCapsule prevents scroll-collapse unconditionally.
    state.set_pin_reasons(Zone0PinReason::SafetyCapsulePending.bit());
    assert!(!state.bars_collapsed);
    assert!(!state.on_scroll_delta(120));
    let policy = state.resolved_policy(false, false, false);
    assert!(policy.zone0_pierced);
    assert_eq!(
        policy.override_reason,
        ChromePolicyOverride::Zone0SafetyPierce
    );

    // Clearing Zone-0 lets Canvas collapse again on scroll down.
    state.set_pin_reasons(0);
    assert!(state.on_scroll_delta(16));

    // Pinned posture keeps bars visible on scroll down.
    state.set_posture(ChromePosture::Pinned);
    assert!(!state.on_scroll_delta(80));
}

#[test]
fn left_edge_exclusion_touch_floors_and_frozen_c_abi_symbols() {
    assert_eq!(MOBILE_LEFT_EDGE_OS_EXCLUSION_PT, 24);
    assert!(!MobileChromeScrollState::accepts_reveal_drag_at_x_pt(0));
    assert!(!MobileChromeScrollState::accepts_reveal_drag_at_x_pt(23));
    assert!(MobileChromeScrollState::accepts_reveal_drag_at_x_pt(24));

    let snap = MobileAppearanceState::default().snapshot();
    assert!(snap.touch_target_ios_pt >= MOBILE_IOS_MIN_TOUCH_TARGET_PT);
    assert!(snap.touch_target_android_dp >= MOBILE_ANDROID_MIN_TOUCH_TARGET_DP);
    assert!(snap.tv_touch_target_pt >= 64);

    let tv_policy = MobileAppearanceState::default().chrome_policy(0, true, false);
    assert_eq!(tv_policy.effective_posture, ChromePosture::Canvas);
    assert!(tv_policy.restore_hc_hairlines);
    assert!(!tv_policy.mask.hide_outer_borders);

    // Verify all 8 frozen C-ABI symbols remain declared in srx_mobile.h.
    let header = include_str!("../include/srx_mobile.h");
    for sym in [
        "srx_abi_version",
        "srx_mobile_create",
        "srx_mobile_destroy",
        "srx_mobile_send_frame",
        "srx_mobile_poll_event",
        "srx_mobile_lifecycle",
        "srx_mobile_last_error",
        "srx_mobile_free_buf",
    ] {
        assert!(
            header.contains(sym),
            "frozen C-ABI symbol missing from srx_mobile.h: {sym}"
        );
    }
}

#[test]
fn native_apple_and_android_wire_canvas_scroll_collapse_and_24pt_edge_exclusion() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let swift_policy =
        std::fs::read_to_string(root.join("app/apple/Sources/SrxMobileKit/ChromePolicy.swift"))
            .unwrap_or_else(|e| panic!("read ChromePolicy.swift: {e}"));
    let swift_store =
        std::fs::read_to_string(root.join("app/apple/Sources/SrxMobileKit/Store.swift"))
            .unwrap_or_else(|e| panic!("read Store.swift: {e}"));
    let swift_ui =
        std::fs::read_to_string(root.join("app/apple/Sources/SrxMobileUI/SharbhRootView.swift"))
            .unwrap_or_else(|e| panic!("read SharbhRootView.swift: {e}"));

    for tok in [
        "srxMobileLeftEdgeOsExclusionPt: Int = 24",
        "srxMobileIosMinTouchTargetPt: Int = 44",
        "enum SrxChromePosture",
        "struct SrxMobileChromeScrollState",
        "acceptsRevealDrag",
        "repoOverrideRejected",
        "zone0Active",
    ] {
        assert!(
            swift_policy.contains(tok),
            "ChromePolicy.swift missing {tok}"
        );
    }
    assert!(swift_store.contains("chromeScroll"));
    assert!(swift_store.contains("handleChromeRevealDrag"));
    assert!(swift_ui.contains("store.isChromeCollapsed"));
    assert!(swift_ui.contains("srxMobileIosMinTouchTargetPt"));
    assert!(swift_ui.contains("Section(\"Chrome Posture\")"));

    let kt_policy = std::fs::read_to_string(
        root.join("app/android/app/src/main/kotlin/dev/sharbh/app/theme/ChromePolicy.kt"),
    )
    .unwrap_or_else(|e| panic!("read ChromePolicy.kt: {e}"));
    let kt_ui = std::fs::read_to_string(
        root.join("app/android/app/src/main/kotlin/dev/sharbh/app/ui/SharbhApp.kt"),
    )
    .unwrap_or_else(|e| panic!("read SharbhApp.kt: {e}"));

    for tok in [
        "SRX_MOBILE_LEFT_EDGE_OS_EXCLUSION_DP: Int = 24",
        "SRX_MOBILE_ANDROID_MIN_TOUCH_TARGET_DP: Int = 48",
        "enum class SrxChromePosture",
        "data class SrxMobileChromeScrollState",
        "acceptsRevealDrag",
        "repoOverrideRejected",
        "zone0Active",
    ] {
        assert!(kt_policy.contains(tok), "ChromePolicy.kt missing {tok}");
    }
    assert!(kt_ui.contains("chromeNestedScroll"));
    assert!(kt_ui.contains("gesturesEnabled = drawerState.isOpen"));
    assert!(kt_ui.contains("SRX_MOBILE_ANDROID_MIN_TOUCH_TARGET_DP"));
    assert!(kt_ui.contains("SRX_MOBILE_LEFT_EDGE_OS_EXCLUSION_DP"));
    assert!(kt_ui.contains("Chrome Posture"));
    assert!(!kt_ui.contains("Thread {"));
    assert!(!kt_ui.contains(" Thread("));
}
