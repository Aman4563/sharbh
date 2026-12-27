//! Track A Phase-B `F5 Optical` Dual Kawase quarter-resolution modal blur pipeline.
//!
//! Pure Rust (`#![forbid(unsafe_code)]`, zero dependency on `./prangri/` per `ADR-0009`).
//! Enforces static WGSL contract checks, `16 MiB` transient scratch cap, opaque root
//! surface preservation (`alpha = 255`), Zone-0 `SafetyCapsule` exclusion, one-strike
//! [`ShaderFaultBreaker`] fallback, and `Dormant0Hz` VRAM purge.

use core::fmt;
use srx_kit::{
    EFFECT_MIX_FULL_BPS, EffectIntent, FidelityProfile, MIN_MODAL_BLUR_APCA_LC,
    OffscreenTargetBudget, ShaderFaultBreaker, ShaderPassId, VrrTearingMode,
    evaluate_phase_b_shader_pass, resolve_vrr_tearing_mode,
};

/// Maximum byte length allowed for each static optical blur WGSL shader (`4 KiB`).
pub const MAX_OPTICAL_WGSL_BYTES: usize = 4 * 1024;

/// Maximum transient GPU/CPU scratch budget for quarter-res modal blur (`16 MiB`).
pub const MAX_OPTICAL_SCRATCH_BYTES: u64 = 16 * 1024 * 1024;

/// Static audited Dual Kawase 5-tap downsample WGSL shader (zero `@compute`, zero loops).
pub const OPTICAL_DOWNSAMPLE_WGSL: &str = r#"
struct Params {
    texel_size: vec2<f32>,
    uv_min: vec2<f32>,
    uv_max: vec2<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: Params;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = corners[vid];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

fn clamp_uv(uv: vec2<f32>) -> vec2<f32> {
    return clamp(uv, params.uv_min, params.uv_max);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let half_px = params.texel_size * (0.5 * params.offset);
    let c = textureSample(src_tex, src_sampler, clamp_uv(in.uv)) * 4.0;
    let tl = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-half_px.x, -half_px.y)));
    let tr = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(half_px.x, -half_px.y)));
    let bl = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-half_px.x, half_px.y)));
    let br = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(half_px.x, half_px.y)));
    return (c + tl + tr + bl + br) * (1.0 / 8.0);
}
"#;

/// Static audited Dual Kawase 8-tap upsample + scrim composite WGSL shader (zero `@compute`, zero loops).
pub const OPTICAL_UPSAMPLE_WGSL: &str = r#"
struct UpsampleParams {
    texel_size: vec2<f32>,
    uv_min: vec2<f32>,
    uv_max: vec2<f32>,
    scrim_rgba: vec4<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: UpsampleParams;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = corners[vid];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

fn clamp_uv(uv: vec2<f32>) -> vec2<f32> {
    return clamp(uv, params.uv_min, params.uv_max);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let h = params.texel_size * (0.5 * params.offset);
    let s1 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x * 2.0, 0.0)));
    let s2 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x, h.y))) * 2.0;
    let s3 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(0.0, h.y * 2.0)));
    let s4 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x, h.y))) * 2.0;
    let s5 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x * 2.0, 0.0)));
    let s6 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x, -h.y))) * 2.0;
    let s7 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(0.0, -h.y * 2.0)));
    let s8 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x, -h.y))) * 2.0;
    let blurred = (s1 + s2 + s3 + s4 + s5 + s6 + s7 + s8) * (1.0 / 12.0);
    let out_rgb = mix(blurred.rgb, params.scrim_rgba.rgb, params.scrim_rgba.a);
    return vec4<f32>(out_rgb, 1.0);
}
"#;

/// Axis-aligned logical rectangle used for scissor-clipped modal blur passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpticalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl OpticalRect {
    /// Creates a new scissor rectangle.
    #[must_use]
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Clips `self` to `[0, viewport_w) x [0, viewport_h)`, returning `None` if empty.
    #[must_use]
    pub fn clip_to(self, viewport_w: u32, viewport_h: u32) -> Option<Self> {
        if self.width == 0 || self.height == 0 || viewport_w == 0 || viewport_h == 0 {
            return None;
        }
        let x0 = i64::from(self.x).max(0);
        let y0 = i64::from(self.y).max(0);
        let x1 = (i64::from(self.x) + i64::from(self.width)).min(i64::from(viewport_w));
        let y1 = (i64::from(self.y) + i64::from(self.height)).min(i64::from(viewport_h));
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        Some(Self {
            x: x0 as i32,
            y: y0 as i32,
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
        })
    }

    /// Reports whether `(px, py)` falls inside this rectangle.
    #[must_use]
    pub const fn contains(self, px: i32, py: i32) -> bool {
        let x0 = self.x as i64;
        let y0 = self.y as i64;
        let x1 = x0 + self.width as i64;
        let y1 = y0 + self.height as i64;
        let px = px as i64;
        let py = py as i64;
        px >= x0 && px < x1 && py >= y0 && py < y1
    }
}

/// Fault classification that trips the one-strike [`ShaderFaultBreaker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalFaultKind {
    WgslValidation,
    PipelineCompile,
    ScratchBudgetExceeded,
    GpuDeviceFault,
}

impl fmt::Display for OpticalFaultKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WgslValidation => f.write_str("wgsl_validation"),
            Self::PipelineCompile => f.write_str("pipeline_compile"),
            Self::ScratchBudgetExceeded => f.write_str("scratch_budget_exceeded"),
            Self::GpuDeviceFault => f.write_str("gpu_device_fault"),
        }
    }
}

/// Reason a Phase-B optical modal blur pass was skipped before allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalSkipReason {
    Zone0SafetyCapsule,
    PhaseBDisabled,
    ProfileBelowOptical,
    EffectMixNotFull,
    ApcaBelowFloor { lc: u8, min_lc: u8 },
    BreakerTripped,
    EmptyScissor,
}

/// Half-res and quarter-res dimensions plus total `RGBA8` scratch byte footprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuarterResFootprint {
    pub half_dims: (u32, u32),
    pub quarter_dims: (u32, u32),
    pub total_bytes: u64,
}

/// Pure-data render plan for a modal optical pass (`DualKawaseModalBlurQuarterRes` or `None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpticalPassPlan {
    pub pass: ShaderPassId,
    pub scissor: Option<OpticalRect>,
    pub half_dims: (u32, u32),
    pub quarter_dims: (u32, u32),
    pub scratch_bytes: u64,
    pub vrr_tearing: VrrTearingMode,
    pub skip_reason: Option<OpticalSkipReason>,
}

/// Deterministic outcome of executing one Phase-B Dual Kawase modal blur pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalPassOutcome {
    Executed {
        pass: ShaderPassId,
        scissor: OpticalRect,
        half_dims: (u32, u32),
        quarter_dims: (u32, u32),
        scratch_bytes: u64,
        pixels_composited: u64,
    },
    Skipped(OpticalSkipReason),
    FaultFallback {
        fault: OpticalFaultKind,
        fallback_profile: FidelityProfile,
        reclaimed_bytes: u64,
    },
}

/// Cumulative counters recorded by [`OpticalBlurPipeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpticalPipelineStats {
    pub passes_executed: u64,
    pub passes_skipped_zone0: u64,
    pub passes_skipped_policy: u64,
    pub passes_skipped_apca: u64,
    pub passes_skipped_breaker: u64,
    pub faults_recorded: u32,
    pub dormant_purges: u32,
    pub bytes_reclaimed_total: u64,
}

fn contains_wgsl_attribute(src: &str, name: &str) -> bool {
    let mut rest = src;
    while let Some(pos) = rest.find('@') {
        let after = rest[pos + 1..].trim_start_matches(|c: char| c.is_ascii_whitespace());
        if let Some(tail) = after.strip_prefix(name) {
            let boundary_ok = tail
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
            if boundary_ok {
                return true;
            }
        }
        rest = &rest[pos + 1..];
    }
    false
}

fn contains_wgsl_keyword(src: &str, kw: &str) -> bool {
    let bytes = src.as_bytes();
    let kw_bytes = kw.as_bytes();
    let mut offset = 0usize;
    while let Some(rel) = src[offset..].find(kw) {
        let start = offset + rel;
        let end = start + kw_bytes.len();
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let after_ok =
            end == bytes.len() || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

/// Validates static optical blur WGSL against byte bounds, control bytes, `@compute`, and loops.
pub fn validate_optical_wgsl_contract(src: &str) -> Result<(), OpticalFaultKind> {
    if src.is_empty() || src.len() > MAX_OPTICAL_WGSL_BYTES {
        return Err(OpticalFaultKind::WgslValidation);
    }
    if src
        .chars()
        .any(|c| c.is_ascii_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(OpticalFaultKind::WgslValidation);
    }
    if !contains_wgsl_attribute(src, "vertex")
        || !contains_wgsl_attribute(src, "fragment")
        || contains_wgsl_attribute(src, "compute")
    {
        return Err(OpticalFaultKind::WgslValidation);
    }
    if contains_wgsl_keyword(src, "for")
        || contains_wgsl_keyword(src, "while")
        || contains_wgsl_keyword(src, "loop")
    {
        return Err(OpticalFaultKind::WgslValidation);
    }
    Ok(())
}

/// Computes half-res and quarter-res dimensions and checked `RGBA8` scratch footprint.
pub fn compute_quarter_res_footprint(
    scissor: OpticalRect,
) -> Result<QuarterResFootprint, OpticalFaultKind> {
    let half_w = scissor.width.div_ceil(2).max(1);
    let half_h = scissor.height.div_ceil(2).max(1);
    let quarter_w = half_w.div_ceil(2).max(1);
    let quarter_h = half_h.div_ceil(2).max(1);
    let half_bytes = u64::from(half_w)
        .checked_mul(u64::from(half_h))
        .and_then(|px| px.checked_mul(4))
        .ok_or(OpticalFaultKind::ScratchBudgetExceeded)?;
    let quarter_bytes = u64::from(quarter_w)
        .checked_mul(u64::from(quarter_h))
        .and_then(|px| px.checked_mul(4))
        .ok_or(OpticalFaultKind::ScratchBudgetExceeded)?;
    let total_bytes = half_bytes
        .checked_add(quarter_bytes)
        .ok_or(OpticalFaultKind::ScratchBudgetExceeded)?;
    if total_bytes > MAX_OPTICAL_SCRATCH_BYTES {
        return Err(OpticalFaultKind::ScratchBudgetExceeded);
    }
    Ok(QuarterResFootprint {
        half_dims: (half_w, half_h),
        quarter_dims: (quarter_w, quarter_h),
        total_bytes,
    })
}

/// Track A Phase-B `F5 Optical` Dual Kawase scratch pool and pass controller.
///
/// Breaker and budget state live on [`crate::DesktopShell`] so UI diagnostics
/// and IPC pressure yields share one authoritative record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpticalBlurPipeline {
    half_res: Vec<u8>,
    half_dims: (u32, u32),
    quarter_res: Vec<u8>,
    quarter_dims: (u32, u32),
    wgsl_verified: bool,
    stats: OpticalPipelineStats,
}

impl OpticalBlurPipeline {
    /// Creates an empty optical blur pipeline with zero allocated scratch bytes.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            half_res: Vec::new(),
            half_dims: (0, 0),
            quarter_res: Vec::new(),
            quarter_dims: (0, 0),
            wgsl_verified: false,
            stats: OpticalPipelineStats {
                passes_executed: 0,
                passes_skipped_zone0: 0,
                passes_skipped_policy: 0,
                passes_skipped_apca: 0,
                passes_skipped_breaker: 0,
                faults_recorded: 0,
                dormant_purges: 0,
                bytes_reclaimed_total: 0,
            },
        }
    }

    /// Returns live physical heap capacity of transient scratch targets in bytes.
    #[must_use]
    pub const fn scratch_capacity_bytes(&self) -> usize {
        self.half_res
            .capacity()
            .saturating_add(self.quarter_res.capacity())
    }

    /// Returns cumulative pipeline telemetry counters.
    #[must_use]
    pub const fn stats(&self) -> OpticalPipelineStats {
        self.stats
    }

    /// Plans a modal blur pass and VRR tearing policy, forcing Zone 0 off unconditionally.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn plan_modal_pass(
        &self,
        intent: &EffectIntent,
        phase_b_enabled: bool,
        modal_rect: OpticalRect,
        viewport_w: u32,
        viewport_h: u32,
        backdrop_apca_lc: u8,
        is_zone0: bool,
        refresh_mhz: u32,
        fullscreen: bool,
        requested_tearing: VrrTearingMode,
        breaker: &ShaderFaultBreaker,
    ) -> OpticalPassPlan {
        let vrr_tearing =
            resolve_vrr_tearing_mode(requested_tearing, refresh_mhz, fullscreen, is_zone0);
        let skip = |reason| OpticalPassPlan {
            pass: ShaderPassId::None,
            scissor: None,
            half_dims: (0, 0),
            quarter_dims: (0, 0),
            scratch_bytes: 0,
            vrr_tearing,
            skip_reason: Some(reason),
        };

        if is_zone0 {
            return skip(OpticalSkipReason::Zone0SafetyCapsule);
        }
        if breaker.is_tripped() {
            return skip(OpticalSkipReason::BreakerTripped);
        }
        if !phase_b_enabled {
            return skip(OpticalSkipReason::PhaseBDisabled);
        }
        if intent.profile != FidelityProfile::Optical {
            return skip(OpticalSkipReason::ProfileBelowOptical);
        }
        if intent.effect_mix_bps != EFFECT_MIX_FULL_BPS {
            return skip(OpticalSkipReason::EffectMixNotFull);
        }
        if backdrop_apca_lc < MIN_MODAL_BLUR_APCA_LC {
            return skip(OpticalSkipReason::ApcaBelowFloor {
                lc: backdrop_apca_lc,
                min_lc: MIN_MODAL_BLUR_APCA_LC,
            });
        }
        let pass = evaluate_phase_b_shader_pass(intent, phase_b_enabled, backdrop_apca_lc, breaker);
        if pass != ShaderPassId::DualKawaseModalBlurQuarterRes {
            return skip(OpticalSkipReason::PhaseBDisabled);
        }
        let Some(scissor) = modal_rect.clip_to(viewport_w, viewport_h) else {
            return skip(OpticalSkipReason::EmptyScissor);
        };
        let Ok(fp) = compute_quarter_res_footprint(scissor) else {
            return skip(OpticalSkipReason::EmptyScissor);
        };
        OpticalPassPlan {
            pass,
            scissor: Some(scissor),
            half_dims: fp.half_dims,
            quarter_dims: fp.quarter_dims,
            scratch_bytes: fp.total_bytes,
            vrr_tearing,
            skip_reason: None,
        }
    }

    /// Executes a scissor-clipped 2-level Dual Kawase modal blur on an `RGBA8` framebuffer.
    #[allow(clippy::too_many_arguments)]
    pub fn execute_rgba8_modal_blur(
        &mut self,
        rgba: &mut [u8],
        surface_w: u32,
        surface_h: u32,
        intent: &EffectIntent,
        phase_b_enabled: bool,
        modal_rect: OpticalRect,
        theme_scrim_rgba: [u8; 4],
        backdrop_apca_lc: u8,
        is_zone0: bool,
        breaker: &mut ShaderFaultBreaker,
        budget: &mut OffscreenTargetBudget,
        now_ms: u64,
    ) -> OpticalPassOutcome {
        let plan = self.plan_modal_pass(
            intent,
            phase_b_enabled,
            modal_rect,
            surface_w,
            surface_h,
            backdrop_apca_lc,
            is_zone0,
            60_000,
            false,
            VrrTearingMode::Disabled,
            breaker,
        );
        if let Some(reason) = plan.skip_reason {
            match reason {
                OpticalSkipReason::Zone0SafetyCapsule => {
                    self.stats.passes_skipped_zone0 =
                        self.stats.passes_skipped_zone0.saturating_add(1);
                }
                OpticalSkipReason::ApcaBelowFloor { .. } => {
                    self.stats.passes_skipped_apca =
                        self.stats.passes_skipped_apca.saturating_add(1);
                }
                OpticalSkipReason::BreakerTripped => {
                    self.stats.passes_skipped_breaker =
                        self.stats.passes_skipped_breaker.saturating_add(1);
                }
                OpticalSkipReason::PhaseBDisabled
                | OpticalSkipReason::ProfileBelowOptical
                | OpticalSkipReason::EffectMixNotFull
                | OpticalSkipReason::EmptyScissor => {
                    self.stats.passes_skipped_policy =
                        self.stats.passes_skipped_policy.saturating_add(1);
                }
            }
            return OpticalPassOutcome::Skipped(reason);
        }

        let Some(scissor) = plan.scissor else {
            return OpticalPassOutcome::Skipped(OpticalSkipReason::EmptyScissor);
        };

        if !self.wgsl_verified {
            if let Err(fault) = validate_optical_wgsl_contract(OPTICAL_DOWNSAMPLE_WGSL)
                .and_then(|()| validate_optical_wgsl_contract(OPTICAL_UPSAMPLE_WGSL))
            {
                return self.trip_fault(fault, breaker, budget, now_ms);
            }
            self.wgsl_verified = true;
        }

        let fp = match compute_quarter_res_footprint(scissor) {
            Ok(fp) => fp,
            Err(fault) => return self.trip_fault(fault, breaker, budget, now_ms),
        };
        let (hw, hh) = fp.half_dims;
        let (qw, qh) = fp.quarter_dims;
        let half_len = (hw as usize)
            .checked_mul(hh as usize)
            .and_then(|px| px.checked_mul(4));
        let quarter_len = (qw as usize)
            .checked_mul(qh as usize)
            .and_then(|px| px.checked_mul(4));
        let (Some(half_len), Some(quarter_len)) = (half_len, quarter_len) else {
            return self.trip_fault(
                OpticalFaultKind::ScratchBudgetExceeded,
                breaker,
                budget,
                now_ms,
            );
        };

        let resized = self.half_res.len() != half_len || self.quarter_res.len() != quarter_len;
        if resized {
            self.half_res.resize(half_len, 0);
            self.quarter_res.resize(quarter_len, 0);
        }
        self.half_dims = fp.half_dims;
        self.quarter_dims = fp.quarter_dims;
        if resized || budget.allocated_bytes() != fp.total_bytes {
            let _ = budget.reclaim_all();
            budget.allocate(fp.total_bytes);
        }

        let pixels_composited = run_dual_kawase_rgba8(
            rgba,
            surface_w,
            scissor,
            &mut self.half_res,
            fp.half_dims,
            &mut self.quarter_res,
            fp.quarter_dims,
            theme_scrim_rgba,
        );
        self.stats.passes_executed = self.stats.passes_executed.saturating_add(1);
        OpticalPassOutcome::Executed {
            pass: plan.pass,
            scissor,
            half_dims: fp.half_dims,
            quarter_dims: fp.quarter_dims,
            scratch_bytes: fp.total_bytes,
            pixels_composited,
        }
    }

    /// Trips the one-strike breaker and physically releases transient scratch buffers.
    pub fn trip_fault(
        &mut self,
        fault: OpticalFaultKind,
        breaker: &mut ShaderFaultBreaker,
        budget: &mut OffscreenTargetBudget,
        now_ms: u64,
    ) -> OpticalPassOutcome {
        breaker.record_fault(ShaderPassId::DualKawaseModalBlurQuarterRes, now_ms);
        let reclaimed_bytes = self.purge_targets(budget);
        self.stats.faults_recorded = self.stats.faults_recorded.saturating_add(1);
        OpticalPassOutcome::FaultFallback {
            fault,
            fallback_profile: FidelityProfile::Layered,
            reclaimed_bytes,
        }
    }

    /// Physically frees scratch buffers and returns reclaimed budget bytes.
    pub fn purge_targets(&mut self, budget: &mut OffscreenTargetBudget) -> u64 {
        self.half_res.clear();
        self.half_res.shrink_to_fit();
        self.quarter_res.clear();
        self.quarter_res.shrink_to_fit();
        self.half_dims = (0, 0);
        self.quarter_dims = (0, 0);
        let freed = budget.reclaim_all();
        self.stats.bytes_reclaimed_total = self.stats.bytes_reclaimed_total.saturating_add(freed);
        freed
    }

    /// Purges transient scratch buffers on `Dormant0Hz` entry.
    pub fn on_dormant_0hz(&mut self, budget: &mut OffscreenTargetBudget) -> u64 {
        self.half_res.clear();
        self.half_res.shrink_to_fit();
        self.quarter_res.clear();
        self.quarter_res.shrink_to_fit();
        self.half_dims = (0, 0);
        self.quarter_dims = (0, 0);
        let freed = budget.on_dormant_0hz();
        self.stats.dormant_purges = self.stats.dormant_purges.saturating_add(1);
        self.stats.bytes_reclaimed_total = self.stats.bytes_reclaimed_total.saturating_add(freed);
        freed
    }
}

#[inline]
fn sample_rgb(buf: &[u8], w: u32, h: u32, x: i32, y: i32) -> [u32; 3] {
    let cx = x.clamp(0, w.saturating_sub(1) as i32) as usize;
    let cy = y.clamp(0, h.saturating_sub(1) as i32) as usize;
    let idx = (cy * (w as usize) + cx) * 4;
    if idx + 2 >= buf.len() {
        return [0, 0, 0];
    }
    [
        u32::from(buf[idx]),
        u32::from(buf[idx + 1]),
        u32::from(buf[idx + 2]),
    ]
}

#[inline]
fn sample_scissor_rgb(
    surface: &[u8],
    surf_w: u32,
    scissor: OpticalRect,
    local_x: i32,
    local_y: i32,
) -> [u32; 3] {
    let lx = local_x.clamp(0, scissor.width.saturating_sub(1) as i32);
    let ly = local_y.clamp(0, scissor.height.saturating_sub(1) as i32);
    let sx = (scissor.x + lx).max(0) as usize;
    let sy = (scissor.y + ly).max(0) as usize;
    let idx = (sy * (surf_w as usize) + sx) * 4;
    if idx + 2 >= surface.len() {
        return [0, 0, 0];
    }
    [
        u32::from(surface[idx]),
        u32::from(surface[idx + 1]),
        u32::from(surface[idx + 2]),
    ]
}

#[allow(clippy::too_many_arguments)]
fn run_dual_kawase_rgba8(
    surface: &mut [u8],
    surf_w: u32,
    scissor: OpticalRect,
    half_buf: &mut [u8],
    half_dims: (u32, u32),
    quarter_buf: &mut [u8],
    quarter_dims: (u32, u32),
    scrim_rgba: [u8; 4],
) -> u64 {
    let (hw, hh) = half_dims;
    let (qw, qh) = quarter_dims;

    // Pass 1: 5-tap Dual Kawase downsample surface[scissor] -> half_res.
    for dy in 0..hh {
        let sy = (dy as i32) * 2;
        for dx in 0..hw {
            let sx = (dx as i32) * 2;
            let c = sample_scissor_rgb(surface, surf_w, scissor, sx, sy);
            let tl = sample_scissor_rgb(surface, surf_w, scissor, sx - 1, sy - 1);
            let tr = sample_scissor_rgb(surface, surf_w, scissor, sx + 1, sy - 1);
            let bl = sample_scissor_rgb(surface, surf_w, scissor, sx - 1, sy + 1);
            let br = sample_scissor_rgb(surface, surf_w, scissor, sx + 1, sy + 1);
            let idx = ((dy as usize) * (hw as usize) + (dx as usize)) * 4;
            if idx + 3 < half_buf.len() {
                half_buf[idx] = ((c[0] * 4 + tl[0] + tr[0] + bl[0] + br[0] + 4) / 8) as u8;
                half_buf[idx + 1] = ((c[1] * 4 + tl[1] + tr[1] + bl[1] + br[1] + 4) / 8) as u8;
                half_buf[idx + 2] = ((c[2] * 4 + tl[2] + tr[2] + bl[2] + br[2] + 4) / 8) as u8;
                half_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 2: 5-tap Dual Kawase downsample half_res -> quarter_res.
    for dy in 0..qh {
        let sy = (dy as i32) * 2;
        for dx in 0..qw {
            let sx = (dx as i32) * 2;
            let c = sample_rgb(half_buf, hw, hh, sx, sy);
            let tl = sample_rgb(half_buf, hw, hh, sx - 1, sy - 1);
            let tr = sample_rgb(half_buf, hw, hh, sx + 1, sy - 1);
            let bl = sample_rgb(half_buf, hw, hh, sx - 1, sy + 1);
            let br = sample_rgb(half_buf, hw, hh, sx + 1, sy + 1);
            let idx = ((dy as usize) * (qw as usize) + (dx as usize)) * 4;
            if idx + 3 < quarter_buf.len() {
                quarter_buf[idx] = ((c[0] * 4 + tl[0] + tr[0] + bl[0] + br[0] + 4) / 8) as u8;
                quarter_buf[idx + 1] = ((c[1] * 4 + tl[1] + tr[1] + bl[1] + br[1] + 4) / 8) as u8;
                quarter_buf[idx + 2] = ((c[2] * 4 + tl[2] + tr[2] + bl[2] + br[2] + 4) / 8) as u8;
                quarter_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 3: 8-tap Dual Kawase upsample quarter_res -> half_res.
    for dy in 0..hh {
        let sy = (dy / 2) as i32;
        for dx in 0..hw {
            let sx = (dx / 2) as i32;
            let s1 = sample_rgb(quarter_buf, qw, qh, sx - 2, sy);
            let s2 = sample_rgb(quarter_buf, qw, qh, sx - 1, sy + 1);
            let s3 = sample_rgb(quarter_buf, qw, qh, sx, sy + 2);
            let s4 = sample_rgb(quarter_buf, qw, qh, sx + 1, sy + 1);
            let s5 = sample_rgb(quarter_buf, qw, qh, sx + 2, sy);
            let s6 = sample_rgb(quarter_buf, qw, qh, sx + 1, sy - 1);
            let s7 = sample_rgb(quarter_buf, qw, qh, sx, sy - 2);
            let s8 = sample_rgb(quarter_buf, qw, qh, sx - 1, sy - 1);
            let idx = ((dy as usize) * (hw as usize) + (dx as usize)) * 4;
            if idx + 3 < half_buf.len() {
                half_buf[idx] = ((s1[0]
                    + s2[0] * 2
                    + s3[0]
                    + s4[0] * 2
                    + s5[0]
                    + s6[0] * 2
                    + s7[0]
                    + s8[0] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 1] = ((s1[1]
                    + s2[1] * 2
                    + s3[1]
                    + s4[1] * 2
                    + s5[1]
                    + s6[1] * 2
                    + s7[1]
                    + s8[1] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 2] = ((s1[2]
                    + s2[2] * 2
                    + s3[2]
                    + s4[2] * 2
                    + s5[2]
                    + s6[2] * 2
                    + s7[2]
                    + s8[2] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 4: 8-tap Dual Kawase upsample half_res -> surface[scissor] + opaque scrim composite.
    let sr = u32::from(scrim_rgba[0]);
    let sg = u32::from(scrim_rgba[1]);
    let sb = u32::from(scrim_rgba[2]);
    let sa = u32::from(scrim_rgba[3]);
    let inv = 255 - sa;
    let mut composited = 0u64;

    for ly in 0..scissor.height {
        let sy = (ly / 2) as i32;
        let py = (scissor.y + ly as i32) as usize;
        for lx in 0..scissor.width {
            let sx = (lx / 2) as i32;
            let px = (scissor.x + lx as i32) as usize;
            let s1 = sample_rgb(half_buf, hw, hh, sx - 2, sy);
            let s2 = sample_rgb(half_buf, hw, hh, sx - 1, sy + 1);
            let s3 = sample_rgb(half_buf, hw, hh, sx, sy + 2);
            let s4 = sample_rgb(half_buf, hw, hh, sx + 1, sy + 1);
            let s5 = sample_rgb(half_buf, hw, hh, sx + 2, sy);
            let s6 = sample_rgb(half_buf, hw, hh, sx + 1, sy - 1);
            let s7 = sample_rgb(half_buf, hw, hh, sx, sy - 2);
            let s8 = sample_rgb(half_buf, hw, hh, sx - 1, sy - 1);
            let br =
                (s1[0] + s2[0] * 2 + s3[0] + s4[0] * 2 + s5[0] + s6[0] * 2 + s7[0] + s8[0] * 2 + 6)
                    / 12;
            let bg =
                (s1[1] + s2[1] * 2 + s3[1] + s4[1] * 2 + s5[1] + s6[1] * 2 + s7[1] + s8[1] * 2 + 6)
                    / 12;
            let bb =
                (s1[2] + s2[2] * 2 + s3[2] + s4[2] * 2 + s5[2] + s6[2] * 2 + s7[2] + s8[2] * 2 + 6)
                    / 12;
            let idx = (py * (surf_w as usize) + px) * 4;
            if idx + 3 < surface.len() {
                surface[idx] = ((sr * sa + br * inv + 127) / 255) as u8;
                surface[idx + 1] = ((sg * sa + bg * inv + 127) / 255) as u8;
                surface[idx + 2] = ((sb * sa + bb * inv + 127) / 255) as u8;
                surface[idx + 3] = 255;
                composited = composited.saturating_add(1);
            }
        }
    }

    composited
}
