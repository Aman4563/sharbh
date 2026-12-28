use srx_computer::{
    ComputerError, DEFAULT_OVERLAY_TTL_NS, DryRunAccessibilityBackend, DryRunEmulatorRunner,
    GuardedComputerController, InputEvent, KEY_A, MAX_OVERLAY_ANNOTATIONS, MAX_OVERLAY_LABEL_BYTES,
    MAX_POINTER_COORD, MAX_REDACTED_WINDOWS, OsPlatform, OverlayAnnotationKind, OverlayRect,
    OverlayTracker, WindowInfo, sanitize_overlay_label,
};
use srx_policy::{
    PolicyContext, PolicyDecision, PolicyEngine, PolicyError, PolicyRequest, PolicyVerdict,
};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SessionId, SurfaceKind, TrustRank,
};
use std::collections::BTreeSet;

struct PermitAllPolicy;

impl PolicyEngine for PermitAllPolicy {
    fn evaluate(
        &self,
        _request: &PolicyRequest,
        _now_ns: i64,
    ) -> Result<PolicyDecision, PolicyError> {
        Ok(PolicyDecision {
            verdict: PolicyVerdict::Permit,
            cedar_allow: true,
            cedar_forbid: false,
            advice_tags: BTreeSet::new(),
            determining_policy_ids: vec!["test-permit".to_owned()],
            deny_reason: None,
        })
    }

    fn reload_bundle(&self, _bundle_digest: [u8; 32]) -> Result<(), PolicyError> {
        Ok(())
    }
}

fn policy_ctx() -> PolicyContext {
    PolicyContext {
        session_id: SessionId([7u8; 16]),
        autonomy_mode: AutonomyMode::SupervisedWave,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::VerifiedArtifact,
        action_risk: ActionRisk::LocalReversible,
        human_approved: true,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::DesktopGui,
        peer_role: "Operator".to_owned(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn window(id: u64, owner: &str, bundle: &str, title: &str) -> WindowInfo {
    WindowInfo {
        window_id: id,
        owner_app: owner.to_owned(),
        bundle_or_class_id: bundle.to_owned(),
        title: title.to_owned(),
        is_sharbh_window: false,
        is_os_security_or_tcc_dialog: false,
        is_cedar_approval_modal: false,
    }
}

#[test]
fn overlay_controller_lifecycle_redaction_and_ttl_expiry() {
    let backend = DryRunAccessibilityBackend::new(OsPlatform::current());
    let notes = window(10, "Notes", "com.apple.Notes", "Todo");
    let sharbh = window(11, "srx-ui", "dev.sharbh.ui", "Workbench");
    backend
        .register_window(notes.clone())
        .unwrap_or_else(|e| panic!("register: {e}"));

    let t0 = 1_000_000_000i64;
    let ctrl = GuardedComputerController::new(
        backend,
        DryRunEmulatorRunner::new(),
        PermitAllPolicy,
        policy_ctx(),
        t0,
        [1u8; 32],
    );

    let rect = OverlayRect {
        x: 10,
        y: 20,
        width: 400,
        height: 300,
    };
    let mask_id = ctrl
        .register_redacted_window(&sharbh, rect)
        .unwrap_or_else(|e| panic!("mask: {e}"));
    assert!(mask_id > 0);
    assert!(matches!(
        ctrl.register_redacted_window(
            &sharbh,
            OverlayRect {
                x: 0,
                y: 0,
                width: 0,
                height: 10,
            }
        ),
        Err(ComputerError::PolicyDenied(_))
    ));

    let s0 = ctrl.overlay_scene(t0).unwrap_or_else(|e| panic!("{e}"));
    assert!(!s0.active);
    assert!(s0.annotations.iter().any(
        |a| a.kind == OverlayAnnotationKind::RedactedRegion && a.label == "redacted:inv-gui-10"
    ));

    ctrl.enable_with_operator_opt_in("grant-overlay".to_owned())
        .unwrap_or_else(|e| panic!("enable: {e}"));
    ctrl.allow_window(&notes)
        .unwrap_or_else(|e| panic!("allow: {e}"));
    ctrl.send_input_sync(10, InputEvent::PointerMove { x: 42, y: 84 })
        .unwrap_or_else(|e| panic!("move: {e}"));
    ctrl.send_input_sync(10, InputEvent::PointerClick { button: 1 })
        .unwrap_or_else(|e| panic!("click: {e}"));
    ctrl.send_input_sync(
        10,
        InputEvent::KeyPress {
            key_code: KEY_A,
            mods: 0,
        },
    )
    .unwrap_or_else(|e| panic!("key: {e}"));

    let s1 = ctrl.overlay_scene(t0).unwrap_or_else(|e| panic!("{e}"));
    assert!(s1.revision > s0.revision);
    assert!(s1.active);
    assert_eq!(s1.pointer_pos, Some((42, 84)));
    assert!(
        s1.annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::KeypressBadge && a.label == "key:0x0041")
    );

    // Transient input indicators expire after TTL while border and redaction remain.
    let s_expired = ctrl
        .overlay_scene(t0 + DEFAULT_OVERLAY_TTL_NS + 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        !s_expired
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::KeypressBadge)
    );
    assert!(
        s_expired
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::RedactedRegion)
    );

    ctrl.set_cedar_modal_open(true)
        .unwrap_or_else(|e| panic!("modal open: {e}"));
    assert!(
        ctrl.overlay_scene(t0)
            .unwrap_or_else(|e| panic!("{e}"))
            .cedar_modal_paused
    );

    ctrl.trigger_emergency_stop()
        .unwrap_or_else(|e| panic!("estop: {e}"));
    let s_estop = ctrl.overlay_scene(t0).unwrap_or_else(|e| panic!("{e}"));
    assert!(s_estop.emergency_stop_active);
    assert!(
        s_estop
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::EmergencyStopBanner)
    );

    ctrl.reset_emergency_stop_by_human()
        .unwrap_or_else(|e| panic!("reset: {e}"));
    ctrl.disable().unwrap_or_else(|e| panic!("disable: {e}"));
    ctrl.clear_redacted_window(11)
        .unwrap_or_else(|e| panic!("clear: {e}"));
    let s_final = ctrl.overlay_scene(t0).unwrap_or_else(|e| panic!("{e}"));
    assert!(!s_final.active);
    assert!(!s_final.emergency_stop_active);
    assert!(s_final.annotations.is_empty());
}

#[test]
fn overlay_eviction_preserves_persistent_masks_and_sanitizes_labels() {
    let mut tracker = OverlayTracker::new();
    let sharbh = window(1, "srx-ui", "dev.sharbh.ui", "Main");
    let rect = OverlayRect {
        x: 0,
        y: 0,
        width: 100,
        height: 100,
    };
    tracker
        .register_redacted_window(&sharbh, rect, 10)
        .unwrap_or_else(|e| panic!("{e}"));
    tracker.latch_emergency_stop(11);
    for i in 0..(MAX_OVERLAY_ANNOTATIONS + 10) {
        tracker.record_input_event(2, &InputEvent::PointerMove { x: i as i32, y: 1 }, 20, 1_000);
    }
    let scene = tracker.snapshot(25);
    assert!(scene.annotations.len() <= MAX_OVERLAY_ANNOTATIONS);
    assert!(
        scene
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::RedactedRegion)
    );
    assert!(
        scene
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::EmergencyStopBanner)
    );

    let dirty = format!("ok\u{202E}\u{0007}{}", "é".repeat(100));
    let cleaned = sanitize_overlay_label(&dirty);
    assert!(!cleaned.contains('\u{202E}'));
    assert!(!cleaned.contains('\u{0007}'));
    assert!(cleaned.len() <= MAX_OVERLAY_LABEL_BYTES);
}

#[test]
fn cli_self_test_and_overlay_demo_json_verify_overlays() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-computer");
    let st = Command::new(bin)
        .arg("--self-test")
        .output()
        .unwrap_or_else(|e| panic!("spawn self-test: {e}"));
    assert!(
        st.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&st.stderr)
    );
    let st_out = String::from_utf8_lossy(&st.stdout);
    assert!(st_out.contains("overlay=pass"), "stdout: {st_out}");

    let demo = Command::new(bin)
        .args(["overlay-demo", "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn overlay-demo: {e}"));
    assert!(
        demo.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&demo.stderr)
    );
    let out = String::from_utf8_lossy(&demo.stdout);
    assert!(out.contains("\"active\":true"), "stdout: {out}");
    assert!(out.contains("\"kind\":\"RedactedRegion\""), "stdout: {out}");
    assert!(
        out.contains("\"label\":\"redacted:inv-gui-10\""),
        "stdout: {out}"
    );
    assert!(out.contains("\"kind\":\"KeypressBadge\""), "stdout: {out}");
    assert!(out.contains("\"label\":\"key:0x0041\""), "stdout: {out}");
}

#[test]
fn overlay_reserves_estop_slot_clears_pointer_and_clamps_coords() {
    let mut tracker = OverlayTracker::new();
    let rect = OverlayRect {
        x: 0,
        y: 0,
        width: 100,
        height: 100,
    };
    for i in 0..MAX_REDACTED_WINDOWS {
        let w = window(100 + i as u64, "srx-ui", "dev.sharbh.ui", "Main");
        tracker
            .register_redacted_window(&w, rect, 10)
            .unwrap_or_else(|e| panic!("mask {i}: {e}"));
    }
    let overflow_win = window(999, "srx-ui", "dev.sharbh.ui", "Overflow");
    assert!(matches!(
        tracker.register_redacted_window(&overflow_win, rect, 10),
        Err(ComputerError::PolicyDenied(_))
    ));

    tracker.record_input_event(
        1,
        &InputEvent::PointerMove {
            x: MAX_POINTER_COORD + 500,
            y: -MAX_POINTER_COORD - 500,
        },
        20,
        1_000,
    );
    let moved = tracker.snapshot(25);
    assert_eq!(
        moved.pointer_pos,
        Some((MAX_POINTER_COORD, -MAX_POINTER_COORD))
    );

    tracker.latch_emergency_stop(30);
    let estop = tracker.snapshot(31);
    assert!(estop.emergency_stop_active);
    assert!(estop.pointer_pos.is_none());
    assert_eq!(estop.annotations.len(), MAX_OVERLAY_ANNOTATIONS);
    assert_eq!(
        estop
            .annotations
            .iter()
            .filter(|a| a.kind == OverlayAnnotationKind::RedactedRegion)
            .count(),
        MAX_REDACTED_WINDOWS
    );
    assert!(
        estop
            .annotations
            .iter()
            .any(|a| a.kind == OverlayAnnotationKind::EmergencyStopBanner)
    );

    // set_active cannot override an active emergency stop until cleared.
    tracker.set_active("grant-after-estop", 32);
    assert!(!tracker.snapshot(33).active);
    tracker.clear_emergency_stop();
    tracker.set_active("grant-after-reset", 34);
    assert!(tracker.snapshot(35).active);
}
