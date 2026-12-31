//! Pure-Rust brand asset deriver, vector plate processor, and brand/manifest.yaml verifier.

pub mod codec;
pub mod compositor;
pub mod fs_safe;
pub mod manifest;
pub mod spec;
pub mod svg;
pub mod yaml_util;

use compositor::{
    CardLayout, FAVICON_HARD_CAP, MAX_MASTER_BYTES, SOCIAL_PREVIEW_MAX_BYTES,
    build_card_with_overlay, build_hero_from_plate, build_icon_512_from_plate,
    build_mobile_from_plate, build_social_preview_from_plate, build_ultrawide_from_plate,
    build_youtube_banner_from_plate, check_jpeg_markers, check_raster_chunks_by_ext,
    decode_rgba8_png, encode_avatar_png, encode_clean_rgba8_png, encode_favicon_png_capped,
    encode_jpeg_bytes, encode_social_preview_capped, generate_social_kit,
    qa_check_derived_perimeter, qa_check_icon_framing, qa_check_master_plate, read_ico_dimensions,
    verify_social_recipes_math_only, wrap_png_as_ico,
};

type StagedRaster = (String, u32, u32, Vec<u8>);
use fs_safe::{
    check_no_symlink_ancestors, is_regular_file, join_rel, read_regular_bytes_capped,
    read_regular_utf8_capped, validate_external_regular_file, write_regular_atomic,
};
use image::imageops::{FilterType, resize};
use manifest::{
    CuratedEntry, DelegatedEntry, GeneratedEntry, MANIFEST_REL_PATH, MANIFEST_SCHEMA_V1,
    MANIFEST_SCHEMA_V2, ManifestV2, MasterEntry, check_closed_class_coverage,
    parse_manifest_v1_yaml, parse_manifest_v2_yaml, peek_manifest_schema_version,
    render_manifest_v2_yaml, sync_mirrors, validate_tool_commit, verify_mirrors, walk_brand_tree,
};
use spec::{
    MAX_SPEC_BYTES, PillarKind, SPEC_REL_PATH, Zone, load_theme_palette, matches_delegated,
    parse_spec_yaml,
};
use std::path::Path;
use svg::{
    MAX_SVG_BYTES, check_brand_doc_blocks, check_zone1_airlock, render_svg_plate,
    sync_brand_doc_blocks, validate_svg_hex_palette, validate_svg_security,
};

pub const TOOL_COMMIT: &str = env!("SRX_BRAND_COMMIT");
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");
const LEGACY_V1_MASTER_REL: &str = "brand/assets/foundry-hero.jpg";

pub struct SyncOptions<'a> {
    pub repo_root: &'a Path,
    pub master_override: Option<&'a Path>,
    pub tool_commit_override: Option<&'a str>,
    pub social_kit_dir: Option<&'a Path>,
    pub pillar_deprecated: Option<PillarKind>,
}

pub struct CheckOptions<'a> {
    pub repo_root: &'a Path,
    pub strict: bool,
    pub pillar_deprecated: Option<PillarKind>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckSummary {
    pub schema_version: u32,
    pub pillar: PillarKind,
    pub verified_count: usize,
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
            *slot = u32::from_be_bytes([chunk[base], chunk[base + 1], chunk[base + 2], chunk[base + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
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

fn image_dims_from_bytes(rel: &str, bytes: &[u8]) -> Result<(Option<u32>, Option<u32>), String> {
    if rel.ends_with(".ico") {
        let (w, h) = read_ico_dimensions(bytes, rel)?;
        return Ok((Some(w), Some(h)));
    }
    if rel.ends_with(".gif") {
        let (w, h) = codec::read_gif_dimensions(bytes, rel)?;
        return Ok((Some(w), Some(h)));
    }
    if rel.ends_with(".png") || rel.ends_with(".jpg") || rel.ends_with(".jpeg") {
        let fmt = if rel.ends_with(".png") {
            image::ImageFormat::Png
        } else {
            image::ImageFormat::Jpeg
        };
        let img = image::load_from_memory_with_format(bytes, fmt)
            .map_err(|e| format!("[BRAND_MASTER_QA] Cannot decode '{rel}': {e}."))?;
        return Ok((Some(img.width()), Some(img.height())));
    }
    Ok((None, None))
}

fn build_staged_rasters(
    plate: &image::RgbaImage,
    overlay: &image::RgbaImage,
    trinity_overlay: Option<&image::RgbaImage>,
    spec: &spec::BrandSpec,
    palette: &spec::ThemePalette,
) -> Result<Vec<StagedRaster>, String> {
    let rim = (spec.rim_rgb[0], spec.rim_rgb[1], spec.rim_rgb[2]);
    let slug = spec.pillar.spec().slug;
    let hero = build_hero_from_plate(plate, spec, palette);
    qa_check_derived_perimeter(&hero, palette.bg_recessed, rim, "brand/assets/foundry-hero.jpg")?;
    let icon_512 = build_icon_512_from_plate(plate, spec, palette);
    qa_check_derived_perimeter(&icon_512, palette.bg_recessed, rim, "brand/assets/icon.jpg")?;
    qa_check_icon_framing(&icon_512, palette.bg_recessed, spec)?;

    let fav32_img = resize(&icon_512, 32, 32, FilterType::Lanczos3);
    let fav32 = encode_favicon_png_capped(&fav32_img, FAVICON_HARD_CAP)?;
    let ico = wrap_png_as_ico(&fav32)?;
    let touch_img = resize(&icon_512, 180, 180, FilterType::Lanczos3);
    let touch = encode_favicon_png_capped(&touch_img, FAVICON_HARD_CAP)?;
    let card_img = build_social_preview_from_plate(plate, &icon_512, overlay, spec, palette);
    let card_png = encode_social_preview_capped(&card_img, SOCIAL_PREVIEW_MAX_BYTES)?;
    let avatar_png = encode_avatar_png(&icon_512, spec, palette)?;

    let card = |w, h, hairlines| CardLayout { w, h, bg: palette.bg_recessed, rim, hairlines };
    let banner = build_card_with_overlay(plate, overlay, spec.master.focal_rect, card(1200, 630, false));
    let x_hdr = build_card_with_overlay(plate, overlay, spec.master.focal_rect, card(1500, 500, false));
    let li_hdr = build_card_with_overlay(plate, overlay, spec.master.focal_rect, card(1584, 396, false));
    let yt_hdr = build_youtube_banner_from_plate(plate, overlay, spec, palette);
    let og_img = build_card_with_overlay(plate, overlay, spec.master.focal_rect, card(1200, 630, true));
    let desk = compositor::composite_plate_onto_canvas(plate, spec.master.focal_rect, 2560, 1440, palette.bg_recessed, rim, 0.72);
    let ultra = build_ultrawide_from_plate(plate, spec.master.focal_rect, palette.bg_recessed, rim);
    let mob = build_mobile_from_plate(plate, spec.master.focal_rect, palette.bg_recessed, rim);

    let mut staged = vec![
        ("brand/assets/foundry-hero.jpg".to_owned(), 1344, 756, encode_jpeg_bytes(&hero, 86)?),
        ("brand/assets/icon.jpg".to_owned(), 512, 512, encode_jpeg_bytes(&icon_512, 88)?),
        ("brand/assets/favicon-32x32.png".to_owned(), 32, 32, fav32),
        ("brand/assets/apple-touch-icon.png".to_owned(), 180, 180, touch),
        ("brand/assets/favicon.ico".to_owned(), 32, 32, ico),
        ("brand/assets/social-preview.png".to_owned(), 1280, 640, card_png),
        ("brand/assets/social-banner.jpg".to_owned(), 1200, 630, encode_jpeg_bytes(&banner, 86)?),
        ("brand/social/avatar-mark-512.png".to_owned(), 512, 512, avatar_png),
        ("brand/social/x-header-foundry.jpg".to_owned(), 1500, 500, encode_jpeg_bytes(&x_hdr, 86)?),
        ("brand/social/linkedin-banner-foundry.jpg".to_owned(), 1584, 396, encode_jpeg_bytes(&li_hdr, 86)?),
        ("brand/social/youtube-banner-foundry.jpg".to_owned(), 2560, 1440, encode_jpeg_bytes(&yt_hdr, 86)?),
        ("brand/social/og-foundry-1200x630.jpg".to_owned(), 1200, 630, encode_jpeg_bytes(&og_img, 86)?),
        (format!("brand/wallpapers/desktop-{slug}-foundry-2560x1440.jpg"), 2560, 1440, encode_jpeg_bytes(&desk, 86)?),
        (format!("brand/wallpapers/ultrawide-{slug}-foundry-3440x1440.jpg"), 3440, 1440, encode_jpeg_bytes(&ultra, 86)?),
        (format!("brand/wallpapers/mobile-{slug}-foundry-1290x2796.jpg"), 1290, 2796, encode_jpeg_bytes(&mob, 86)?),
    ];
    if let Some(trinity) = trinity_overlay {
        let tr = build_card_with_overlay(plate, trinity, spec.master.focal_rect, card(1500, 500, false));
        staged.push(("brand/social/x-header-trinity-lockup.jpg".to_owned(), 1500, 500, encode_jpeg_bytes(&tr, 86)?));
    }
    for (rel, _, _, bytes) in &staged {
        check_raster_chunks_by_ext(rel, bytes)?;
    }
    Ok(staged)
}

/// Generates all active schema v2 assets, updates `brand/manifest.yaml`, mirrors, and doc markers.
pub fn sync_brand(opts: SyncOptions<'_>) -> Result<ManifestV2, String> {
    let root = opts.repo_root;
    check_no_symlink_ancestors(root, SPEC_REL_PATH)?;
    let spec_bytes = read_regular_bytes_capped(&join_rel(root, SPEC_REL_PATH)?, MAX_SPEC_BYTES)?;
    let spec_text = String::from_utf8(spec_bytes.clone())
        .map_err(|e| format!("[BRAND_SPEC_INVALID] brand/spec.yaml invalid UTF-8: {e}."))?;
    let spec = parse_spec_yaml(&spec_text)?;
    if let Some(dep) = opts.pillar_deprecated && dep != spec.pillar {
        return Err(format!(
            "[BRAND_SPEC_INVALID] --pillar '{}' disagrees with brand/spec.yaml pillar '{}'.",
            dep.spec().slug,
            spec.pillar.spec().slug
        ));
    }
    let palette = load_theme_palette(root, &spec)?;
    let tool_commit = opts.tool_commit_override.unwrap_or(TOOL_COMMIT);
    validate_tool_commit(tool_commit)?;

    let (clean_master_bytes, plate) = if let Some(ext_master) = opts.master_override {
        let raw = validate_external_regular_file(ext_master, MAX_MASTER_BYTES)?;
        let decoded = decode_rgba8_png(&raw, &ext_master.display().to_string())?;
        qa_check_master_plate(&decoded, &raw, &spec)?;
        let clean = encode_clean_rgba8_png(&decoded)?;
        qa_check_master_plate(&decoded, &clean, &spec)?;
        (clean, decoded)
    } else {
        check_no_symlink_ancestors(root, &spec.master.path)?;
        let raw = read_regular_bytes_capped(&join_rel(root, &spec.master.path)?, MAX_MASTER_BYTES)?;
        let decoded = decode_rgba8_png(&raw, &spec.master.path)?;
        qa_check_master_plate(&decoded, &raw, &spec)?;
        (raw, decoded)
    };

    check_no_symlink_ancestors(root, &spec.plates.lockup_overlay_png)?;
    let overlay_bytes = read_regular_bytes_capped(&join_rel(root, &spec.plates.lockup_overlay_png)?, MAX_MASTER_BYTES)?;
    let overlay = decode_rgba8_png(&overlay_bytes, &spec.plates.lockup_overlay_png)?;
    let trinity_overlay = if let Some(t_rel) = &spec.plates.trinity_overlay_png {
        check_no_symlink_ancestors(root, t_rel)?;
        let tb = read_regular_bytes_capped(&join_rel(root, t_rel)?, MAX_MASTER_BYTES)?;
        Some(decode_rgba8_png(&tb, t_rel)?)
    } else {
        None
    };

    let staged_rasters = build_staged_rasters(&plate, &overlay, trinity_overlay.as_ref(), &spec, &palette)?;

    let mut staged_svgs = Vec::with_capacity(spec.svg_outputs.len());
    for item in &spec.svg_outputs {
        let plate_rel = spec.plates.plate_path(&item.plate).ok_or_else(|| {
            format!("[BRAND_SPEC_INVALID] Missing plate '{}'.", item.plate)
        })?;
        check_no_symlink_ancestors(root, plate_rel)?;
        let plate_text = read_regular_utf8_capped(&join_rel(root, plate_rel)?, MAX_SVG_BYTES)?;
        let rendered = render_svg_plate(&plate_text, &spec, &palette, item.variant)?;
        validate_svg_security(&item.out, &rendered, item.variant.is_print(), &spec.cut_contour)?;
        validate_svg_hex_palette(&item.out, &rendered, &spec, &palette)?;
        staged_svgs.push((item.out.clone(), rendered.into_bytes()));
    }

    if opts.master_override.is_some() {
        write_regular_atomic(root, &spec.master.path, &clean_master_bytes)?;
    }
    let mut generated = Vec::with_capacity(staged_rasters.len() + staged_svgs.len());
    for (rel, w, h, bytes) in staged_rasters {
        write_regular_atomic(root, &rel, &bytes)?;
        generated.push(GeneratedEntry { path: rel, width: Some(w), height: Some(h), bytes: bytes.len() as u64, sha256: sha256_hex(&bytes) });
    }
    for (rel, bytes) in staged_svgs {
        write_regular_atomic(root, &rel, &bytes)?;
        generated.push(GeneratedEntry { path: rel, width: None, height: None, bytes: bytes.len() as u64, sha256: sha256_hex(&bytes) });
    }
    generated.sort_by(|a, b| a.path.cmp(&b.path));

    let mut masters = vec![MasterEntry {
        path: spec.master.path.clone(),
        width: plate.width(),
        height: plate.height(),
        bytes: clean_master_bytes.len() as u64,
        sha256: sha256_hex(&clean_master_bytes),
    }];
    for p_rel in spec.plates.all_paths() {
        check_no_symlink_ancestors(root, p_rel)?;
        let pb = read_regular_bytes_capped(&join_rel(root, p_rel)?, MAX_MASTER_BYTES)?;
        let (pw, ph) = image_dims_from_bytes(p_rel, &pb)?;
        masters.push(MasterEntry {
            path: p_rel.to_owned(),
            width: pw.unwrap_or(0),
            height: ph.unwrap_or(0),
            bytes: pb.len() as u64,
            sha256: sha256_hex(&pb),
        });
    }
    masters.sort_by(|a, b| a.path.cmp(&b.path));

    let mut curated = Vec::with_capacity(spec.curated.len());
    for c in &spec.curated {
        check_no_symlink_ancestors(root, &c.path)?;
        let cb = read_regular_bytes_capped(&join_rel(root, &c.path)?, MAX_MASTER_BYTES)?;
        check_raster_chunks_by_ext(&c.path, &cb)?;
        let (cw, ch) = image_dims_from_bytes(&c.path, &cb)?;
        curated.push(CuratedEntry {
            path: c.path.clone(),
            width: cw,
            height: ch,
            bytes: cb.len() as u64,
            sha256: sha256_hex(&cb),
            source_master: c.source_master.clone(),
        });
    }
    curated.sort_by(|a, b| a.path.cmp(&b.path));

    let mirrors = sync_mirrors(root, &spec)?;
    let walked = walk_brand_tree(root)?;
    let mut delegated = Vec::new();
    for rel in &walked {
        if let Some(owner) = matches_delegated(rel, &spec.delegated) {
            delegated.push(DelegatedEntry { path: rel.clone(), owner: owner.to_owned() });
        }
    }
    delegated.sort_by(|a, b| a.path.cmp(&b.path));

    let manifest = ManifestV2 {
        schema_version: MANIFEST_SCHEMA_V2,
        tool_version: TOOL_VERSION.to_owned(),
        tool_commit: tool_commit.to_owned(),
        pillar: spec.pillar,
        zone: spec.zone,
        spec_sha256: sha256_hex(&spec_bytes),
        masters,
        generated,
        curated,
        delegated,
        mirrors,
    };
    write_regular_atomic(root, MANIFEST_REL_PATH, render_manifest_v2_yaml(&manifest).as_bytes())?;
    let _ = sync_brand_doc_blocks(root, &manifest)?;
    if spec.zone == Zone::Zone1 {
        let walked_after = walk_brand_tree(root)?;
        check_zone1_airlock(root, &spec, &walked_after)?;
    }
    if let Some(kit_dir) = opts.social_kit_dir {
        let _ = generate_social_kit(&plate, &overlay, &spec, &palette, kit_dir)?;
    }
    Ok(manifest)
}

fn check_brand_v1_transitional(opts: CheckOptions<'_>) -> Result<CheckSummary, String> {
    let root = opts.repo_root;
    check_no_symlink_ancestors(root, MANIFEST_REL_PATH)?;
    let raw = read_regular_utf8_capped(&join_rel(root, MANIFEST_REL_PATH)?, MAX_SPEC_BYTES)?;
    let manifest = parse_manifest_v1_yaml(&raw)?;
    if manifest.schema_version != MANIFEST_SCHEMA_V1 {
        return Err(format!(
            "[BRAND_SPEC_INVALID] Unsupported manifest schema_version {}. Expected {MANIFEST_SCHEMA_V1} or {MANIFEST_SCHEMA_V2}.",
            manifest.schema_version
        ));
    }
    let m_pillar = PillarKind::parse(&manifest.pillar)?;
    if let Some(dep) = opts.pillar_deprecated && dep != m_pillar {
        return Err(format!(
            "[BRAND_SPEC_INVALID] --pillar '{}' does not match v1 manifest pillar '{}'.",
            dep.spec().slug,
            m_pillar.spec().slug
        ));
    }
    if manifest.master_file != LEGACY_V1_MASTER_REL {
        return Err(format!("[BRAND_SPEC_INVALID] Unexpected v1 master_file '{}'.", manifest.master_file));
    }
    check_no_symlink_ancestors(root, LEGACY_V1_MASTER_REL)?;
    let master_bytes = read_regular_bytes_capped(&join_rel(root, LEGACY_V1_MASTER_REL)?, MAX_MASTER_BYTES)?;
    if sha256_hex(&master_bytes) != manifest.master_sha256 {
        return Err(format!("[BRAND_DRIFT] Master drift in {LEGACY_V1_MASTER_REL}."));
    }
    for entry in &manifest.assets {
        check_no_symlink_ancestors(root, &entry.path)?;
        let bytes = read_regular_bytes_capped(&join_rel(root, &entry.path)?, MAX_MASTER_BYTES)?;
        let (w, h) = image_dims_from_bytes(&entry.path, &bytes)?;
        if w != Some(entry.width) || h != Some(entry.height) {
            return Err(format!("[BRAND_DRIFT] Dimension drift in '{}'.", entry.path));
        }
        if bytes.len() as u64 != entry.bytes || sha256_hex(&bytes) != entry.sha256 {
            return Err(format!("[BRAND_DRIFT] Hash or byte drift in '{}'.", entry.path));
        }
        if entry.path == "brand/assets/social-preview.png" && bytes.len() as u64 >= SOCIAL_PREVIEW_MAX_BYTES {
            return Err(format!("[BRAND_CAP_EXCEEDED] '{}' exceeds {SOCIAL_PREVIEW_MAX_BYTES} B.", entry.path));
        }
        if matches!(
            entry.path.as_str(),
            "brand/assets/favicon-32x32.png" | "brand/assets/apple-touch-icon.png" | "brand/assets/favicon.ico"
        ) && (bytes.is_empty() || bytes.len() as u64 > FAVICON_HARD_CAP)
        {
            return Err(format!("[BRAND_CAP_EXCEEDED] '{}' exceeds {FAVICON_HARD_CAP} B.", entry.path));
        }
    }
    Ok(CheckSummary { schema_version: MANIFEST_SCHEMA_V1, pillar: m_pillar, verified_count: manifest.assets.len() })
}

/// Verifies schema v2 `brand/manifest.yaml`, QA, SVG security, mirrors, Zone-1 airlock, and doc markers.
/// Falls back to transitional schema v1 verification when `brand/spec.yaml` is absent.
pub fn check_brand(opts: CheckOptions<'_>) -> Result<CheckSummary, String> {
    let root = opts.repo_root;
    let spec_path = root.join(SPEC_REL_PATH);
    if !is_regular_file(&spec_path) && !fs_safe::is_symlink_or_reparse(&spec_path) {
        let m_path = root.join(MANIFEST_REL_PATH);
        if is_regular_file(&m_path) {
            let m_raw = read_regular_utf8_capped(&m_path, MAX_SPEC_BYTES)?;
            if peek_manifest_schema_version(&m_raw)? == MANIFEST_SCHEMA_V1 {
                return check_brand_v1_transitional(opts);
            }
        }
        return Err(format!("[BRAND_SPEC_INVALID] Missing '{SPEC_REL_PATH}'."));
    }

    check_no_symlink_ancestors(root, SPEC_REL_PATH)?;
    let spec_bytes = read_regular_bytes_capped(&spec_path, MAX_SPEC_BYTES)?;
    let spec_text = String::from_utf8(spec_bytes.clone())
        .map_err(|e| format!("[BRAND_SPEC_INVALID] brand/spec.yaml invalid UTF-8: {e}."))?;
    let spec = parse_spec_yaml(&spec_text)?;
    if let Some(dep) = opts.pillar_deprecated && dep != spec.pillar {
        return Err(format!(
            "[BRAND_SPEC_INVALID] --pillar '{}' disagrees with brand/spec.yaml pillar '{}'.",
            dep.spec().slug,
            spec.pillar.spec().slug
        ));
    }
    let palette = load_theme_palette(root, &spec)?;
    check_no_symlink_ancestors(root, MANIFEST_REL_PATH)?;
    let m_raw = read_regular_utf8_capped(&join_rel(root, MANIFEST_REL_PATH)?, MAX_SPEC_BYTES * 8)?;
    if peek_manifest_schema_version(&m_raw)? == MANIFEST_SCHEMA_V1 {
        if !opts.strict {
            return check_brand_v1_transitional(opts);
        }
        return Err(
            "[BRAND_DRIFT] brand/manifest.yaml is schema_version 1 while brand/spec.yaml exists. Run 'srx-brand sync --repo .'.".to_owned(),
        );
    }
    let manifest = parse_manifest_v2_yaml(&m_raw)?;
    if manifest.pillar != spec.pillar || manifest.zone != spec.zone {
        return Err("[BRAND_DRIFT] Manifest pillar or zone differs from brand/spec.yaml.".to_owned());
    }
    if manifest.spec_sha256 != sha256_hex(&spec_bytes) {
        return Err("[BRAND_DRIFT] brand/spec.yaml hash differs from brand/manifest.yaml. Run 'srx-brand sync --repo .'.".to_owned());
    }

    let walked = walk_brand_tree(root)?;
    check_closed_class_coverage(&walked, &spec, &manifest, opts.strict)?;

    let rim = (spec.rim_rgb[0], spec.rim_rgb[1], spec.rim_rgb[2]);
    let mut verified = 0_usize;
    for m in &manifest.masters {
        check_no_symlink_ancestors(root, &m.path)?;
        let bytes = read_regular_bytes_capped(&join_rel(root, &m.path)?, MAX_MASTER_BYTES)?;
        if bytes.len() as u64 != m.bytes || sha256_hex(&bytes) != m.sha256 {
            return Err(format!("[BRAND_DRIFT] Master drift detected in '{}'. Run 'srx-brand sync --repo .'.", m.path));
        }
        if m.path == spec.master.path {
            let plate = decode_rgba8_png(&bytes, &m.path)?;
            qa_check_master_plate(&plate, &bytes, &spec)?;
        }
        verified += 1;
    }

    for g in &manifest.generated {
        check_no_symlink_ancestors(root, &g.path)?;
        let bytes = read_regular_bytes_capped(&join_rel(root, &g.path)?, MAX_MASTER_BYTES)?;
        if bytes.len() as u64 != g.bytes || sha256_hex(&bytes) != g.sha256 {
            return Err(format!("[BRAND_DRIFT] Asset drift detected in '{}'. Run 'srx-brand sync --repo .'.", g.path));
        }
        if g.path.ends_with(".svg") {
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| format!("[BRAND_SVG_SECURITY] Invalid UTF-8 in '{}': {e}.", g.path))?;
            validate_svg_security(&g.path, text, g.path.starts_with("brand/print/"), &spec.cut_contour)?;
            validate_svg_hex_palette(&g.path, text, &spec, &palette)?;
        } else {
            check_raster_chunks_by_ext(&g.path, &bytes)?;
            let (w, h) = image_dims_from_bytes(&g.path, &bytes)?;
            if w != g.width || h != g.height {
                return Err(format!("[BRAND_DRIFT] Dimension drift detected in '{}'.", g.path));
            }
            if g.path == "brand/assets/foundry-hero.jpg" {
                let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg)
                    .map_err(|e| format!("[BRAND_MASTER_QA] Cannot decode foundry-hero.jpg: {e}."))?
                    .to_rgb8();
                qa_check_derived_perimeter(&img, palette.bg_recessed, rim, &g.path)?;
            } else if g.path == "brand/assets/icon.jpg" {
                let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Jpeg)
                    .map_err(|e| format!("[BRAND_MASTER_QA] Cannot decode icon.jpg: {e}."))?
                    .to_rgb8();
                qa_check_derived_perimeter(&img, palette.bg_recessed, rim, &g.path)?;
                qa_check_icon_framing(&img, palette.bg_recessed, &spec)?;
            }
            if g.path == "brand/assets/social-preview.png" && bytes.len() as u64 >= SOCIAL_PREVIEW_MAX_BYTES {
                return Err(format!("[BRAND_CAP_EXCEEDED] '{}' exceeds {SOCIAL_PREVIEW_MAX_BYTES} B.", g.path));
            }
            if matches!(
                g.path.as_str(),
                "brand/assets/favicon-32x32.png" | "brand/assets/apple-touch-icon.png" | "brand/assets/favicon.ico"
            ) && (bytes.is_empty() || bytes.len() as u64 > FAVICON_HARD_CAP)
            {
                return Err(format!("[BRAND_CAP_EXCEEDED] '{}' exceeds {FAVICON_HARD_CAP} B.", g.path));
            }
        }
        verified += 1;
    }

    for c in &manifest.curated {
        check_no_symlink_ancestors(root, &c.path)?;
        let bytes = read_regular_bytes_capped(&join_rel(root, &c.path)?, MAX_MASTER_BYTES)?;
        if bytes.len() as u64 != c.bytes || sha256_hex(&bytes) != c.sha256 {
            return Err(format!("[BRAND_DRIFT] Curated asset drift in '{}'. Run 'srx-brand sync --repo .'.", c.path));
        }
        check_raster_chunks_by_ext(&c.path, &bytes)?;
        verified += 1;
    }

    verify_mirrors(root, &spec, &manifest)?;
    check_brand_doc_blocks(root, &manifest)?;
    let _ = verify_social_recipes_math_only(&spec)?;
    if spec.zone == Zone::Zone1 {
        check_zone1_airlock(root, &spec, &walked)?;
    }

    let _ = check_jpeg_markers;
    Ok(CheckSummary { schema_version: MANIFEST_SCHEMA_V2, pillar: spec.pillar, verified_count: verified })
}
