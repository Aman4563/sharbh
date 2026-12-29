//! Deterministic RGBA8 pixel comparison and 24-theme swatch sheets (`VER-SURF-66`).

use crate::protocol::DriveError;
use srx_icons::theme::{Rgba8, THEME_COUNT, ThemeId, ThemeSpec, spec_for};
use srx_ui::RgbaFrame;

/// All 24 built-in schema v2 themes (`48` base + CVD states) audited by `srx-drive` (`VER-SURF-66`).
pub const ALL_THEME_IDS: [ThemeId; THEME_COUNT] = ThemeId::ALL;

/// Width in pixels of each swatch column inside a rendered theme sheet.
pub const SWATCH_CELL_WIDTH: u32 = 16;
/// Height in pixels of a rendered theme swatch sheet.
pub const SWATCH_SHEET_HEIGHT: u32 = 16;

/// Owned RGBA8 image buffer used by `srx-drive`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    /// Converts a [`RgbaFrame`] into an [`RgbaImage`].
    pub fn from_frame(frame: RgbaFrame) -> Self {
        Self {
            width: frame.width,
            height: frame.height,
            pixels: frame.pixels,
        }
    }

    /// Returns the total pixel count (`width * height`).
    pub const fn pixel_count(&self) -> usize {
        (self.width as usize).saturating_mul(self.height as usize)
    }
}

/// Threshold settings for deterministic pixel comparison.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelDiffConfig {
    pub channel_tolerance: u8,
    pub max_changed_ratio: f64,
}

impl Default for PixelDiffConfig {
    fn default() -> Self {
        Self {
            channel_tolerance: 0,
            max_changed_ratio: 0.0,
        }
    }
}

/// Maximum image width or height in pixels for pixel comparison (`16,384 px`).
pub const MAX_DIFF_IMAGE_DIM: u32 = 16_384;
/// Maximum RGBA8 buffer size per image (`64 MiB`).
pub const MAX_DIFF_IMAGE_BYTES: usize = 64 * 1024 * 1024;

/// Summary that [`diff_images`] returns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelDiffReport {
    pub total_pixels: usize,
    pub changed_pixels: usize,
    pub changed_ratio: f64,
    pub max_channel_delta: u8,
    pub passed: bool,
}

/// Inclusive bounds box around all changed pixels that [`diff_images_visual`] returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffBoundingBox {
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
}

impl DiffBoundingBox {
    /// Returns the inclusive width in pixels of the bounds box.
    pub const fn width(self) -> u32 {
        if self.max_x < self.min_x {
            0
        } else {
            self.max_x.saturating_sub(self.min_x).saturating_add(1)
        }
    }

    /// Returns the inclusive height in pixels of the bounds box.
    pub const fn height(self) -> u32 {
        if self.max_y < self.min_y {
            0
        } else {
            self.max_y.saturating_sub(self.min_y).saturating_add(1)
        }
    }
}

/// Output of a visual pixel diff: report, optional bounds box, and opaque heatmap (`FF-053`).
#[derive(Debug, Clone, PartialEq)]
pub struct PixelDiffVisual {
    pub report: PixelDiffReport,
    pub bounding_box: Option<DiffBoundingBox>,
    pub heatmap: RgbaImage,
}

fn validate_diff_inputs(
    lhs: &RgbaImage,
    rhs: &RgbaImage,
    cfg: PixelDiffConfig,
) -> Result<(usize, usize), DriveError> {
    if !cfg.max_changed_ratio.is_finite() || !(0.0..=1.0).contains(&cfg.max_changed_ratio) {
        return Err(DriveError::Surface(format!(
            "invalid max_changed_ratio {}: must be finite within 0.0..=1.0",
            cfg.max_changed_ratio
        )));
    }
    if lhs.width != rhs.width || lhs.height != rhs.height {
        return Err(DriveError::DimensionMismatch {
            lhs_w: lhs.width,
            lhs_h: lhs.height,
            rhs_w: rhs.width,
            rhs_h: rhs.height,
        });
    }
    if lhs.width == 0 || lhs.height == 0 {
        return Err(DriveError::Surface(
            "RGBA image dimensions must be non-zero".to_owned(),
        ));
    }
    if lhs.width > MAX_DIFF_IMAGE_DIM || lhs.height > MAX_DIFF_IMAGE_DIM {
        return Err(DriveError::Surface(format!(
            "RGBA image dimension {}x{} exceeds {MAX_DIFF_IMAGE_DIM} px cap",
            lhs.width, lhs.height
        )));
    }
    let total_pixels = (lhs.width as usize)
        .checked_mul(lhs.height as usize)
        .ok_or_else(|| DriveError::Surface("RGBA pixel count overflow".to_owned()))?;
    let expected_bytes = total_pixels
        .checked_mul(4)
        .ok_or_else(|| DriveError::Surface("RGBA byte size overflow".to_owned()))?;
    if expected_bytes > MAX_DIFF_IMAGE_BYTES {
        return Err(DriveError::Surface(format!(
            "RGBA image buffer {expected_bytes} bytes exceeds {MAX_DIFF_IMAGE_BYTES} byte cap"
        )));
    }
    if lhs.pixels.len() != expected_bytes || rhs.pixels.len() != expected_bytes {
        return Err(DriveError::Surface(format!(
            "RGBA buffer has wrong length: expected {expected_bytes} bytes"
        )));
    }
    Ok((total_pixels, expected_bytes))
}

/// Compares two RGBA8 images pixel-by-pixel with per-channel tolerance.
pub fn diff_images(
    lhs: &RgbaImage,
    rhs: &RgbaImage,
    cfg: PixelDiffConfig,
) -> Result<PixelDiffReport, DriveError> {
    let (total_pixels, _expected_bytes) = validate_diff_inputs(lhs, rhs, cfg)?;
    let mut changed_pixels = 0usize;
    let mut max_channel_delta = 0u8;

    let (lhs_chunks, _) = lhs.pixels.as_chunks::<4>();
    let (rhs_chunks, _) = rhs.pixels.as_chunks::<4>();
    for (a, b) in lhs_chunks.iter().zip(rhs_chunks.iter()) {
        let mut pixel_delta = 0u8;
        for ch in 0..4 {
            let d = a[ch].abs_diff(b[ch]);
            if d > pixel_delta {
                pixel_delta = d;
            }
        }
        if pixel_delta > max_channel_delta {
            max_channel_delta = pixel_delta;
        }
        if pixel_delta > cfg.channel_tolerance {
            changed_pixels += 1;
        }
    }

    let changed_ratio = if total_pixels == 0 {
        0.0
    } else {
        (changed_pixels as f64) / (total_pixels as f64)
    };
    Ok(PixelDiffReport {
        total_pixels,
        changed_pixels,
        changed_ratio,
        max_channel_delta,
        passed: changed_ratio <= cfg.max_changed_ratio,
    })
}

/// Compares two RGBA8 images. Emits inclusive bounds and an opaque magenta/grayscale heatmap.
pub fn diff_images_visual(
    lhs: &RgbaImage,
    rhs: &RgbaImage,
    cfg: PixelDiffConfig,
) -> Result<PixelDiffVisual, DriveError> {
    let (total_pixels, expected_bytes) = validate_diff_inputs(lhs, rhs, cfg)?;
    let mut heatmap_pixels = Vec::new();
    heatmap_pixels
        .try_reserve_exact(expected_bytes)
        .map_err(|e| DriveError::Surface(format!("heatmap allocation failed: {e}")))?;

    let width = lhs.width;
    let mut changed_pixels = 0usize;
    let mut max_channel_delta = 0u8;
    let mut bbox: Option<DiffBoundingBox> = None;

    let (lhs_chunks, _) = lhs.pixels.as_chunks::<4>();
    let (rhs_chunks, _) = rhs.pixels.as_chunks::<4>();
    for (idx, (a, b)) in lhs_chunks.iter().zip(rhs_chunks.iter()).enumerate() {
        let mut pixel_delta = 0u8;
        for ch in 0..4 {
            let d = a[ch].abs_diff(b[ch]);
            if d > pixel_delta {
                pixel_delta = d;
            }
        }
        if pixel_delta > max_channel_delta {
            max_channel_delta = pixel_delta;
        }
        if pixel_delta > cfg.channel_tolerance {
            changed_pixels += 1;
            let x = (idx % (width as usize)) as u32;
            let y = (idx / (width as usize)) as u32;
            bbox = Some(match bbox {
                None => DiffBoundingBox {
                    min_x: x,
                    min_y: y,
                    max_x: x,
                    max_y: y,
                },
                Some(cur) => DiffBoundingBox {
                    min_x: cur.min_x.min(x),
                    min_y: cur.min_y.min(y),
                    max_x: cur.max_x.max(x),
                    max_y: cur.max_y.max(y),
                },
            });
            heatmap_pixels.extend_from_slice(&[255, 0, 128, 255]);
        } else {
            let luma =
                ((u16::from(a[0]) * 77 + u16::from(a[1]) * 150 + u16::from(a[2]) * 29) >> 8) as u8;
            let dim = luma / 3;
            heatmap_pixels.extend_from_slice(&[dim, dim, dim, 255]);
        }
    }

    let changed_ratio = if total_pixels == 0 {
        0.0
    } else {
        (changed_pixels as f64) / (total_pixels as f64)
    };
    let report = PixelDiffReport {
        total_pixels,
        changed_pixels,
        changed_ratio,
        max_channel_delta,
        passed: changed_ratio <= cfg.max_changed_ratio,
    };
    Ok(PixelDiffVisual {
        report,
        bounding_box: bbox,
        heatmap: RgbaImage {
            width: lhs.width,
            height: lhs.height,
            pixels: heatmap_pixels,
        },
    })
}

/// Renders a deterministic 7-band RGBA8 swatch sheet for one [`ThemeSpec`].
pub fn render_swatch_sheet(spec: &ThemeSpec) -> RgbaImage {
    let chrome = spec.chrome();
    let swatches = [
        chrome.bg_canvas,
        chrome.bg_recessed,
        chrome.bg_elevated,
        chrome.accent_primary,
        chrome.status_pass,
        chrome.status_warn,
        chrome.status_fail,
    ];
    let width = (swatches.len() as u32) * SWATCH_CELL_WIDTH;
    let height = SWATCH_SHEET_HEIGHT;
    let mut pixels = vec![0u8; (width as usize) * (height as usize) * 4];

    for y in 0..height {
        for x in 0..width {
            let band = ((x / SWATCH_CELL_WIDTH) as usize).min(swatches.len() - 1);
            let color = swatches[band];
            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
            pixels[idx] = color.r;
            pixels[idx + 1] = color.g;
            pixels[idx + 2] = color.b;
            pixels[idx + 3] = color.a;
        }
    }

    RgbaImage {
        width,
        height,
        pixels,
    }
}

/// The four canonical workbench themes audited in the `2×2` contact sheet.
pub const WORKBENCH_CONTACT_SHEET_THEMES: [ThemeId; 4] = [
    ThemeId::SharbhDark,
    ThemeId::SharbhLight,
    ThemeId::ShunyaDark,
    ThemeId::HcDark,
];

/// Per-theme contrast and OLED floor audit result inside [`WorkbenchContactSheetReport`].
#[derive(Debug, Clone, PartialEq)]
pub struct WorkbenchThemeAudit {
    pub theme: ThemeId,
    pub fg_on_canvas_contrast: f64,
    pub bg_canvas_rgb: [u8; 3],
    pub min_contrast_passed: bool,
    pub oled_black_floor_ok: bool,
}

/// Composite `2×2` contact sheet and audit report across the four workbench themes.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkbenchContactSheetReport {
    pub cvd_safe: bool,
    pub sheet: RgbaImage,
    pub blake3_hex: String,
    pub themes: Vec<WorkbenchThemeAudit>,
    pub pairwise_distinct: bool,
    pub chrome_1x_height_px: f32,
    pub chrome_2x_height_px: f32,
    pub passed: bool,
}

fn srgb_channel_linear(ch: u8) -> f64 {
    let c = (ch as f64) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(color: Rgba8) -> f64 {
    0.2126 * srgb_channel_linear(color.r)
        + 0.7152 * srgb_channel_linear(color.g)
        + 0.0722 * srgb_channel_linear(color.b)
}

fn wcag_contrast_ratio(fg: Rgba8, bg: Rgba8) -> f64 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Renders a deterministic `2×2` contact sheet across [`WORKBENCH_CONTACT_SHEET_THEMES`]
/// and audits WCAG contrast, OLED black floor, pairwise distinctness, and `1x`/`2x` chrome scale.
pub fn render_workbench_contact_sheet(cvd_safe: bool) -> WorkbenchContactSheetReport {
    let mut tiles = Vec::with_capacity(WORKBENCH_CONTACT_SHEET_THEMES.len());
    let mut themes = Vec::with_capacity(WORKBENCH_CONTACT_SHEET_THEMES.len());

    for theme in WORKBENCH_CONTACT_SHEET_THEMES {
        let spec = spec_for(theme, cvd_safe);
        let chrome = spec.chrome();
        let contrast = wcag_contrast_ratio(chrome.fg_primary, chrome.bg_canvas);
        let bg_rgb = [chrome.bg_canvas.r, chrome.bg_canvas.g, chrome.bg_canvas.b];
        let min_req = if theme == ThemeId::HcDark { 7.0 } else { 4.5 };
        let oled_ok = theme != ThemeId::ShunyaDark || bg_rgb == [0, 0, 0];
        themes.push(WorkbenchThemeAudit {
            theme,
            fg_on_canvas_contrast: contrast,
            bg_canvas_rgb: bg_rgb,
            min_contrast_passed: contrast >= min_req,
            oled_black_floor_ok: oled_ok,
        });
        tiles.push(render_swatch_sheet(spec));
    }

    let mut pairwise_distinct = true;
    for i in 0..tiles.len() {
        for j in (i + 1)..tiles.len() {
            let distinct = diff_images(&tiles[i], &tiles[j], PixelDiffConfig::default())
                .is_ok_and(|r| r.changed_pixels > 0);
            if !distinct {
                pairwise_distinct = false;
            }
        }
    }

    let tile_w = tiles[0].width;
    let tile_h = tiles[0].height;
    let out_w = tile_w.saturating_mul(2);
    let out_h = tile_h.saturating_mul(2);
    let mut pixels = vec![0u8; (out_w as usize) * (out_h as usize) * 4];

    for (slot, tile) in tiles.iter().enumerate() {
        let col = (slot % 2) as u32;
        let row = (slot / 2) as u32;
        let dst_x0 = col.saturating_mul(tile_w) as usize;
        let dst_y0 = row.saturating_mul(tile_h) as usize;
        for y in 0..(tile_h as usize) {
            let src_start = y * (tile_w as usize) * 4;
            let src_end = src_start + (tile_w as usize) * 4;
            let dst_start = ((dst_y0 + y) * (out_w as usize) + dst_x0) * 4;
            let dst_end = dst_start + (tile_w as usize) * 4;
            if let (Some(src), Some(dst)) = (
                tile.pixels.get(src_start..src_end),
                pixels.get_mut(dst_start..dst_end),
            ) {
                dst.copy_from_slice(src);
            }
        }
    }

    let blake3_hex = blake3::hash(&pixels).to_hex().to_string();
    let sheet = RgbaImage {
        width: out_w,
        height: out_h,
        pixels,
    };

    let base_input = srx_kit::ChromeLayoutInput {
        viewport_width_px: 1360.0,
        rail_width_px: 248.0,
        fixed_right_chrome_px: srx_kit::APPROVAL_BEACON_SLOT_PX + 420.0,
        dynamic_type_scale: 1.0,
        is_macos: true,
        is_fullscreen: false,
        main_stage_is_split: false,
        tab_count: 3,
        orientation: srx_kit::TabStripOrientation::Horizontal,
        visibility: srx_kit::TabStripVisibility::Pinned,
    };
    let chrome_1x_height_px = srx_kit::ChromeLayoutSolver::solve(base_input).top_bar_height_px;
    let chrome_2x_height_px = srx_kit::ChromeLayoutSolver::solve(srx_kit::ChromeLayoutInput {
        dynamic_type_scale: 2.0,
        ..base_input
    })
    .top_bar_height_px;

    let passed = pairwise_distinct
        && themes
            .iter()
            .all(|t| t.min_contrast_passed && t.oled_black_floor_ok)
        && (chrome_1x_height_px - 40.0).abs() < 0.5
        && (chrome_2x_height_px - 80.0).abs() < 0.5;

    WorkbenchContactSheetReport {
        cvd_safe,
        sheet,
        blake3_hex,
        themes,
        pairwise_distinct,
        chrome_1x_height_px,
        chrome_2x_height_px,
        passed,
    }
}
