//! Integration tests for Track A Phase-B `F5 Optical` Dual Kawase pipeline in `srx-ui`.

use srx_icons::theme::ThemeId;
use srx_kit::{
    EFFECT_MIX_FULL_BPS, EffectIntent, FidelityProfile, MIN_MODAL_BLUR_APCA_LC,
    OffscreenTargetBudget, PowerSource, ProbeHealth, ShaderFaultBreaker, ShaderPassId,
    ThermalLevel, VrrTearingMode,
};
use srx_proto::UiEffectsYieldRequest;
use srx_ui::{
    DesktopShell, HeadlessDesktopBackend, MAX_OPTICAL_SCRATCH_BYTES, MAX_OPTICAL_WGSL_BYTES,
    OPTICAL_DOWNSAMPLE_WGSL, OPTICAL_UPSAMPLE_WGSL, OpticalBlurPipeline, OpticalFaultKind,
    OpticalPassOutcome, OpticalRect, OpticalSkipReason, validate_optical_wgsl_contract,
};

fn optical_workstation_shell(theme_id: ThemeId) -> DesktopShell {
    let mut shell = DesktopShell::new(Box::new(HeadlessDesktopBackend::default()), false, theme_id);
    shell.host_snapshot.total_ram_bytes = Some(64 * 1024 * 1024 * 1024);
    shell.host_snapshot.available_ram_bytes = Some(48 * 1024 * 1024 * 1024);
    shell.host_snapshot.vram_budget_bytes = Some(16 * 1024 * 1024 * 1024);
    shell.host_snapshot.vram_usage_bytes = Some(1024 * 1024 * 1024);
    shell.host_snapshot.gpu_kind = srx_kit::GpuAdapterKind::Discrete;
    shell.host_snapshot.remote_session = srx_kit::RemoteKind::Local;
    shell.host_snapshot.power_source = PowerSource::Ac;
    shell.host_snapshot.thermal_state = ThermalLevel::Nominal;
    shell.host_snapshot.psi_some_avg10_bps = 0;
    shell.host_snapshot.os_reduced_motion = false;
    shell.host_snapshot.os_reduced_transparency = false;
    shell.host_snapshot.supports_verified_backdrop_blur = true;
    shell.host_snapshot.display_refresh_mhz = 240_000;
    shell.host_snapshot.health.power = ProbeHealth::Live;
    shell.host_snapshot.health.thermal = ProbeHealth::Live;
    shell.host_snapshot.health.memory = ProbeHealth::Live;
    shell.host_snapshot.health.accessibility = ProbeHealth::Live;
    shell.host_snapshot.health.display = ProbeHealth::Live;
    shell.host_snapshot.health.gpu = ProbeHealth::Live;
    shell.host_snapshot.health.remote = ProbeHealth::Live;
    let _ = shell.set_morph_slider(false, 100, Some(FidelityProfile::Optical), 0);
    let _ = shell.evaluate_morph(2_000);
    let _ = shell.evaluate_morph(7_500);
    let _ = shell.evaluate_morph(8_000);
    let _ = shell.evaluate_morph(13_500);
    shell
}

fn fill_checkerboard(w: u32, h: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let bright = ((x / 2) + (y / 2)).is_multiple_of(2);
            let idx = ((y * w + x) * 4) as usize;
            let (r, g, b) = if bright {
                (245, 245, 245)
            } else {
                (12, 18, 28)
            };
            buf[idx] = r;
            buf[idx + 1] = g;
            buf[idx + 2] = b;
            buf[idx + 3] = 255;
        }
    }
    buf
}

#[test]
fn optical_wgsl_audit_accepts_static_shaders_and_rejects_adversarial_inputs() {
    assert!(validate_optical_wgsl_contract(OPTICAL_DOWNSAMPLE_WGSL).is_ok());
    assert!(validate_optical_wgsl_contract(OPTICAL_UPSAMPLE_WGSL).is_ok());

    let compute = format!("{OPTICAL_DOWNSAMPLE_WGSL}\n@  compute fn bad() {{}}");
    assert_eq!(
        validate_optical_wgsl_contract(&compute),
        Err(OpticalFaultKind::WgslValidation)
    );
    let nul = format!("{OPTICAL_UPSAMPLE_WGSL}\0");
    assert_eq!(
        validate_optical_wgsl_contract(&nul),
        Err(OpticalFaultKind::WgslValidation)
    );
    let loop_kw = format!("{OPTICAL_DOWNSAMPLE_WGSL}\nwhile (true) {{}}");
    assert_eq!(
        validate_optical_wgsl_contract(&loop_kw),
        Err(OpticalFaultKind::WgslValidation)
    );
    let huge = "a".repeat(MAX_OPTICAL_WGSL_BYTES + 1);
    assert_eq!(
        validate_optical_wgsl_contract(&huge),
        Err(OpticalFaultKind::WgslValidation)
    );
}

#[test]
fn shell_phase_b_opt_in_plans_optical_and_excludes_zone0_safety_capsule() {
    let mut shell = optical_workstation_shell(ThemeId::SharbhDark);
    assert!(shell.active_theme_apca_lc() >= MIN_MODAL_BLUR_APCA_LC);
    assert!(!shell.phase_b_optical_enabled);
    assert_eq!(shell.active_effect_intent().shader_pass, ShaderPassId::None);

    let intent = shell.set_phase_b_optical_enabled(true, 14_000);
    assert_eq!(intent.profile, FidelityProfile::Optical);
    assert_eq!(
        intent.shader_pass,
        ShaderPassId::DualKawaseModalBlurQuarterRes
    );

    let modal = OpticalRect::new(20, 16, 120, 80);
    let regular = shell.plan_modal_optical_pass(
        modal,
        320,
        240,
        false,
        true,
        VrrTearingMode::WaylandTearingControlV1,
    );
    assert_eq!(regular.pass, ShaderPassId::DualKawaseModalBlurQuarterRes);
    assert_eq!(regular.skip_reason, None);
    assert_eq!(regular.vrr_tearing, VrrTearingMode::WaylandTearingControlV1);
    assert_eq!(regular.half_dims, (60, 40));
    assert_eq!(regular.quarter_dims, (30, 20));
    assert!(regular.scratch_bytes > 0 && regular.scratch_bytes <= MAX_OPTICAL_SCRATCH_BYTES);

    let zone0 = shell.plan_modal_optical_pass(
        modal,
        320,
        240,
        true,
        true,
        VrrTearingMode::WaylandTearingControlV1,
    );
    assert_eq!(zone0.pass, ShaderPassId::None);
    assert_eq!(
        zone0.skip_reason,
        Some(OpticalSkipReason::Zone0SafetyCapsule)
    );
    assert_eq!(zone0.vrr_tearing, VrrTearingMode::Disabled);
    assert_eq!(zone0.scratch_bytes, 0);
}

#[test]
fn hc_and_oled_themes_stay_opaque_locked_for_modal_blur() {
    let mut hc = optical_workstation_shell(ThemeId::HcDark);
    assert_eq!(hc.active_theme_apca_lc(), 0);
    let hc_intent = hc.set_phase_b_optical_enabled(true, 14_000);
    assert_eq!(hc_intent.shader_pass, ShaderPassId::None);

    let mut oled = optical_workstation_shell(ThemeId::ShunyaDark);
    assert_eq!(oled.active_theme_apca_lc(), 0);
    let oled_intent = oled.set_phase_b_optical_enabled(true, 14_000);
    assert_eq!(oled_intent.shader_pass, ShaderPassId::None);
}

#[test]
fn dual_kawase_executes_inside_scissor_and_fault_dormant_yield_purge_buffers() {
    let mut shell = optical_workstation_shell(ThemeId::SharbhDark);
    let intent = shell.set_phase_b_optical_enabled(true, 14_000);
    let apca = shell.active_theme_apca_lc();

    let (w, h) = (64u32, 48u32);
    let mut rgba = fill_checkerboard(w, h);
    let before = rgba.clone();
    let modal = OpticalRect::new(16, 12, 32, 24);

    let outcome = shell.optical_pipeline.execute_rgba8_modal_blur(
        &mut rgba,
        w,
        h,
        &intent,
        shell.phase_b_optical_enabled,
        modal,
        [12, 18, 28, 96],
        apca,
        false,
        &mut shell.shader_breaker,
        &mut shell.offscreen_targets,
        102,
    );
    assert!(matches!(outcome, OpticalPassOutcome::Executed { .. }));
    assert!(shell.offscreen_targets.allocated_bytes() > 0);
    assert!(shell.optical_pipeline.scratch_capacity_bytes() > 0);

    let mut changed = 0usize;
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            assert_eq!(rgba[idx + 3], 255);
            if modal.contains(x as i32, y as i32) {
                if rgba[idx..idx + 3] != before[idx..idx + 3] {
                    changed += 1;
                }
            } else {
                assert_eq!(&rgba[idx..idx + 4], &before[idx..idx + 4]);
            }
        }
    }
    assert!(changed > 0);

    // Dormant0Hz purges physical scratch buffers and budget.
    let dormant_freed = shell.enter_dormant_0hz(103);
    assert!(dormant_freed > 0);
    assert_eq!(shell.offscreen_targets.allocated_bytes(), 0);
    assert_eq!(shell.optical_pipeline.scratch_capacity_bytes(), 0);
    assert!(shell.offscreen_targets.reclaim_count() >= 1);

    // Re-execute then verify cooperative UiEffectsYieldRequest purges physical buffers.
    let _ = shell.optical_pipeline.execute_rgba8_modal_blur(
        &mut rgba,
        w,
        h,
        &intent,
        shell.phase_b_optical_enabled,
        modal,
        [12, 18, 28, 96],
        apca,
        false,
        &mut shell.shader_breaker,
        &mut shell.offscreen_targets,
        104,
    );
    let expected_alloc = shell.offscreen_targets.allocated_bytes();
    assert!(expected_alloc > 0);
    let ack = shell.handle_ui_effects_yield(
        &UiEffectsYieldRequest {
            seq: 7,
            reclaim_offscreen_targets: true,
            reason: "llm_active".to_owned(),
        },
        105,
    );
    assert_eq!(ack.reclaimed_bytes, expected_alloc);
    assert!(ack.effects_paused);
    assert_eq!(shell.offscreen_targets.allocated_bytes(), 0);
    assert_eq!(shell.optical_pipeline.scratch_capacity_bytes(), 0);

    // Clear yield signal, step back up to Optical across stability windows, then trip one-strike breaker.
    shell.morph_engine.clear_yield_signal();
    let _ = shell.evaluate_morph(14_500);
    let _ = shell.evaluate_morph(20_000);
    let _ = shell.evaluate_morph(20_500);
    let _ = shell.evaluate_morph(26_000);
    let _ = shell.evaluate_morph(26_500);
    let intent2 = shell.evaluate_morph(32_000);
    assert_eq!(intent2.profile, FidelityProfile::Optical);
    let _ = shell.optical_pipeline.execute_rgba8_modal_blur(
        &mut rgba,
        w,
        h,
        &intent2,
        shell.phase_b_optical_enabled,
        modal,
        [12, 18, 28, 96],
        apca,
        false,
        &mut shell.shader_breaker,
        &mut shell.offscreen_targets,
        32_100,
    );
    let (fallback, reclaimed) =
        shell.record_optical_shader_fault(OpticalFaultKind::GpuDeviceFault, 32_200);
    assert!(reclaimed > 0);
    assert!(shell.shader_breaker.is_tripped());
    assert!(fallback.profile <= FidelityProfile::Layered);
    assert_eq!(fallback.shader_pass, ShaderPassId::None);
    assert_eq!(shell.offscreen_targets.allocated_bytes(), 0);
    assert_eq!(shell.optical_pipeline.scratch_capacity_bytes(), 0);
}

#[test]
fn standalone_pipeline_skips_zone0_and_low_apca_without_allocation() {
    let mut pipeline = OpticalBlurPipeline::new();
    let mut breaker = ShaderFaultBreaker::new();
    let mut budget = OffscreenTargetBudget::new();
    let intent = EffectIntent {
        profile: FidelityProfile::Optical,
        effect_mix_bps: EFFECT_MIX_FULL_BPS,
        blur_enabled: true,
        shadow_enabled: true,
        motion_horizon_ms: 280,
        shader_pass: ShaderPassId::None,
        color_space: srx_kit::DisplayColorSpace::DisplayP3,
    };
    let mut rgba = fill_checkerboard(32, 32);
    assert_eq!(
        pipeline.execute_rgba8_modal_blur(
            &mut rgba,
            32,
            32,
            &intent,
            true,
            OpticalRect::new(4, 4, 16, 16),
            [0, 0, 0, 80],
            85,
            true,
            &mut breaker,
            &mut budget,
            1,
        ),
        OpticalPassOutcome::Skipped(OpticalSkipReason::Zone0SafetyCapsule)
    );
    assert_eq!(
        pipeline.execute_rgba8_modal_blur(
            &mut rgba,
            32,
            32,
            &intent,
            true,
            OpticalRect::new(4, 4, 16, 16),
            [0, 0, 0, 80],
            MIN_MODAL_BLUR_APCA_LC - 1,
            false,
            &mut breaker,
            &mut budget,
            2,
        ),
        OpticalPassOutcome::Skipped(OpticalSkipReason::ApcaBelowFloor { lc: 74, min_lc: 75 })
    );
    assert_eq!(budget.allocated_bytes(), 0);
    assert_eq!(pipeline.scratch_capacity_bytes(), 0);
}
