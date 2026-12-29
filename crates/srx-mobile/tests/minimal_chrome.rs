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
