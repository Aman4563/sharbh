//! Pure-Rust Sharbh Trika Foundry brand asset derivation and manifest verification.

use flate2::Compression;
use flate2::write::ZlibEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::imageops::{FilterType, crop_imm, resize};
use image::{ColorType, ImageEncoder, Rgb, RgbImage};
use std::f32::consts::PI;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

pub const SCHEMA_VERSION: u32 = 1;
pub const MASTER_REL_PATH: &str = "brand/assets/foundry-hero.jpg";
pub const MANIFEST_REL_PATH: &str = "brand/manifest.yaml";
pub const SOCIAL_PREVIEW_MAX_BYTES: u64 = 900_000;
pub const FAVICON_HARD_CAP: u64 = 32_768;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PillarKind {
    Sharbh,
    Prangri,
    Shulni,
    Mandrh,
    Tantrh,
}

impl PillarKind {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "sharbh" => Ok(Self::Sharbh),
            "prangri" => Ok(Self::Prangri),
            "shulni" => Ok(Self::Shulni),
            "mandrh" => Ok(Self::Mandrh),
            "tantrh" => Ok(Self::Tantrh),
            other => Err(format!(
                "Unknown pillar '{other}'. Use sharbh, prangri, shulni, mandrh, or tantrh."
            )),
        }
    }

    pub fn spec(self) -> PillarSpec {
        match self {
            Self::Sharbh => PillarSpec {
                slug: "sharbh",
                canvas: (16, 4, 8),
                rim: (56, 189, 248),
                has_trinity_header: true,
            },
            Self::Prangri => PillarSpec {
                slug: "prangri",
                canvas: (5, 25, 37),
                rim: (56, 189, 248),
                has_trinity_header: false,
            },
            Self::Shulni => PillarSpec {
                slug: "shulni",
                canvas: (5, 19, 13),
                rim: (52, 211, 153),
                has_trinity_header: false,
            },
            Self::Mandrh => PillarSpec {
                slug: "mandrh",
                canvas: (24, 16, 33),
                rim: (244, 114, 182),
                has_trinity_header: false,
            },
            Self::Tantrh => PillarSpec {
                slug: "tantrh",
                canvas: (11, 12, 16),
                rim: (212, 175, 55),
                has_trinity_header: false,
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PillarSpec {
    pub slug: &'static str,
    pub canvas: (u8, u8, u8),
    pub rim: (u8, u8, u8),
    pub has_trinity_header: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetRecord {
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrandManifest {
    pub schema_version: u32,
    pub pillar: String,
    pub master_file: String,
    pub master_sha256: String,
    pub assets: Vec<AssetRecord>,
}

/// Pure std-only FIPS 180-4 SHA-256 returning lowercase hex.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0_u32; 64];
    for chunk in padded.as_chunks::<64>().0 {
        for (i, slot) in w.iter_mut().take(16).enumerate() {
            let base = i * 4;
            *slot = u32::from_be_bytes([
                chunk[base],
                chunk[base + 1],
                chunk[base + 2],
                chunk[base + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

pub fn expected_assets(spec: PillarSpec) -> Vec<(&'static str, u32, u32)> {
    let mut list = vec![
        ("brand/assets/foundry-hero.jpg", 1344, 756),
        ("brand/assets/icon.jpg", 512, 512),
        ("brand/assets/favicon-32x32.png", 32, 32),
        ("brand/assets/apple-touch-icon.png", 180, 180),
        ("brand/assets/favicon.ico", 32, 32),
        ("brand/assets/social-preview.png", 1280, 640),
        ("brand/social/avatar-mark-512.png", 512, 512),
        ("brand/social/x-header-foundry.jpg", 1500, 500),
        ("brand/social/linkedin-banner-foundry.jpg", 1584, 396),
        ("brand/social/youtube-banner-foundry.jpg", 2560, 1440),
        ("brand/social/og-foundry-1200x630.jpg", 1200, 630),
    ];
    if spec.has_trinity_header {
        list.push(("brand/social/x-header-trinity-lockup.jpg", 1500, 500));
    }
    list
}

pub fn expected_asset_specs(spec: PillarSpec) -> Vec<(String, u32, u32)> {
    let mut list: Vec<(String, u32, u32)> = expected_assets(spec)
        .into_iter()
        .map(|(p, w, h)| (p.to_owned(), w, h))
        .collect();
    list.push((
        format!(
            "brand/wallpapers/desktop-{}-foundry-2560x1440.jpg",
            spec.slug
        ),
        2560,
        1440,
    ));
    list.push((
        format!(
            "brand/wallpapers/ultrawide-{}-foundry-3440x1440.jpg",
            spec.slug
        ),
        3440,
        1440,
    ));
    list.push((
        format!(
            "brand/wallpapers/mobile-{}-foundry-1290x2796.jpg",
            spec.slug
        ),
        1290,
        2796,
    ));
    list
}

pub fn crop_cover(src: &RgbImage, dst_w: u32, dst_h: u32) -> RgbImage {
    let (sw, sh) = src.dimensions();
    let src_ratio = sw as f64 / sh.max(1) as f64;
    let dst_ratio = dst_w as f64 / dst_h.max(1) as f64;
    let (scale_w, scale_h) = if src_ratio > dst_ratio {
        let new_h = dst_h;
        let new_w = ((sw as f64 * dst_h as f64) / sh.max(1) as f64)
            .round()
            .max(dst_w as f64) as u32;
        (new_w, new_h)
    } else {
        let new_w = dst_w;
        let new_h = ((sh as f64 * dst_w as f64) / sw.max(1) as f64)
            .round()
            .max(dst_h as f64) as u32;
        (new_w, new_h)
    };
    let scaled = resize(src, scale_w, scale_h, FilterType::Lanczos3);
    crop_imm(
        &scaled,
        (scale_w - dst_w) / 2,
        (scale_h - dst_h) / 2,
        dst_w,
        dst_h,
    )
    .to_image()
}

pub fn build_framed_icon_512(src: &RgbImage, base: (u8, u8, u8)) -> RgbImage {
    let (sw, sh) = src.dimensions();
    let band_x = sw.min(16);
    let band_y = sh.min(16);
    let mut br = 0_u64;
    let mut bg = 0_u64;
    let mut bb = 0_u64;
    let mut count = 0_u64;
    for y in (0..band_y).chain(sh.saturating_sub(band_y)..sh) {
        for x in (0..band_x).chain(sw.saturating_sub(band_x)..sw) {
            let p = src.get_pixel(x, y);
            br += u64::from(p[0]);
            bg += u64::from(p[1]);
            bb += u64::from(p[2]);
            count += 1;
        }
    }
    let denom = count.max(1);
    let ref_r = (br / denom) as i32;
    let ref_g = (bg / denom) as i32;
    let ref_b = (bb / denom) as i32;

    let mut min_x = sw;
    let mut min_y = sh;
    let mut max_x = 0_u32;
    let mut max_y = 0_u32;
    let mut found = false;
    for y in 0..sh {
        for x in 0..sw {
            let p = src.get_pixel(x, y);
            let dist = (i32::from(p[0]) - ref_r)
                .abs()
                .max((i32::from(p[1]) - ref_g).abs())
                .max((i32::from(p[2]) - ref_b).abs());
            if dist > 36 {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if !found {
        return crop_cover(src, 512, 512);
    }

    let bw = max_x.saturating_sub(min_x).max(1);
    let bh = max_y.saturating_sub(min_y).max(1);
    let cx = min_x + bw / 2;
    let cy = min_y + bh / 2;
    let side = ((bw.max(bh) as f32) * 1.14).ceil().max(1.0) as u32;
    let half = (side / 2) as i32;
    let mut square = RgbImage::from_pixel(side, side, Rgb([ref_r as u8, ref_g as u8, ref_b as u8]));
    let sx0 = cx as i32 - half;
    let sy0 = cy as i32 - half;
    for y in 0..side {
        let sy = sy0 + y as i32;
        if sy < 0 || sy >= sh as i32 {
            continue;
        }
        for x in 0..side {
            let sx = sx0 + x as i32;
            if sx < 0 || sx >= sw as i32 {
                continue;
            }
            let p = src.get_pixel(sx as u32, sy as u32);
            let dx = ((x as f32 + 0.5) / side as f32 - 0.5).abs() * 2.0;
            let dy = ((y as f32 + 0.5) / side as f32 - 0.5).abs() * 2.0;
            let edge = dx.max(dy);
            let t = ((edge - 0.72) / 0.28).clamp(0.0, 1.0);
            let inv = 1.0 - t;
            square.put_pixel(
                x,
                y,
                Rgb([
                    (f32::from(p[0]) * inv + f32::from(base.0) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f32::from(p[1]) * inv + f32::from(base.1) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f32::from(p[2]) * inv + f32::from(base.2) * t)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
    resize(&square, 512, 512, FilterType::Lanczos3)
}

pub fn composite_squircle_icon(
    canvas: &mut RgbImage,
    icon_512: &RgbImage,
    ox: u32,
    oy: u32,
    size: u32,
    radius: f32,
    rim: (u8, u8, u8),
) {
    let tile = resize(icon_512, size, size, FilterType::Lanczos3);
    let half = size as f32 / 2.0;
    let inner = half - radius;
    for y in 0..size {
        for x in 0..size {
            let dx = ((x as f32 + 0.5) - half).abs() - inner;
            let dy = ((y as f32 + 0.5) - half).abs() - inner;
            let outside =
                (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - radius;
            if outside > 1.0 {
                continue;
            }
            let edge_alpha = (0.5 - outside).clamp(0.0, 1.0);
            let p = tile.get_pixel(x, y);
            let rim_factor = if outside > -1.5 && outside <= 0.6 {
                0.85
            } else {
                0.0
            };
            let r_src = f32::from(p[0]) * (1.0 - rim_factor) + f32::from(rim.0) * rim_factor;
            let g_src = f32::from(p[1]) * (1.0 - rim_factor) + f32::from(rim.1) * rim_factor;
            let b_src = f32::from(p[2]) * (1.0 - rim_factor) + f32::from(rim.2) * rim_factor;
            let dst = canvas.get_pixel(ox + x, oy + y);
            let inv = 1.0 - edge_alpha;
            canvas.put_pixel(
                ox + x,
                oy + y,
                Rgb([
                    (r_src * edge_alpha + f32::from(dst[0]) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (g_src * edge_alpha + f32::from(dst[1]) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (b_src * edge_alpha + f32::from(dst[2]) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
}

pub fn build_ultrawide(desktop_2560: &RgbImage, base: (u8, u8, u8)) -> RgbImage {
    let mut canvas = RgbImage::from_pixel(3440, 1440, Rgb([base.0, base.1, base.2]));
    let ox = (3440_u32.saturating_sub(desktop_2560.width())) / 2;
    let fade_w = 220.0_f32;
    let dw = desktop_2560.width();
    for y in 0..desktop_2560.height().min(1440) {
        for x in 0..dw {
            let edge_dist = (x as f32).min((dw - 1 - x) as f32);
            let alpha = if edge_dist >= fade_w {
                1.0
            } else {
                0.5 * (1.0 - (edge_dist / fade_w * PI).cos())
            };
            let inv = 1.0 - alpha;
            let p = desktop_2560.get_pixel(x, y);
            canvas.put_pixel(
                ox + x,
                y,
                Rgb([
                    (f32::from(p[0]) * alpha + f32::from(base.0) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f32::from(p[1]) * alpha + f32::from(base.1) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f32::from(p[2]) * alpha + f32::from(base.2) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
    canvas
}

pub fn build_mobile(src: &RgbImage, base: (u8, u8, u8)) -> RgbImage {
    let mut canvas = RgbImage::from_pixel(1290, 2796, Rgb([base.0, base.1, base.2]));
    let art = crop_cover(src, 1290, 726);
    let oy = 1180_u32;
    let fade_h = 180.0_f32;
    for y in 0..726_u32 {
        let edge_dist = (y as f32).min((725 - y) as f32);
        let alpha = if edge_dist >= fade_h {
            1.0
        } else {
            0.5 * (1.0 - (edge_dist / fade_h * PI).cos())
        };
        let inv = 1.0 - alpha;
        for x in 0..1290_u32 {
            let p = art.get_pixel(x, y);
            canvas.put_pixel(
                x,
                oy + y,
                Rgb([
                    (f32::from(p[0]) * alpha + f32::from(base.0) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f32::from(p[1]) * alpha + f32::from(base.1) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    (f32::from(p[2]) * alpha + f32::from(base.2) * inv)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                ]),
            );
        }
    }
    canvas
}

fn save_jpeg(img: &RgbImage, dst: &Path, quality: u8) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create directory {}: {e}", parent.display()))?;
    }
    let file = File::create(dst).map_err(|e| format!("Cannot create {}: {e}", dst.display()))?;
    let mut writer = BufWriter::new(file);
    let mut enc = JpegEncoder::new_with_quality(&mut writer, quality);
    enc.encode_image(img)
        .map_err(|e| format!("Cannot encode {}: {e}", dst.display()))
}

fn save_best_png(img: &RgbImage, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create directory {}: {e}", parent.display()))?;
    }
    let file = File::create(dst).map_err(|e| format!("Cannot create {}: {e}", dst.display()))?;
    let writer = BufWriter::new(file);
    let enc = PngEncoder::new_with_quality(writer, CompressionType::Best, PngFilterType::Adaptive);
    enc.write_image(
        img.as_raw(),
        img.width(),
        img.height(),
        ColorType::Rgb8.into(),
    )
    .map_err(|e| format!("Cannot encode {}: {e}", dst.display()))
}

fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn push_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) -> Result<(), String> {
    let len = u32::try_from(data.len()).map_err(|_| "PNG chunk exceeds u32::MAX.".to_owned())?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc_buf = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(chunk_type);
    crc_buf.extend_from_slice(data);
    out.extend_from_slice(&crc32_ieee(&crc_buf).to_be_bytes());
    Ok(())
}

fn encode_rgb8_png_bytes(img: &RgbImage) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let enc =
        PngEncoder::new_with_quality(&mut out, CompressionType::Best, PngFilterType::Adaptive);
    enc.write_image(
        img.as_raw(),
        img.width(),
        img.height(),
        ColorType::Rgb8.into(),
    )
    .map_err(|e| format!("Cannot encode RGB8 PNG: {e}"))?;
    Ok(out)
}

fn median_cut_palette(img: &RgbImage, max_colors: usize) -> Vec<[u8; 3]> {
    let mut boxes: Vec<Vec<[u8; 3]>> = vec![img.pixels().map(|p| p.0).collect()];
    while boxes.len() < max_colors {
        let mut best_idx = None;
        let mut best_range = 0_u8;
        let mut best_ch = 0_usize;
        for (i, b) in boxes.iter().enumerate() {
            if b.len() < 2 {
                continue;
            }
            for ch in 0..3 {
                let mut lo = 255_u8;
                let mut hi = 0_u8;
                for px in b {
                    lo = lo.min(px[ch]);
                    hi = hi.max(px[ch]);
                }
                let span = hi.saturating_sub(lo);
                if span > best_range {
                    best_range = span;
                    best_idx = Some(i);
                    best_ch = ch;
                }
            }
        }
        let Some(idx) = best_idx else {
            break;
        };
        if best_range == 0 {
            break;
        }
        let mut chosen = boxes.swap_remove(idx);
        chosen.sort_unstable_by_key(|px| px[best_ch]);
        let mid = chosen.len() / 2;
        let right = chosen.split_off(mid);
        boxes.push(chosen);
        boxes.push(right);
    }
    boxes
        .into_iter()
        .filter(|b| !b.is_empty())
        .map(|b| {
            let mut sr = 0_u64;
            let mut sg = 0_u64;
            let mut sb = 0_u64;
            for px in &b {
                sr += u64::from(px[0]);
                sg += u64::from(px[1]);
                sb += u64::from(px[2]);
            }
            let n = b.len() as u64;
            [(sr / n) as u8, (sg / n) as u8, (sb / n) as u8]
        })
        .collect()
}

fn nearest_palette_index(px: [u8; 3], palette: &[[u8; 3]]) -> u8 {
    let mut best_idx = 0_usize;
    let mut best_dist = u32::MAX;
    for (i, c) in palette.iter().enumerate() {
        let dr = i32::from(px[0]) - i32::from(c[0]);
        let dg = i32::from(px[1]) - i32::from(c[1]);
        let db = i32::from(px[2]) - i32::from(c[2]);
        let dist = (dr * dr + dg * dg + db * db) as u32;
        if dist < best_dist {
            best_dist = dist;
            best_idx = i;
            if dist == 0 {
                break;
            }
        }
    }
    best_idx as u8
}

fn encode_indexed_png_bytes(img: &RgbImage, max_colors: usize) -> Result<Vec<u8>, String> {
    let (w, h) = img.dimensions();
    let palette = median_cut_palette(img, max_colors);
    let mut plte = Vec::with_capacity(palette.len() * 3);
    for c in &palette {
        plte.extend_from_slice(c);
    }
    let mut raw_scanlines = Vec::with_capacity((w as usize + 1) * h as usize);
    for y in 0..h {
        raw_scanlines.push(0_u8); // filter None
        for x in 0..w {
            let idx = nearest_palette_index(img.get_pixel(x, y).0, &palette);
            raw_scanlines.push(idx);
        }
    }
    let mut zenc = ZlibEncoder::new(Vec::new(), Compression::best());
    zenc.write_all(&raw_scanlines)
        .map_err(|e| format!("Cannot deflate indexed PNG: {e}"))?;
    let idat = zenc
        .finish()
        .map_err(|e| format!("Cannot finish indexed PNG deflate: {e}"))?;

    let mut out = Vec::with_capacity(64 + plte.len() + idat.len());
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 3, 0, 0, 0]); // 8-bit indexed color
    push_png_chunk(&mut out, b"IHDR", &ihdr)?;
    push_png_chunk(&mut out, b"PLTE", &plte)?;
    push_png_chunk(&mut out, b"IDAT", &idat)?;
    push_png_chunk(&mut out, b"IEND", &[])?;
    Ok(out)
}

pub fn encode_favicon_png_capped(img: &RgbImage, max_bytes: u64) -> Result<Vec<u8>, String> {
    let rgb = encode_rgb8_png_bytes(img)?;
    if rgb.len() as u64 <= max_bytes {
        return Ok(rgb);
    }
    let indexed = encode_indexed_png_bytes(img, 256)?;
    if indexed.len() as u64 <= max_bytes {
        return Ok(indexed);
    }
    Err(format!(
        "Derived {}x{} favicon PNG ({} B) exceeds cap {max_bytes} B.",
        img.width(),
        img.height(),
        indexed.len()
    ))
}

pub fn wrap_png_as_ico(png_32: &[u8]) -> Result<Vec<u8>, String> {
    let png_len =
        u32::try_from(png_32.len()).map_err(|_| "favicon PNG exceeds u32::MAX.".to_owned())?;
    let mut ico = Vec::with_capacity(22 + png_32.len());
    ico.extend_from_slice(&[
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 32, 32, 0x00, 0x00, 0x01, 0x00, 0x20, 0x00,
    ]);
    ico.extend_from_slice(&png_len.to_le_bytes());
    ico.extend_from_slice(&22_u32.to_le_bytes());
    ico.extend_from_slice(png_32);
    Ok(ico)
}

fn save_bytes(bytes: &[u8], dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create directory {}: {e}", parent.display()))?;
    }
    fs::write(dst, bytes).map_err(|e| format!("Cannot write {}: {e}", dst.display()))
}

fn inspect_asset(repo_root: &Path, rel_path: &str) -> Result<AssetRecord, String> {
    let full = repo_root.join(rel_path);
    let bytes = fs::read(&full)
        .map_err(|e| format!("Cannot read {rel_path}: {e}. Run 'cargo xtask brand sync'."))?;
    let (width, height) = if rel_path.ends_with(".ico") {
        if bytes.len() < 30
            || bytes[..6] != [0x00, 0x00, 0x01, 0x00, 0x01, 0x00]
            || bytes[22..30] != [137, 80, 78, 71, 13, 10, 26, 10]
        {
            return Err(format!("Invalid ICO-wrapped PNG header in {rel_path}."));
        }
        let w = if bytes[6] == 0 {
            256_u32
        } else {
            u32::from(bytes[6])
        };
        let h = if bytes[7] == 0 {
            256_u32
        } else {
            u32::from(bytes[7])
        };
        (w, h)
    } else {
        image::image_dimensions(&full)
            .map_err(|e| format!("Cannot read image dimensions of {rel_path}: {e}"))?
    };
    let sha256 = sha256_hex(&bytes);
    Ok(AssetRecord {
        path: rel_path.to_owned(),
        width,
        height,
        bytes: bytes.len() as u64,
        sha256,
    })
}

pub fn render_manifest_yaml(manifest: &BrandManifest) -> String {
    let mut out = String::new();
    out.push_str("# Generated by 'cargo xtask brand sync'. Do not edit by hand.\n");
    out.push_str(&format!("schema_version: {}\n", manifest.schema_version));
    out.push_str(&format!("pillar: {}\n", manifest.pillar));
    out.push_str(&format!("master_file: {}\n", manifest.master_file));
    out.push_str(&format!("master_sha256: {}\n", manifest.master_sha256));
    out.push_str("assets:\n");
    for a in &manifest.assets {
        out.push_str(&format!("  - path: {}\n", a.path));
        out.push_str(&format!("    width: {}\n", a.width));
        out.push_str(&format!("    height: {}\n", a.height));
        out.push_str(&format!("    bytes: {}\n", a.bytes));
        out.push_str(&format!("    sha256: {}\n", a.sha256));
    }
    out
}

#[derive(Default)]
struct PartialAsset {
    path: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    bytes: Option<u64>,
    sha256: Option<String>,
}

pub fn parse_manifest_yaml(text: &str) -> Result<BrandManifest, String> {
    let mut schema_version: Option<u32> = None;
    let mut pillar: Option<String> = None;
    let mut master_file: Option<String> = None;
    let mut master_sha256: Option<String> = None;
    let mut assets: Vec<AssetRecord> = Vec::new();
    let mut current: Option<PartialAsset> = None;

    let flush =
        |cur: &mut Option<PartialAsset>, out: &mut Vec<AssetRecord>| -> Result<(), String> {
            if let Some(item) = cur.take() {
                out.push(AssetRecord {
                    path: item
                        .path
                        .ok_or_else(|| "Manifest asset entry missing 'path'.".to_owned())?,
                    width: item
                        .width
                        .ok_or_else(|| "Manifest asset entry missing 'width'.".to_owned())?,
                    height: item
                        .height
                        .ok_or_else(|| "Manifest asset entry missing 'height'.".to_owned())?,
                    bytes: item
                        .bytes
                        .ok_or_else(|| "Manifest asset entry missing 'bytes'.".to_owned())?,
                    sha256: item
                        .sha256
                        .ok_or_else(|| "Manifest asset entry missing 'sha256'.".to_owned())?,
                });
            }
            Ok(())
        };

    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed == "assets:" {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- path:") {
            flush(&mut current, &mut assets)?;
            current = Some(PartialAsset {
                path: Some(rest.trim().to_owned()),
                ..PartialAsset::default()
            });
            continue;
        }
        if raw_line.starts_with("    ") {
            let slot = current
                .as_mut()
                .ok_or_else(|| format!("Unexpected indented line in manifest: {trimmed}"))?;
            if let Some(v) = trimmed.strip_prefix("width:") {
                slot.width = Some(
                    v.trim()
                        .parse::<u32>()
                        .map_err(|e| format!("Invalid width '{v}': {e}"))?,
                );
            } else if let Some(v) = trimmed.strip_prefix("height:") {
                slot.height = Some(
                    v.trim()
                        .parse::<u32>()
                        .map_err(|e| format!("Invalid height '{v}': {e}"))?,
                );
            } else if let Some(v) = trimmed.strip_prefix("bytes:") {
                slot.bytes = Some(
                    v.trim()
                        .parse::<u64>()
                        .map_err(|e| format!("Invalid bytes '{v}': {e}"))?,
                );
            } else if let Some(v) = trimmed.strip_prefix("sha256:") {
                slot.sha256 = Some(v.trim().to_owned());
            } else {
                return Err(format!("Unknown asset field in manifest: {trimmed}"));
            }
            continue;
        }
        if let Some(v) = trimmed.strip_prefix("schema_version:") {
            schema_version = Some(
                v.trim()
                    .parse::<u32>()
                    .map_err(|e| format!("Invalid schema_version '{v}': {e}"))?,
            );
        } else if let Some(v) = trimmed.strip_prefix("pillar:") {
            pillar = Some(v.trim().to_owned());
        } else if let Some(v) = trimmed.strip_prefix("master_file:") {
            master_file = Some(v.trim().to_owned());
        } else if let Some(v) = trimmed.strip_prefix("master_sha256:") {
            master_sha256 = Some(v.trim().to_owned());
        } else {
            return Err(format!("Unknown line in brand/manifest.yaml: {trimmed}"));
        }
    }
    flush(&mut current, &mut assets)?;

    Ok(BrandManifest {
        schema_version: schema_version
            .ok_or_else(|| "Manifest missing 'schema_version'.".to_owned())?,
        pillar: pillar.ok_or_else(|| "Manifest missing 'pillar'.".to_owned())?,
        master_file: master_file.ok_or_else(|| "Manifest missing 'master_file'.".to_owned())?,
        master_sha256: master_sha256
            .ok_or_else(|| "Manifest missing 'master_sha256'.".to_owned())?,
        assets,
    })
}

pub fn sync_brand(
    repo_root: &Path,
    pillar: PillarKind,
    master_override: Option<&Path>,
    skip_social_card: bool,
) -> Result<BrandManifest, String> {
    let spec = pillar.spec();
    let master_dst = repo_root.join(MASTER_REL_PATH);
    let src_path = master_override.unwrap_or(&master_dst);
    let src = image::open(src_path)
        .map_err(|e| format!("Cannot open master image {}: {e}", src_path.display()))?
        .to_rgb8();

    if master_override.is_some() {
        let foundry = crop_cover(&src, 1344, 756);
        save_jpeg(&foundry, &master_dst, 86)?;
    }

    let icon_512 = build_framed_icon_512(&src, spec.canvas);
    save_jpeg(&icon_512, &repo_root.join("brand/assets/icon.jpg"), 88)?;

    let fav_32_img = resize(&icon_512, 32, 32, FilterType::Lanczos3);
    let fav_32_png = encode_favicon_png_capped(&fav_32_img, FAVICON_HARD_CAP)?;
    let fav_ico = wrap_png_as_ico(&fav_32_png)?;
    if fav_ico.len() as u64 > FAVICON_HARD_CAP {
        return Err(format!(
            "Derived favicon.ico ({} B) exceeds cap {FAVICON_HARD_CAP} B.",
            fav_ico.len()
        ));
    }
    let touch_180_img = resize(&icon_512, 180, 180, FilterType::Lanczos3);
    let touch_180_png = encode_favicon_png_capped(&touch_180_img, FAVICON_HARD_CAP)?;
    save_bytes(
        &fav_32_png,
        &repo_root.join("brand/assets/favicon-32x32.png"),
    )?;
    save_bytes(&fav_ico, &repo_root.join("brand/assets/favicon.ico"))?;
    save_bytes(
        &touch_180_png,
        &repo_root.join("brand/assets/apple-touch-icon.png"),
    )?;

    let mut avatar =
        RgbImage::from_pixel(512, 512, Rgb([spec.canvas.0, spec.canvas.1, spec.canvas.2]));
    composite_squircle_icon(&mut avatar, &icon_512, 24, 24, 464, 108.0, spec.rim);
    save_best_png(&avatar, &repo_root.join("brand/social/avatar-mark-512.png"))?;

    let desktop = crop_cover(&src, 2560, 1440);
    save_jpeg(
        &desktop,
        &repo_root.join(format!(
            "brand/wallpapers/desktop-{}-foundry-2560x1440.jpg",
            spec.slug
        )),
        86,
    )?;
    save_jpeg(
        &build_ultrawide(&desktop, spec.canvas),
        &repo_root.join(format!(
            "brand/wallpapers/ultrawide-{}-foundry-3440x1440.jpg",
            spec.slug
        )),
        86,
    )?;
    save_jpeg(
        &build_mobile(&src, spec.canvas),
        &repo_root.join(format!(
            "brand/wallpapers/mobile-{}-foundry-1290x2796.jpg",
            spec.slug
        )),
        86,
    )?;

    let mut records = Vec::new();
    for (rel_path, exp_w, exp_h) in expected_asset_specs(spec) {
        if skip_social_card && rel_path == "brand/assets/social-preview.png" {
            continue;
        }
        let rec = inspect_asset(repo_root, &rel_path)?;
        if rec.width != exp_w || rec.height != exp_h {
            return Err(format!(
                "Asset {rel_path} dimensions {}x{} do not match expected {exp_w}x{exp_h}.",
                rec.width, rec.height
            ));
        }
        if rel_path == "brand/assets/social-preview.png" && rec.bytes >= SOCIAL_PREVIEW_MAX_BYTES {
            return Err(format!(
                "Asset {rel_path} size {} B exceeds cap {SOCIAL_PREVIEW_MAX_BYTES} B.",
                rec.bytes
            ));
        }
        if matches!(
            rel_path.as_str(),
            "brand/assets/favicon-32x32.png"
                | "brand/assets/apple-touch-icon.png"
                | "brand/assets/favicon.ico"
        ) && (rec.bytes == 0 || rec.bytes > FAVICON_HARD_CAP)
        {
            return Err(format!(
                "Asset {rel_path} size {} B exceeds cap {FAVICON_HARD_CAP} B.",
                rec.bytes
            ));
        }
        records.push(rec);
    }

    let master_rec = inspect_asset(repo_root, MASTER_REL_PATH)?;
    let manifest = BrandManifest {
        schema_version: SCHEMA_VERSION,
        pillar: spec.slug.to_owned(),
        master_file: MASTER_REL_PATH.to_owned(),
        master_sha256: master_rec.sha256,
        assets: records,
    };

    let manifest_path = repo_root.join(MANIFEST_REL_PATH);
    fs::write(&manifest_path, render_manifest_yaml(&manifest))
        .map_err(|e| format!("Cannot write {}: {e}", manifest_path.display()))?;
    Ok(manifest)
}

pub fn check_brand(repo_root: &Path, pillar: PillarKind) -> Result<usize, String> {
    let spec = pillar.spec();
    let manifest_path = repo_root.join(MANIFEST_REL_PATH);
    let raw = fs::read_to_string(&manifest_path).map_err(|e| {
        format!(
            "Cannot read {}: {e}. Run 'cargo xtask brand sync'.",
            manifest_path.display()
        )
    })?;
    let manifest = parse_manifest_yaml(&raw)?;
    if manifest.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "Unsupported brand manifest schema_version {}. Expected {SCHEMA_VERSION}.",
            manifest.schema_version
        ));
    }
    if manifest.pillar != spec.slug {
        return Err(format!(
            "Manifest pillar '{}' does not match requested pillar '{}'.",
            manifest.pillar, spec.slug
        ));
    }
    if manifest.master_file != MASTER_REL_PATH {
        return Err(format!(
            "Manifest master_file '{}' does not match '{MASTER_REL_PATH}'.",
            manifest.master_file
        ));
    }

    let master = inspect_asset(repo_root, MASTER_REL_PATH)?;
    if master.sha256 != manifest.master_sha256 {
        return Err(format!(
            "Master drift detected in {MASTER_REL_PATH}: manifest has {}, disk has {}. Run 'cargo xtask brand sync'.",
            manifest.master_sha256, master.sha256
        ));
    }

    let expected = expected_asset_specs(spec);
    for (exp_path, exp_w, exp_h) in &expected {
        let entry = manifest
            .assets
            .iter()
            .find(|a| a.path == *exp_path)
            .ok_or_else(|| {
                format!(
                    "Manifest missing required asset '{exp_path}'. Run 'cargo xtask brand sync'."
                )
            })?;
        let actual = inspect_asset(repo_root, exp_path)?;
        if actual.width != *exp_w || actual.height != *exp_h {
            return Err(format!(
                "Asset {exp_path} dimensions {}x{} do not match expected {exp_w}x{exp_h}.",
                actual.width, actual.height
            ));
        }
        if actual.sha256 != entry.sha256 || actual.bytes != entry.bytes {
            return Err(format!(
                "Asset drift detected in {exp_path}. Run 'cargo xtask brand sync'."
            ));
        }
        if exp_path == "brand/assets/social-preview.png" && actual.bytes >= SOCIAL_PREVIEW_MAX_BYTES
        {
            return Err(format!(
                "Asset {exp_path} size {} B exceeds cap {SOCIAL_PREVIEW_MAX_BYTES} B.",
                actual.bytes
            ));
        }
    }

    Ok(expected.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(tag: &str) -> Result<std::path::PathBuf, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("clock: {e}"))?
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("srx-brand-{tag}-{nanos}"));
        fs::create_dir_all(&dir).map_err(|e| format!("mkdir: {e}"))?;
        Ok(dir)
    }

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn framed_icon_and_squircle_render_cleanly() {
        let mut img = RgbImage::from_pixel(320, 180, Rgb([7, 10, 15]));
        for y in 40..140 {
            for x in 110..210 {
                img.put_pixel(x, y, Rgb([56, 189, 248]));
            }
        }
        let icon = build_framed_icon_512(&img, (7, 10, 15));
        assert_eq!(icon.dimensions(), (512, 512));
        let center = icon.get_pixel(256, 256);
        assert!(center[2] > 180);

        let mut avatar = RgbImage::from_pixel(512, 512, Rgb([7, 10, 15]));
        composite_squircle_icon(&mut avatar, &icon, 24, 24, 464, 108.0, (56, 189, 248));
        assert_eq!(avatar.get_pixel(0, 0), &Rgb([7, 10, 15]));
    }

    #[test]
    fn sync_and_check_roundtrip_and_drift_detection() -> Result<(), String> {
        let root = make_temp_dir("roundtrip")?;
        let spec = PillarKind::Prangri.spec();

        let mut master = RgbImage::from_pixel(1344, 756, Rgb([5, 25, 37]));
        for y in 180..580 {
            for x in 460..880 {
                master.put_pixel(x, y, Rgb([56, 189, 248]));
            }
        }
        save_jpeg(&master, &root.join(MASTER_REL_PATH), 86)?;

        // Seed required static banners/card fixtures matching expected dimensions.
        for (rel, w, h) in expected_asset_specs(spec) {
            if rel == MASTER_REL_PATH
                || rel == "brand/assets/icon.jpg"
                || rel == "brand/assets/favicon-32x32.png"
                || rel == "brand/assets/apple-touch-icon.png"
                || rel == "brand/assets/favicon.ico"
                || rel == "brand/social/avatar-mark-512.png"
                || rel.starts_with("brand/wallpapers/")
            {
                continue;
            }
            let stub = RgbImage::from_pixel(w, h, Rgb([5, 25, 37]));
            if rel.ends_with(".png") {
                save_best_png(&stub, &root.join(&rel))?;
            } else {
                save_jpeg(&stub, &root.join(&rel), 80)?;
            }
        }

        let manifest = sync_brand(&root, PillarKind::Prangri, None, false)?;
        assert_eq!(manifest.pillar, "prangri");
        assert_eq!(
            check_brand(&root, PillarKind::Prangri)?,
            manifest.assets.len()
        );

        // Mutate master image and confirm check fails closed on drift.
        let mut drifted = master;
        drifted.put_pixel(672, 378, Rgb([255, 255, 255]));
        save_jpeg(&drifted, &root.join(MASTER_REL_PATH), 95)?;
        let err = check_brand(&root, PillarKind::Prangri)
            .err()
            .ok_or_else(|| "Expected drift error after mutating master image.".to_owned())?;
        assert!(err.contains("Master drift"), "unexpected error: {err}");

        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn foundry_favicons_are_deterministic_valid_and_capped() -> Result<(), String> {
        let mut img = RgbImage::new(180, 180);
        for y in 0_u32..180 {
            for x in 0_u32..180 {
                let r = ((x.wrapping_mul(37) ^ y.wrapping_mul(17)) & 0xFF) as u8;
                let g = ((x.wrapping_mul(13) + y.wrapping_mul(29)) & 0xFF) as u8;
                let b = ((x.wrapping_mul(7) ^ y.wrapping_mul(53)) & 0xFF) as u8;
                img.put_pixel(x, y, Rgb([r, g, b]));
            }
        }
        let png_a = encode_favicon_png_capped(&img, FAVICON_HARD_CAP)?;
        let png_b = encode_favicon_png_capped(&img, FAVICON_HARD_CAP)?;
        assert_eq!(png_a, png_b);
        assert!(png_a.len() as u64 <= FAVICON_HARD_CAP);
        assert_eq!(&png_a[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

        let small = resize(&img, 32, 32, FilterType::Lanczos3);
        let p32 = encode_favicon_png_capped(&small, FAVICON_HARD_CAP)?;
        let ico = wrap_png_as_ico(&p32)?;
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 1, 0]);
        assert_eq!(ico[6], 32);
        assert_eq!(ico[7], 32);
        assert_eq!(&ico[22..30], &[137, 80, 78, 71, 13, 10, 26, 10]);
        Ok(())
    }

    #[test]
    fn sharbh_canvas_matches_brand_tokens_recessed() -> Result<(), String> {
        let sharbh_toml =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../brand/themes/sharbh.toml");
        let text = fs::read_to_string(&sharbh_toml)
            .map_err(|e| format!("Failed to read {}: {e}", sharbh_toml.display()))?;
        let mut in_dark_chrome = false;
        let mut found = None;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                in_dark_chrome = trimmed == "[themes.sharbh-dark.chrome]";
                continue;
            }
            if in_dark_chrome && let Some(rest) = trimmed.strip_prefix("bg_recessed = ") {
                found = Some(rest.trim().trim_matches('"').to_ascii_uppercase());
                break;
            }
        }
        let hex =
            found.ok_or_else(|| "Missing bg_recessed in [themes.sharbh-dark.chrome]".to_owned())?;
        let spec = PillarKind::Sharbh.spec();
        let expected = format!(
            "#{:02X}{:02X}{:02X}",
            spec.canvas.0, spec.canvas.1, spec.canvas.2
        );
        assert_eq!(
            expected, hex,
            "PillarKind::Sharbh.canvas drifted from sharbh-dark bg_recessed"
        );
        Ok(())
    }

    #[test]
    fn mandrh_pillar_parse_and_spec_match_contract() -> Result<(), String> {
        let pillar = PillarKind::parse("mandrh")?;
        assert_eq!(pillar, PillarKind::Mandrh);
        let spec = pillar.spec();
        assert_eq!(spec.slug, "mandrh");
        assert_eq!(spec.canvas, (24, 16, 33));
        assert_eq!(spec.rim, (244, 114, 182));
        assert!(!spec.has_trinity_header);
        Ok(())
    }

    #[test]
    fn tantrh_pillar_parse_and_spec_match_contract() -> Result<(), String> {
        let pillar = PillarKind::parse("tantrh")?;
        assert_eq!(pillar, PillarKind::Tantrh);
        let spec = pillar.spec();
        assert_eq!(spec.slug, "tantrh");
        assert_eq!(spec.canvas, (11, 12, 16));
        assert_eq!(spec.rim, (212, 175, 55));
        assert!(!spec.has_trinity_header);
        Ok(())
    }
}
