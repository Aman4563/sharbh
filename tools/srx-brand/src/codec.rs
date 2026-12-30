//! Strict raster chunk/marker allowlists, ICO wrapping, and deterministic PNG/JPEG encoding ladders.

use flate2::Compression;
use flate2::write::ZlibEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::{ColorType, ImageEncoder, RgbImage, RgbaImage};
use std::io::Write;

pub const MAX_IMAGE_DIM: u32 = 4096;
pub const MAX_IMAGE_PIXELS: u64 = 16_777_216;
pub const MAX_MASTER_BYTES: u64 = 32 * 1024 * 1024;
pub const SOCIAL_PREVIEW_MAX_BYTES: u64 = 900_000;
pub const FAVICON_HARD_CAP: u64 = 32_768;

/// Validates PNG signature and enforces strict chunk allowlist (`IHDR`, `PLTE`, `IDAT`, `IEND`, `tRNS`).
pub fn check_png_chunks(bytes: &[u8], label: &str) -> Result<(), String> {
    const SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
    if bytes.len() < 8 || bytes[..8] != SIG {
        return Err(format!("[BRAND_MASTER_QA] '{label}' has invalid PNG signature."));
    }
    let mut pos = 8_usize;
    let mut saw_ihdr = false;
    let mut saw_iend = false;
    while pos < bytes.len() {
        if pos + 12 > bytes.len() {
            return Err(format!("[BRAND_MASTER_QA] '{label}' has truncated PNG chunk."));
        }
        let len =
            u32::from_be_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as usize;
        let ctype = &bytes[pos + 4..pos + 8];
        let next = pos
            .checked_add(12)
            .and_then(|v| v.checked_add(len))
            .ok_or_else(|| format!("[BRAND_MASTER_QA] '{label}' PNG chunk length overflow."))?;
        if next > bytes.len() {
            return Err(format!("[BRAND_MASTER_QA] '{label}' PNG chunk extends past EOF."));
        }
        if !matches!(ctype, b"IHDR" | b"PLTE" | b"IDAT" | b"IEND" | b"tRNS") {
            let name = String::from_utf8_lossy(ctype);
            return Err(format!(
                "[BRAND_MASTER_QA] '{label}' contains disallowed PNG chunk '{name}'."
            ));
        }
        if ctype == b"IHDR" {
            saw_ihdr = true;
        }
        if ctype == b"IEND" {
            saw_iend = true;
            if next != bytes.len() {
                return Err(format!("[BRAND_MASTER_QA] '{label}' has trailing bytes after IEND."));
            }
            break;
        }
        pos = next;
    }
    if !saw_ihdr || !saw_iend {
        return Err(format!("[BRAND_MASTER_QA] '{label}' missing required IHDR or IEND chunk."));
    }
    Ok(())
}

/// Validates JPEG markers against strict allowlist (`SOI`, `APP0`, `DQT`, `SOF0`, `SOF2`, `DHT`, `DRI`, `SOS`, `EOI`).
pub fn check_jpeg_markers(bytes: &[u8], label: &str) -> Result<(), String> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return Err(format!("[BRAND_MASTER_QA] '{label}' has invalid JPEG SOI marker."));
    }
    let mut pos = 2_usize;
    let mut saw_eoi = false;
    while pos < bytes.len() {
        if bytes[pos] != 0xFF {
            return Err(format!(
                "[BRAND_MASTER_QA] '{label}' has unexpected byte before JPEG marker."
            ));
        }
        while pos < bytes.len() && bytes[pos] == 0xFF {
            pos += 1;
        }
        if pos >= bytes.len() {
            return Err(format!("[BRAND_MASTER_QA] '{label}' truncated at JPEG marker."));
        }
        let marker = bytes[pos];
        pos += 1;
        match marker {
            0xD8 => continue,
            0xD9 => {
                saw_eoi = true;
                break;
            }
            0xE0 | 0xDB | 0xC0 | 0xC2 | 0xC4 | 0xDD => {
                if pos + 2 > bytes.len() {
                    return Err(format!(
                        "[BRAND_MASTER_QA] '{label}' truncated JPEG segment length."
                    ));
                }
                let seg_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                if seg_len < 2 || pos + seg_len > bytes.len() {
                    return Err(format!("[BRAND_MASTER_QA] '{label}' invalid JPEG segment length."));
                }
                pos += seg_len;
            }
            0xDA => {
                if pos + 2 > bytes.len() {
                    return Err(format!("[BRAND_MASTER_QA] '{label}' truncated JPEG SOS header."));
                }
                let seg_len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                if seg_len < 2 || pos + seg_len > bytes.len() {
                    return Err(format!("[BRAND_MASTER_QA] '{label}' invalid JPEG SOS header."));
                }
                pos += seg_len;
                while pos < bytes.len() {
                    if bytes[pos] != 0xFF {
                        pos += 1;
                        continue;
                    }
                    let mut next = pos + 1;
                    while next < bytes.len() && bytes[next] == 0xFF {
                        next += 1;
                    }
                    if next >= bytes.len() {
                        return Err(format!(
                            "[BRAND_MASTER_QA] '{label}' truncated inside JPEG scan."
                        ));
                    }
                    let m = bytes[next];
                    if m == 0x00 || (0xD0..=0xD7).contains(&m) {
                        pos = next + 1;
                    } else {
                        break;
                    }
                }
            }
            other => {
                return Err(format!(
                    "[BRAND_MASTER_QA] '{label}' contains disallowed JPEG marker 0xFF{other:02X}."
                ));
            }
        }
    }
    if !saw_eoi {
        return Err(format!("[BRAND_MASTER_QA] '{label}' missing JPEG EOI marker."));
    }
    Ok(())
}

/// Rejects GIF comment extension blocks (`0x21 0xFE`).
pub fn check_gif_no_comments(bytes: &[u8], label: &str) -> Result<(), String> {
    if bytes.len() < 13 || (&bytes[..6] != b"GIF87a" && &bytes[..6] != b"GIF89a") {
        return Err(format!("[BRAND_MASTER_QA] '{label}' has invalid GIF header."));
    }
    let packed = bytes[10];
    let mut pos = 13_usize;
    if (packed & 0x80) != 0 {
        let gct_len = 3_usize << ((packed & 0x07) + 1);
        pos = pos
            .checked_add(gct_len)
            .ok_or_else(|| "[BRAND_MASTER_QA] GIF GCT overflow.".to_owned())?;
    }
    while pos < bytes.len() {
        let intro = bytes[pos];
        pos += 1;
        match intro {
            0x3B => return Ok(()),
            0x21 => {
                if pos >= bytes.len() {
                    return Err(format!("[BRAND_MASTER_QA] '{label}' truncated GIF extension."));
                }
                let ext = bytes[pos];
                pos += 1;
                if ext == 0xFE {
                    return Err(format!(
                        "[BRAND_MASTER_QA] '{label}' contains disallowed GIF comment extension (0x21 0xFE)."
                    ));
                }
                pos = skip_gif_sub_blocks(bytes, pos, label)?;
            }
            0x2C => {
                if pos + 9 > bytes.len() {
                    return Err(format!(
                        "[BRAND_MASTER_QA] '{label}' truncated GIF image descriptor."
                    ));
                }
                let lpacked = bytes[pos + 8];
                pos += 9;
                if (lpacked & 0x80) != 0 {
                    let lct_len = 3_usize << ((lpacked & 0x07) + 1);
                    pos = pos
                        .checked_add(lct_len)
                        .ok_or_else(|| "[BRAND_MASTER_QA] GIF LCT overflow.".to_owned())?;
                }
                if pos >= bytes.len() {
                    return Err(format!(
                        "[BRAND_MASTER_QA] '{label}' truncated GIF LZW min code size."
                    ));
                }
                pos += 1;
                pos = skip_gif_sub_blocks(bytes, pos, label)?;
            }
            _ => {
                return Err(format!(
                    "[BRAND_MASTER_QA] '{label}' invalid GIF block byte 0x{intro:02X}."
                ));
            }
        }
    }
    Ok(())
}

fn skip_gif_sub_blocks(bytes: &[u8], mut pos: usize, label: &str) -> Result<usize, String> {
    loop {
        if pos >= bytes.len() {
            return Err(format!("[BRAND_MASTER_QA] '{label}' truncated GIF sub-block."));
        }
        let sz = usize::from(bytes[pos]);
        pos += 1;
        if sz == 0 {
            return Ok(pos);
        }
        pos = pos
            .checked_add(sz)
            .filter(|&p| p <= bytes.len())
            .ok_or_else(|| format!("[BRAND_MASTER_QA] '{label}' GIF sub-block extends past EOF."))?;
    }
}

pub fn encode_clean_rgba8_png(plate: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let enc =
        PngEncoder::new_with_quality(&mut out, CompressionType::Best, PngFilterType::Adaptive);
    enc.write_image(
        plate.as_raw(),
        plate.width(),
        plate.height(),
        ColorType::Rgba8.into(),
    )
    .map_err(|e| format!("Cannot encode RGBA8 PNG: {e}"))?;
    Ok(out)
}

pub fn encode_jpeg_bytes(img: &RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut out, quality);
    enc.encode_image(img)
        .map_err(|e| format!("Cannot encode JPEG: {e}"))?;
    Ok(out)
}

pub fn encode_rgb8_png_bytes(img: &RgbImage) -> Result<Vec<u8>, String> {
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

fn median_cut_palette(img: &RgbImage, max_colors: usize) -> Vec<[u8; 3]> {
    let mut boxes: Vec<Vec<[u8; 3]>> = vec![img.pixels().map(|p| p.0).collect()];
    while boxes.len() < max_colors {
        let (mut best_idx, mut best_range, mut best_ch) = (None, 0_u8, 0_usize);
        for (i, b) in boxes.iter().enumerate() {
            if b.len() < 2 {
                continue;
            }
            for ch in 0..3 {
                let (mut lo, mut hi) = (255_u8, 0_u8);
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
        let Some(idx) = best_idx else { break };
        if best_range == 0 {
            break;
        }
        let mut chosen = boxes.swap_remove(idx);
        chosen.sort_unstable_by_key(|px| px[best_ch]);
        let right = chosen.split_off(chosen.len() / 2);
        boxes.push(chosen);
        boxes.push(right);
    }
    boxes
        .into_iter()
        .filter(|b| !b.is_empty())
        .map(|b| {
            let (mut sr, mut sg, mut sb) = (0_u64, 0_u64, 0_u64);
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

fn encode_indexed_png_bytes(img: &RgbImage, max_colors: usize) -> Result<Vec<u8>, String> {
    let (w, h) = img.dimensions();
    let palette = median_cut_palette(img, max_colors);
    let mut plte = Vec::with_capacity(palette.len() * 3);
    for c in &palette {
        plte.extend_from_slice(c);
    }
    let mut raw = Vec::with_capacity((w as usize + 1) * h as usize);
    for y in 0..h {
        raw.push(0_u8);
        for x in 0..w {
            let px = img.get_pixel(x, y).0;
            let mut best = (0_u8, u32::MAX);
            for (i, c) in palette.iter().enumerate() {
                let dr = i32::from(px[0]) - i32::from(c[0]);
                let dg = i32::from(px[1]) - i32::from(c[1]);
                let db = i32::from(px[2]) - i32::from(c[2]);
                let d = (dr * dr + dg * dg + db * db) as u32;
                if d < best.1 {
                    best = (i as u8, d);
                    if d == 0 {
                        break;
                    }
                }
            }
            raw.push(best.0);
        }
    }
    let mut zenc = ZlibEncoder::new(Vec::new(), Compression::best());
    zenc.write_all(&raw)
        .map_err(|e| format!("Cannot deflate indexed PNG: {e}"))?;
    let idat = zenc
        .finish()
        .map_err(|e| format!("Cannot finish indexed PNG: {e}"))?;
    let mut out = Vec::with_capacity(64 + plte.len() + idat.len());
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 3, 0, 0, 0]);
    push_png_chunk(&mut out, b"IHDR", &ihdr)?;
    push_png_chunk(&mut out, b"PLTE", &plte)?;
    push_png_chunk(&mut out, b"IDAT", &idat)?;
    push_png_chunk(&mut out, b"IEND", &[])?;
    Ok(out)
}

/// Encodes `social-preview.png` strictly `< max_bytes` via RGB8 -> 256 -> 128 fallback ladder.
pub fn encode_social_preview_capped(img: &RgbImage, max_bytes: u64) -> Result<Vec<u8>, String> {
    let rgb = encode_rgb8_png_bytes(img)?;
    if (rgb.len() as u64) < max_bytes {
        return Ok(rgb);
    }
    let p256 = encode_indexed_png_bytes(img, 256)?;
    if (p256.len() as u64) < max_bytes {
        return Ok(p256);
    }
    let p128 = encode_indexed_png_bytes(img, 128)?;
    if (p128.len() as u64) < max_bytes {
        return Ok(p128);
    }
    Err(format!(
        "[BRAND_CAP_EXCEEDED] social-preview.png ({} B) meets or exceeds cap {max_bytes} B after 128-color fallback.",
        p128.len()
    ))
}

pub fn encode_favicon_png_capped(img: &RgbImage, max_bytes: u64) -> Result<Vec<u8>, String> {
    let rgb = encode_rgb8_png_bytes(img)?;
    if (rgb.len() as u64) <= max_bytes {
        return Ok(rgb);
    }
    let p256 = encode_indexed_png_bytes(img, 256)?;
    if (p256.len() as u64) <= max_bytes {
        return Ok(p256);
    }
    let p128 = encode_indexed_png_bytes(img, 128)?;
    if (p128.len() as u64) <= max_bytes {
        return Ok(p128);
    }
    Err(format!(
        "[BRAND_CAP_EXCEEDED] Derived {}x{} favicon PNG ({} B) exceeds {max_bytes} B.",
        img.width(),
        img.height(),
        p128.len()
    ))
}

pub fn wrap_png_as_ico(png_32: &[u8]) -> Result<Vec<u8>, String> {
    let png_len = u32::try_from(png_32.len())
        .map_err(|_| "[BRAND_CAP_EXCEEDED] favicon PNG exceeds u32::MAX.".to_owned())?;
    let mut ico = Vec::with_capacity(22 + png_32.len());
    ico.extend_from_slice(&[
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 32, 32, 0x00, 0x00, 0x01, 0x00, 0x20, 0x00,
    ]);
    ico.extend_from_slice(&png_len.to_le_bytes());
    ico.extend_from_slice(&22_u32.to_le_bytes());
    ico.extend_from_slice(png_32);
    if ico.len() as u64 > FAVICON_HARD_CAP {
        return Err(format!(
            "[BRAND_CAP_EXCEEDED] favicon.ico ({} B) exceeds {FAVICON_HARD_CAP} B.",
            ico.len()
        ));
    }
    Ok(ico)
}

pub fn decode_rgba8_png(bytes: &[u8], label: &str) -> Result<RgbaImage, String> {
    check_png_chunks(bytes, label)?;
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|e| format!("[BRAND_MASTER_QA] Cannot decode PNG '{label}': {e}."))?;
    let (w, h) = (img.width(), img.height());
    if w == 0
        || h == 0
        || w > MAX_IMAGE_DIM
        || h > MAX_IMAGE_DIM
        || u64::from(w) * u64::from(h) > MAX_IMAGE_PIXELS
    {
        return Err(format!(
            "[BRAND_CAP_EXCEEDED] PNG '{label}' dimensions {w}x{h} exceed caps."
        ));
    }
    Ok(img.to_rgba8())
}

pub fn check_raster_chunks_by_ext(rel: &str, bytes: &[u8]) -> Result<(), String> {
    if rel.ends_with(".png") {
        check_png_chunks(bytes, rel)
    } else if rel.ends_with(".jpg") || rel.ends_with(".jpeg") {
        check_jpeg_markers(bytes, rel)
    } else if rel.ends_with(".gif") {
        check_gif_no_comments(bytes, rel)
    } else if rel.ends_with(".ico") && bytes.len() >= 22 {
        check_png_chunks(&bytes[22..], rel)
    } else {
        Ok(())
    }
}

pub fn read_ico_dimensions(bytes: &[u8], rel: &str) -> Result<(u32, u32), String> {
    if bytes.len() < 30
        || bytes[..6] != [0x00, 0x00, 0x01, 0x00, 0x01, 0x00]
        || bytes[22..30] != [137, 80, 78, 71, 13, 10, 26, 10]
    {
        return Err(format!(
            "[BRAND_MASTER_QA] Invalid ICO-wrapped PNG header in '{rel}'."
        ));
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
    Ok((w, h))
}

pub fn read_gif_dimensions(bytes: &[u8], rel: &str) -> Result<(u32, u32), String> {
    if bytes.len() < 10 || (&bytes[..6] != b"GIF87a" && &bytes[..6] != b"GIF89a") {
        return Err(format!("[BRAND_MASTER_QA] Invalid GIF header in '{rel}'."));
    }
    let w = u32::from(u16::from_le_bytes([bytes[6], bytes[7]]));
    let h = u32::from(u16::from_le_bytes([bytes[8], bytes[9]]));
    Ok((w, h))
}
