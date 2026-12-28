//! Pure-Rust Wave 9 Stage 2 semantic Y-only TrueType bytecode hinting and static verifier.
//!
//! Emits minimal, deterministic, zero-X-axis TrueType instructions (`SVTCA[0]`, `MIAP`, `MIRP`,
//! `SRP0`/`SRP1`/`SRP2`, `IP`, `MDAP`, `IUP[0]`) plus `gasp`, `cvt `, `fpgm`, and `prep` tables
//! with `< 22 ppem` overshoot suppression.

use crate::outline::{ASCENDER, DESCENDER, GlyphOutline};
use std::collections::BTreeSet;

/// Number of signed 16-bit entries in the Stage 2 `cvt ` table (32 bytes total).
pub const CVT_LEN: usize = 16;

/// Canonical Y-axis design metrics used to build `cvt ` entries and per-glyph hinting programs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HintMetrics {
    pub x_height: i16,
    pub cap_height: i16,
    pub asc_top: i16,
    pub desc_bot: i16,
    pub overshoot: i16,
    pub h_bar: i16,
    pub thin_bar: i16,
    pub shiro_y: i16,
    pub shiro_h: i16,
}

impl HintMetrics {
    /// Derives calibrated Y-axis hinting metrics for a family weight and metric mode.
    #[must_use]
    pub fn for_meta(weight_class: u16, is_mono: bool) -> Self {
        let clamped = weight_class.clamp(400, 700);
        let t = (f64::from(clamped) - 400.0) / 300.0;
        let x_height = if is_mono { 1126 } else { 1096 };
        let h_bar = if is_mono {
            (168.0 + 80.0 * t).round() as i16
        } else {
            (152.0 + 76.0 * t).round() as i16
        };
        let thin_bar = (f64::from(h_bar) * 0.85).round() as i16;
        let shiro_h = (128.0 + 50.0 * t).round() as i16;
        Self {
            x_height,
            cap_height: 1496,
            asc_top: 1546,
            desc_bot: -380,
            overshoot: 24,
            h_bar,
            thin_bar,
            shiro_y: 1220,
            shiro_h,
        }
    }
}

/// Statistics returned by [`verify_y_only_bytecode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BytecodeStats {
    pub instruction_count: usize,
    pub max_stack_depth: usize,
    pub miap_count: usize,
    pub mirp_count: usize,
    pub ip_count: usize,
    pub iup_count: usize,
}

/// Encodes the Stage 2 `gasp` version 1 table:
/// single range `0..=65535 ppem` with `GRIDFIT | DOGRAY | SYMMETRIC_GRIDFIT | SYMMETRIC_SMOOTHING` (`0x000F`).
#[must_use]
pub fn encode_gasp_stage2() -> Vec<u8> {
    let mut buf = Vec::with_capacity(8);
    buf.extend_from_slice(&1u16.to_be_bytes());
    buf.extend_from_slice(&1u16.to_be_bytes());
    buf.extend_from_slice(&0xFFFFu16.to_be_bytes());
    buf.extend_from_slice(&0x000Fu16.to_be_bytes());
    buf
}

/// Encodes the 16-entry (32-byte) Stage 2 Control Value Table (`cvt `).
///
/// Relative stem distances (`5=h_bar`, `6=thin_bar`, `11=shiro_h`) remain strictly positive
/// for `MIRP`, while absolute alignment zones (`0..=4`, `7..=10`, `12..=15`) hold Y coordinates.
#[must_use]
pub fn encode_cvt(metrics: HintMetrics) -> Vec<u8> {
    let values: [i16; CVT_LEN] = [
        0,
        metrics.x_height,
        metrics.cap_height,
        metrics.asc_top,
        metrics.desc_bot,
        metrics.h_bar,
        metrics.thin_bar,
        metrics.shiro_y,
        -metrics.overshoot,
        metrics.x_height + metrics.overshoot,
        metrics.cap_height + metrics.overshoot,
        metrics.shiro_h,
        DESCENDER,
        ASCENDER,
        metrics.cap_height / 2,
        metrics.x_height / 2,
    ];
    let mut buf = Vec::with_capacity(CVT_LEN * 2);
    for v in values {
        buf.extend_from_slice(&v.to_be_bytes());
    }
    buf
}

/// Encodes the minimal `fpgm` table (`PUSHB_1 0; FDEF; ENDF`, matches `maxFunctionDefs = 1`).
#[must_use]
pub fn encode_fpgm() -> Vec<u8> {
    vec![0xB0, 0x00, 0x2C, 0x2D]
}

/// Encodes the `prep` control value program with dropout control, `SCVTCI = 68`,
/// and `< 22 ppem` optical overshoot suppression (`CVT[8..=10] <- CVT[0..=2]`).
#[must_use]
pub fn encode_prep() -> Vec<u8> {
    vec![
        0xB8, 0x01, 0xFF, 0x85, // PUSHW_1 0x01FF; SCANCTRL
        0xB0, 0x04, 0x8D, // PUSHB_1 4; SCANTYPE
        0xB0, 0x44, 0x1D, // PUSHB_1 68; SCVTCI
        0x4B, // MPPEM
        0xB0, 0x16, // PUSHB_1 22
        0x50, // LT (ppem < 22)
        0x58, // IF
        0xB1, 0x08, 0x00, 0x45, 0x44, // PUSHB_2 8, 0; RCVT; WCVTP
        0xB1, 0x09, 0x01, 0x45, 0x44, // PUSHB_2 9, 1; RCVT; WCVTP
        0xB1, 0x0A, 0x02, 0x45, 0x44, // PUSHB_2 10, 2; RCVT; WCVTP
        0x59, // EIF
    ]
}

#[derive(Debug, Clone, Copy)]
struct FlatPoint {
    contour: usize,
    x: i16,
    y: i16,
    on_curve: bool,
    is_horiz_flat: bool,
    is_y_feature: bool,
}

#[derive(Debug, Clone, Copy)]
struct ZoneAnchor {
    pt_idx: usize,
    cvt_idx: u8,
    y: i16,
    x: i16,
    dir: i16,
    is_shiro: bool,
}

fn push_u16(code: &mut Vec<u8>, value: usize) {
    if value <= 255 {
        code.push(0xB0);
        code.push(value as u8);
    } else {
        let hi = ((value >> 8) & 0x7F) as u8;
        let lo = (value & 0xFF) as u8;
        code.push(0xB8);
        code.push(hi);
        code.push(lo);
    }
}

fn push_pair(code: &mut Vec<u8>, pt_idx: usize, cvt_idx: u8) {
    if pt_idx <= 255 {
        code.extend_from_slice(&[0xB1, pt_idx as u8, cvt_idx]);
    } else {
        let hi = ((pt_idx >> 8) & 0x7F) as u8;
        let lo = (pt_idx & 0xFF) as u8;
        code.extend_from_slice(&[0xB9, hi, lo, 0x00, cvt_idx]);
    }
}

fn collect_flat_points(outline: &GlyphOutline) -> Vec<FlatPoint> {
    let total: usize = outline.contours.iter().map(|c| c.0.len()).sum();
    let mut flat = Vec::with_capacity(total);
    for (ci, c) in outline.contours.iter().enumerate() {
        let n = c.0.len();
        if n == 0 {
            continue;
        }
        for i in 0..n {
            let p = c.0[i];
            let prev = c.0[(i + n - 1) % n];
            let next = c.0[(i + 1) % n];
            let prev2 = c.0[(i + n - (2 % n)) % n];
            let next2 = c.0[(i + 2) % n];
            let flat_prev =
                prev.on_curve && (prev.y - p.y).abs() <= 2 && (prev.x - p.x).abs() >= 40;
            let flat_next =
                next.on_curve && (next.y - p.y).abs() <= 2 && (next.x - p.x).abs() >= 40;
            let is_horiz_flat = p.on_curve && (flat_prev || flat_next);
            let is_y_min = p.y <= prev.y
                && p.y <= next.y
                && (p.y < prev.y || p.y < next.y || (p.y < prev2.y && p.y < next2.y));
            let is_y_max = p.y >= prev.y
                && p.y >= next.y
                && (p.y > prev.y || p.y > next.y || (p.y > prev2.y && p.y > next2.y));
            let is_y_feature = p.on_curve && (is_horiz_flat || is_y_min || is_y_max);
            flat.push(FlatPoint {
                contour: ci,
                x: p.x,
                y: p.y,
                on_curve: p.on_curve,
                is_horiz_flat,
                is_y_feature,
            });
        }
    }
    flat
}

fn select_stem_cvt(dy: i16, metrics: HintMetrics, is_shiro: bool) -> u8 {
    if is_shiro {
        return 11;
    }
    let dh = (dy - metrics.h_bar).abs();
    let dt = (dy - metrics.thin_bar).abs();
    if dh <= dt { 5 } else { 6 }
}

/// Generates a semantic Y-only TrueType hinting program for one glyph outline.
///
/// Stages:
/// - **Stage A (`MIAP[1]`):** snaps tightest on-curve Y-feature per contour to active blue zones (`±28` FUnits).
/// - **Stage B (`SRP0` + `MIRP[01101]`):** locks opposite-facing horizontal stem/Shirorekha edges.
/// - **Stage C (`SRP1` + `SRP2` + `IP` + `MDAP[1]` + `MIRP[01101]`):** interpolates up to 2 mid-height crossbars.
/// - **Stage D (`IUP[0]`):** interpolates untouched points vertically only.
///
/// Returns an empty vector when no blue-zone anchor matches.
#[must_use]
pub fn generate_y_only_glyph_program(outline: &GlyphOutline, metrics: HintMetrics) -> Vec<u8> {
    const ZONE_TOL: i16 = 28;
    const MAX_HINTED_CONTOURS: usize = 6;
    const MAX_CROSSBARS: usize = 2;

    let flat = collect_flat_points(outline);
    if flat.is_empty() {
        return Vec::new();
    }

    let bot_zones: [(i16, u8); 3] = [(0, 0), (-metrics.overshoot, 8), (metrics.desc_bot, 4)];
    let top_zones: [(i16, u8); 6] = [
        (metrics.cap_height, 2),
        (metrics.cap_height + metrics.overshoot, 10),
        (metrics.asc_top, 3),
        (metrics.shiro_y, 7),
        (metrics.x_height, 1),
        (metrics.x_height + metrics.overshoot, 9),
    ];

    let mut anchors: Vec<ZoneAnchor> = Vec::with_capacity(MAX_HINTED_CONTOURS * 4);
    let mut touched: BTreeSet<usize> = BTreeSet::new();
    const MAX_ZONE_ANCHORS: usize = 16;

    // Snap ALL on-curve Y-feature points within each blue zone so multi-leg glyphs
    // (H, M, N, K, E, F, m, n, h, u, w, etc.) keep every foot/top strictly level under IUP[0].
    for ci in 0..outline.contours.len().min(MAX_HINTED_CONTOURS) {
        for (idx, p) in flat.iter().enumerate() {
            if anchors.len() >= MAX_ZONE_ANCHORS {
                break;
            }
            if p.contour != ci || !p.on_curve || !p.is_y_feature || idx > (i16::MAX as usize) {
                continue;
            }
            let mut best: Option<(i16, ZoneAnchor)> = None;
            for (target_y, cvt_idx) in bot_zones {
                let d = (p.y - target_y).abs();
                if d <= ZONE_TOL && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((
                        d,
                        ZoneAnchor {
                            pt_idx: idx,
                            cvt_idx,
                            y: p.y,
                            x: p.x,
                            dir: 1,
                            is_shiro: false,
                        },
                    ));
                }
            }
            for (target_y, cvt_idx) in top_zones {
                let d = (p.y - target_y).abs();
                if d <= ZONE_TOL && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((
                        d,
                        ZoneAnchor {
                            pt_idx: idx,
                            cvt_idx,
                            y: p.y,
                            x: p.x,
                            dir: -1,
                            is_shiro: cvt_idx == 7,
                        },
                    ));
                }
            }
            if let Some((_, a)) = best
                && touched.insert(a.pt_idx)
            {
                anchors.push(a);
            }
        }
    }

    if anchors.is_empty() {
        return Vec::new();
    }

    let mut code = Vec::with_capacity(anchors.len() * 14 + 32);
    code.push(0x00); // SVTCA[0] (Y-axis)

    // Stage A: Blue-zone MIAP[1] anchors.
    let mut bot_anchor: Option<(usize, i16)> = None;
    let mut top_anchor: Option<(usize, i16)> = None;
    for &a in &anchors {
        push_pair(&mut code, a.pt_idx, a.cvt_idx);
        code.push(0x3F); // MIAP[1]
        if a.dir > 0 && bot_anchor.is_none_or(|(_, by)| a.y < by) {
            bot_anchor = Some((a.pt_idx, a.y));
        }
        if a.dir < 0 && top_anchor.is_none_or(|(_, ty)| a.y > ty) {
            top_anchor = Some((a.pt_idx, a.y));
        }
    }

    // Stage B: Opposite-facing horizontal stem & Shirorekha thickness locks via MIRP[01101].
    let min_stem = ((f64::from(metrics.thin_bar) * 0.65).round() as i16).max(80);
    let max_stem = (f64::from(metrics.h_bar) * 1.35).round() as i16;
    let max_shiro_stem = (f64::from(metrics.shiro_h) * 1.35).round() as i16;

    for &a in &anchors {
        let (lo, hi, target) = if a.is_shiro {
            (80i16, max_shiro_stem, metrics.shiro_h)
        } else {
            (min_stem, max_stem, metrics.h_bar)
        };
        let mut best: Option<(i32, i32, usize, i16)> = None;
        for (q_idx, q) in flat.iter().enumerate() {
            if touched.contains(&q_idx) || !q.is_y_feature || q_idx > (i16::MAX as usize) {
                continue;
            }
            let dy = (q.y - a.y) * a.dir;
            if dy < lo || dy > hi {
                continue;
            }
            let dx = (i32::from(q.x) - i32::from(a.x)).abs();
            if dx > 700 {
                continue;
            }
            let err = i32::from((dy - target).abs());
            if best.is_none_or(|(be, bdx, _, _)| (err, dx) < (be, bdx)) {
                best = Some((err, dx, q_idx, dy));
            }
        }
        if let Some((_, _, q_idx, dy)) = best {
            let cvt_idx = select_stem_cvt(dy, metrics, a.is_shiro);
            push_u16(&mut code, a.pt_idx);
            code.push(0x10); // SRP0
            push_pair(&mut code, q_idx, cvt_idx);
            code.push(0xED); // MIRP[01101]
            touched.insert(q_idx);
        }
    }

    // Stage C: Mid-height horizontal crossbar interpolation & thickness locking.
    if let (Some((bot_idx, bot_y)), Some((top_idx, top_y))) = (bot_anchor, top_anchor)
        && top_y - bot_y >= 400
    {
        let y_lo = bot_y + metrics.h_bar + 40;
        let y_hi = top_y - metrics.h_bar - 40;
        let mut candidates: Vec<(i16, usize, usize, i16)> = Vec::new();
        let mut used_bars: Vec<i16> = Vec::new();

        for (p_idx, p) in flat.iter().enumerate() {
            if touched.contains(&p_idx)
                || !p.is_horiz_flat
                || p.y <= y_lo
                || p.y >= y_hi
                || p_idx > (i16::MAX as usize)
            {
                continue;
            }
            let mut partner: Option<(i32, usize, i16)> = None;
            for (q_idx, q) in flat.iter().enumerate() {
                if q_idx == p_idx
                    || touched.contains(&q_idx)
                    || !q.is_horiz_flat
                    || q_idx > (i16::MAX as usize)
                {
                    continue;
                }
                let dy = q.y - p.y;
                if dy < 80 || dy > max_stem {
                    continue;
                }
                let dx = (i32::from(q.x) - i32::from(p.x)).abs();
                if dx > 700 {
                    continue;
                }
                if partner.is_none_or(|(bdx, _, _)| dx < bdx) {
                    partner = Some((dx, q_idx, dy));
                }
            }
            if let Some((_, q_idx, dy)) = partner {
                candidates.push((p.y, p_idx, q_idx, dy));
            }
        }
        candidates.sort_by_key(|&(y, p_idx, _, _)| (y, p_idx));

        let mut emitted = 0usize;
        for (bar_y, p_bot, p_top, dy) in candidates {
            if emitted >= MAX_CROSSBARS {
                break;
            }
            if touched.contains(&p_bot) || touched.contains(&p_top) {
                continue;
            }
            if used_bars.iter().any(|&prev_y| (bar_y - prev_y).abs() < 120) {
                continue;
            }
            let cvt_idx = select_stem_cvt(dy, metrics, false);
            push_u16(&mut code, bot_idx);
            code.push(0x11); // SRP1
            push_u16(&mut code, top_idx);
            code.push(0x12); // SRP2
            push_u16(&mut code, p_bot);
            code.push(0x39); // IP
            push_u16(&mut code, p_bot);
            code.push(0x2F); // MDAP[1]
            push_pair(&mut code, p_top, cvt_idx);
            code.push(0xED); // MIRP[01101]
            touched.insert(p_bot);
            touched.insert(p_top);
            used_bars.push(bar_y);
            emitted += 1;
        }
    }

    // Stage D: Vertical-only interpolation of untouched points.
    code.push(0x30); // IUP[0]
    code
}

fn pop_one(stack: &mut Vec<Option<i32>>, op_name: &str) -> Result<Option<i32>, String> {
    stack
        .pop()
        .ok_or_else(|| format!("TrueType bytecode stack underflow in {op_name}."))
}

fn push_one(
    stack: &mut Vec<Option<i32>>,
    val: Option<i32>,
    max_depth: &mut usize,
) -> Result<(), String> {
    stack.push(val);
    if stack.len() > 32 {
        return Err(format!(
            "TrueType bytecode stack depth {} exceeds maxStackElements 32.",
            stack.len()
        ));
    }
    *max_depth = (*max_depth).max(stack.len());
    Ok(())
}

fn check_point(val: Option<i32>, point_count: usize, op_name: &str) -> Result<(), String> {
    if let Some(p) = val
        && (p < 0 || (p as usize) >= point_count)
    {
        return Err(format!(
            "{op_name} point index {p} out of bounds (point_count={point_count})."
        ));
    }
    Ok(())
}

fn check_cvt(val: Option<i32>, cvt_len: usize, op_name: &str) -> Result<(), String> {
    if let Some(c) = val
        && (c < 0 || (c as usize) >= cvt_len)
    {
        return Err(format!(
            "{op_name} CVT index {c} out of bounds (cvt_len={cvt_len})."
        ));
    }
    Ok(())
}

/// Statically verifies a Stage 2 Y-only TrueType bytecode program.
///
/// Enforces:
/// - Allowlisted Y-only/control opcodes (explicitly rejects X-axis opcodes `0x01`, `0x03`, `0x05`, `0x06..=0x0B`, `0x31`).
/// - Exact instruction bounds, stack depth `0..=32`, zero underflow, and empty final stack.
/// - Balanced `IF`/`EIF` and `FDEF`/`ENDF` blocks.
/// - In-bounds constant point and CVT indices.
/// - For non-empty glyph programs (`!allow_fdef`), verifies leading `SVTCA[0]` and trailing `IUP[0]` when `point_count > 0`.
///
/// # Errors
/// Returns an error describing the first opcode, bounds, stack, or control-flow violation found.
pub fn verify_y_only_bytecode(
    code: &[u8],
    point_count: usize,
    cvt_len: usize,
    allow_fdef: bool,
) -> Result<BytecodeStats, String> {
    if code.is_empty() {
        return Ok(BytecodeStats::default());
    }
    if !allow_fdef && point_count > 0 {
        if code[0] != 0x00 {
            return Err(format!(
                "Glyph program must start with SVTCA[0] (0x00), found 0x{:02X}.",
                code[0]
            ));
        }
        if code[code.len() - 1] != 0x30 {
            return Err(format!(
                "Glyph program must end with IUP[0] (0x30), found 0x{:02X}.",
                code[code.len() - 1]
            ));
        }
    }

    let mut stack: Vec<Option<i32>> = Vec::with_capacity(16);
    let mut stats = BytecodeStats::default();
    let mut if_depth = 0usize;
    let mut in_fdef = false;
    let mut pc = 0usize;

    while pc < code.len() {
        let op = code[pc];
        pc += 1;
        stats.instruction_count += 1;

        match op {
            0x00 => {} // SVTCA[0]
            0x01 | 0x03 | 0x05 | 0x06..=0x0B | 0x31 => {
                return Err(format!(
                    "Forbidden X-axis TrueType opcode 0x{op:02X} at offset {}.",
                    pc - 1
                ));
            }
            0x10 => {
                let p = pop_one(&mut stack, "SRP0")?;
                check_point(p, point_count, "SRP0")?;
            }
            0x11 => {
                let p = pop_one(&mut stack, "SRP1")?;
                check_point(p, point_count, "SRP1")?;
            }
            0x12 => {
                let p = pop_one(&mut stack, "SRP2")?;
                check_point(p, point_count, "SRP2")?;
            }
            0x18 => {} // RTG
            0x1D => {
                let _ = pop_one(&mut stack, "SCVTCI")?;
            }
            0x2C => {
                if !allow_fdef {
                    return Err("FDEF opcode is only permitted inside fpgm.".to_owned());
                }
                if in_fdef {
                    return Err("Nested FDEF opcode is forbidden.".to_owned());
                }
                let _ = pop_one(&mut stack, "FDEF")?;
                in_fdef = true;
            }
            0x2D => {
                if !in_fdef {
                    return Err("Unmatched ENDF opcode.".to_owned());
                }
                in_fdef = false;
            }
            0x2E | 0x2F => {
                let p = pop_one(&mut stack, "MDAP")?;
                check_point(p, point_count, "MDAP")?;
            }
            0x30 => {
                stats.iup_count += 1;
            }
            0x39 => {
                let p = pop_one(&mut stack, "IP")?;
                check_point(p, point_count, "IP")?;
                stats.ip_count += 1;
            }
            0x3E | 0x3F => {
                let c = pop_one(&mut stack, "MIAP")?;
                let p = pop_one(&mut stack, "MIAP")?;
                check_cvt(c, cvt_len, "MIAP")?;
                check_point(p, point_count, "MIAP")?;
                stats.miap_count += 1;
            }
            0x40 => {
                let n = *code
                    .get(pc)
                    .ok_or_else(|| "Truncated NPUSHB count.".to_owned())?
                    as usize;
                pc += 1;
                if pc + n > code.len() {
                    return Err("Truncated NPUSHB payload.".to_owned());
                }
                for &b in &code[pc..pc + n] {
                    push_one(&mut stack, Some(i32::from(b)), &mut stats.max_stack_depth)?;
                }
                pc += n;
            }
            0x41 => {
                let n = *code
                    .get(pc)
                    .ok_or_else(|| "Truncated NPUSHW count.".to_owned())?
                    as usize;
                pc += 1;
                if pc + n * 2 > code.len() {
                    return Err("Truncated NPUSHW payload.".to_owned());
                }
                for chunk in code[pc..pc + n * 2].as_chunks::<2>().0 {
                    let w = i16::from_be_bytes(*chunk);
                    push_one(&mut stack, Some(i32::from(w)), &mut stats.max_stack_depth)?;
                }
                pc += n * 2;
            }
            0x44 => {
                let _val = pop_one(&mut stack, "WCVTP")?;
                let c = pop_one(&mut stack, "WCVTP")?;
                check_cvt(c, cvt_len, "WCVTP")?;
            }
            0x45 => {
                let c = pop_one(&mut stack, "RCVT")?;
                check_cvt(c, cvt_len, "RCVT")?;
                push_one(&mut stack, None, &mut stats.max_stack_depth)?;
            }
            0x4B => {
                push_one(&mut stack, None, &mut stats.max_stack_depth)?;
            }
            0x50 => {
                let _e2 = pop_one(&mut stack, "LT")?;
                let _e1 = pop_one(&mut stack, "LT")?;
                push_one(&mut stack, None, &mut stats.max_stack_depth)?;
            }
            0x58 => {
                let _cond = pop_one(&mut stack, "IF")?;
                if_depth += 1;
            }
            0x59 => {
                if if_depth == 0 {
                    return Err("Unmatched EIF opcode.".to_owned());
                }
                if_depth -= 1;
            }
            0x85 => {
                let _ = pop_one(&mut stack, "SCANCTRL")?;
            }
            0x8D => {
                let _ = pop_one(&mut stack, "SCANTYPE")?;
            }
            0xB0..=0xB7 => {
                let n = usize::from(op - 0xB0) + 1;
                if pc + n > code.len() {
                    return Err(format!("Truncated PUSHB_{n} payload."));
                }
                for &b in &code[pc..pc + n] {
                    push_one(&mut stack, Some(i32::from(b)), &mut stats.max_stack_depth)?;
                }
                pc += n;
            }
            0xB8..=0xBF => {
                let n = usize::from(op - 0xB8) + 1;
                if pc + n * 2 > code.len() {
                    return Err(format!("Truncated PUSHW_{n} payload."));
                }
                for chunk in code[pc..pc + n * 2].as_chunks::<2>().0 {
                    let w = i16::from_be_bytes(*chunk);
                    push_one(&mut stack, Some(i32::from(w)), &mut stats.max_stack_depth)?;
                }
                pc += n * 2;
            }
            0xE0..=0xFF => {
                let c = pop_one(&mut stack, "MIRP")?;
                let p = pop_one(&mut stack, "MIRP")?;
                check_cvt(c, cvt_len, "MIRP")?;
                check_point(p, point_count, "MIRP")?;
                stats.mirp_count += 1;
            }
            _ => {
                return Err(format!(
                    "Disallowed TrueType opcode 0x{op:02X} at offset {}.",
                    pc - 1
                ));
            }
        }
    }

    if if_depth != 0 {
        return Err(format!("Unclosed IF block (depth={if_depth})."));
    }
    if in_fdef {
        return Err("Unclosed FDEF block.".to_owned());
    }
    if !stack.is_empty() {
        return Err(format!(
            "Non-empty TrueType stack at end of program (depth={}).",
            stack.len()
        ));
    }

    Ok(stats)
}
