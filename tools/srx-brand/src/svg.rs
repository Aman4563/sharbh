//! Register A SVG plate substitution, security/print validation, hex checks, Zone-1 airlock, and doc sync markers.

use crate::fs_safe::{check_no_symlink_ancestors, join_rel, read_regular_bytes_capped, read_regular_utf8_capped, write_regular_atomic};
use crate::manifest::ManifestV2;
use crate::spec::{BrandSpec, SvgVariant, ThemePalette, Zone, Zone1Denylist, parse_zone1_denylist_yaml};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub const MAX_SVG_BYTES: u64 = 512 * 1024;
const MAX_TEXT_SCAN_BYTES: u64 = 2 * 1024 * 1024;
const MAX_BINARY_SCAN_BYTES: u64 = 32 * 1024 * 1024;

fn build_slot_map(spec: &BrandSpec, palette: &ThemePalette, variant: SvgVariant) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let bg_rec = ThemePalette::hex(palette.bg_recessed);
    let bg_can = ThemePalette::hex(palette.bg_canvas);
    let fg_pri = ThemePalette::hex(palette.fg_primary);
    let fg_mut = ThemePalette::hex(palette.fg_muted);
    let accent = ThemePalette::hex(palette.accent_primary);

    let (eff_bg, eff_canvas, eff_fg) = match variant {
        SvgVariant::Light | SvgVariant::PrintLight => (fg_pri.clone(), fg_pri.clone(), bg_rec.clone()),
        _ => (bg_rec.clone(), bg_can.clone(), fg_pri.clone()),
    };
    map.insert("bg_recessed".to_owned(), eff_bg);
    map.insert("bg_canvas".to_owned(), eff_canvas);
    map.insert("fg_primary".to_owned(), eff_fg);
    map.insert("fg_muted".to_owned(), fg_mut);
    map.insert("accent_primary".to_owned(), accent);
    map.insert("cut_contour".to_owned(), spec.cut_contour.clone());
    for (i, stop) in spec.artwork_stops.iter().enumerate() {
        map.insert(format!("stop_{i}"), stop.clone());
    }
    map
}

fn replace_attr_value(tag: &str, attr: &str, new_val: &str) -> String {
    let needle = format!("{attr}=\"");
    let Some(start) = tag.find(&needle) else {
        return tag.to_owned();
    };
    let val_start = start + needle.len();
    let Some(rel_end) = tag[val_start..].find('"') else {
        return tag.to_owned();
    };
    let mut out = String::with_capacity(tag.len() + new_val.len());
    out.push_str(&tag[..val_start]);
    out.push_str(new_val);
    out.push_str(&tag[val_start + rel_end..]);
    out
}

fn strip_data_slot_attr(tag: &str) -> String {
    let Some(start) = tag.find("data-slot=\"") else {
        return tag.to_owned();
    };
    let val_start = start + "data-slot=\"".len();
    let Some(rel_end) = tag[val_start..].find('"') else {
        return tag.to_owned();
    };
    let mut cut_start = start;
    while cut_start > 0 && tag.as_bytes()[cut_start - 1].is_ascii_whitespace() {
        cut_start -= 1;
    }
    let mut out = String::with_capacity(tag.len());
    out.push_str(&tag[..cut_start]);
    out.push_str(&tag[val_start + rel_end + 1..]);
    out
}

fn extract_attr_value<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let needle = format!("{attr}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

fn extract_svg_inner(svg: &str) -> Option<&str> {
    let svg_start = svg.find("<svg")?;
    let open_end = svg[svg_start..].find('>')? + svg_start + 1;
    let close_start = svg.rfind("</svg>")?;
    if open_end > close_start {
        return None;
    }
    Some(svg[open_end..close_start].trim())
}

fn wrap_mono_variant(rendered: &str, palette: &ThemePalette, spec: &BrandSpec, variant: SvgVariant) -> String {
    let Some(inner) = extract_svg_inner(rendered) else {
        return rendered.to_owned();
    };
    let bg_rec = ThemePalette::hex(palette.bg_recessed);
    let bg_can = ThemePalette::hex(palette.bg_canvas);
    let fg_pri = ThemePalette::hex(palette.fg_primary);
    let accent = ThemePalette::hex(palette.accent_primary);
    match variant {
        SvgVariant::Small if rendered.contains("currentColor") => {
            let body = inner.replace("currentColor", &fg_pri);
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 256 256\" width=\"256\" height=\"256\" role=\"img\" aria-label=\"Small optical mark\"><rect x=\"12\" y=\"12\" width=\"232\" height=\"232\" rx=\"54\" fill=\"{bg_can}\" stroke=\"{accent}\" stroke-width=\"4\" />{body}</svg>"
            )
        }
        SvgVariant::PrintDark if rendered.contains("currentColor") => {
            let body = inner.replace("currentColor", &fg_pri);
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 256 256\" width=\"256\" height=\"256\" role=\"img\" aria-label=\"Geometric emblem on dark substrate\">{body}</svg>"
            )
        }
        SvgVariant::PrintLight if rendered.contains("currentColor") => {
            let body = inner.replace("currentColor", &bg_rec);
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 256 256\" width=\"256\" height=\"256\" role=\"img\" aria-label=\"Geometric emblem on light substrate\">{body}</svg>"
            )
        }
        SvgVariant::PrintSticker if !rendered.contains("<g id=\"cut-contour\">") => {
            let body = inner.replace("currentColor", &fg_pri);
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 300 300\" width=\"300\" height=\"300\" role=\"img\" aria-label=\"Die-cut sticker artwork with bleed and cut contour\"><g id=\"artwork\"><rect x=\"10\" y=\"10\" width=\"280\" height=\"280\" rx=\"64\" fill=\"{bg_can}\" /><g transform=\"translate(22 22)\">{body}</g></g><g id=\"cut-contour\"><rect x=\"22\" y=\"22\" width=\"256\" height=\"256\" rx=\"54\" fill=\"none\" stroke=\"{}\" stroke-width=\"0.5\" /></g></svg>",
                spec.cut_contour
            )
        }
        _ => rendered.to_owned(),
    }
}

/// Substitutes `data-slot` colors into an SVG plate and normalizes line endings to LF.
pub fn render_svg_plate(
    plate_svg: &str,
    spec: &BrandSpec,
    palette: &ThemePalette,
    variant: SvgVariant,
) -> Result<String, String> {
    let slots = build_slot_map(spec, palette, variant);
    let normalized = plate_svg.replace("\r\n", "\n");
    let mut out = String::with_capacity(normalized.len());
    let mut pos = 0_usize;
    while let Some(open_rel) = normalized[pos..].find('<') {
        let open = pos + open_rel;
        out.push_str(&normalized[pos..open]);
        let Some(close_rel) = normalized[open..].find('>') else {
            out.push_str(&normalized[open..]);
            pos = normalized.len();
            break;
        };
        let close = open + close_rel + 1;
        let tag = &normalized[open..close];
        if let Some(slot_name) = extract_attr_value(tag, "data-slot") {
            let color = slots.get(slot_name).ok_or_else(|| {
                format!("[BRAND_SPEC_INVALID] Unknown SVG data-slot '{slot_name}'.")
            })?;
            let mut updated = tag.to_owned();
            for attr in ["fill", "stroke", "stop-color"] {
                if let Some(cur) = extract_attr_value(&updated, attr)
                    && cur.starts_with('#')
                {
                    updated = replace_attr_value(&updated, attr, color);
                }
            }
            updated = strip_data_slot_attr(&updated);
            out.push_str(&updated);
        } else {
            out.push_str(tag);
        }
        pos = close;
    }
    out.push_str(&normalized[pos..]);
    Ok(wrap_mono_variant(&out, palette, spec, variant))
}

fn has_tag(lower: &str, tag: &str) -> bool {
    let bytes = lower.as_bytes();
    let tb = tag.as_bytes();
    let mut i = 0_usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'/' {
                i = j + 1;
                continue;
            }
            let start = j;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b':' | b'_' | b'-'))
            {
                j += 1;
            }
            let raw = &bytes[start..j];
            let local = raw.iter().rposition(|&b| b == b':').map_or(raw, |p| &raw[p + 1..]);
            if local == tb
                && bytes.get(j).is_some_and(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>'))
            {
                return true;
            }
            i = j;
            continue;
        }
        i += 1;
    }
    false
}

fn has_attr(lower: &str, attr: &str) -> bool {
    let bytes = lower.as_bytes();
    let ab = attr.as_bytes();
    let mut i = 0_usize;
    while i + ab.len() <= bytes.len() {
        if &bytes[i..i + ab.len()] == ab && i > 0 && bytes[i - 1].is_ascii_whitespace() {
            let mut j = i + ab.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if bytes.get(j) == Some(&b'=') {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn has_event_handler(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut i = 0_usize;
    while i + 4 < bytes.len() {
        if bytes[i].is_ascii_whitespace() && &bytes[i + 1..i + 3] == b"on" {
            let mut j = i + 3;
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j > start {
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if bytes.get(j) == Some(&b'=') {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

fn is_valid_color_attr(val: &str, is_print: bool) -> bool {
    let t = val.trim();
    if t == "none" || t == "currentColor" {
        return true;
    }
    if t.starts_with("url(#") && t.ends_with(')') {
        return !is_print;
    }
    t.len() == 7 && t.starts_with('#') && t[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn validate_color_attrs(rel: &str, content: &str, is_print: bool) -> Result<(), String> {
    let mut pos = 0_usize;
    while let Some(open_rel) = content[pos..].find('<') {
        let open = pos + open_rel;
        let Some(close_rel) = content[open..].find('>') else { break };
        let close = open + close_rel + 1;
        let tag = &content[open..close];
        for attr in ["fill", "stroke", "stop-color", "color"] {
            if let Some(val) = extract_attr_value(tag, attr)
                && !is_valid_color_attr(val, is_print)
            {
                return Err(format!(
                    "[BRAND_SVG_SECURITY] '{rel}' uses disallowed non-hex {attr}=\"{val}\"."
                ));
            }
        }
        pos = close;
    }
    Ok(())
}

/// Validates SVG security parity with `validate.rs` plus brand plate and print flatness rules.
pub fn validate_svg_security(rel: &str, content: &str, is_print: bool, cut_contour: &str) -> Result<(), String> {
    if content.len() as u64 > MAX_SVG_BYTES {
        return Err(format!("[BRAND_CAP_EXCEEDED] SVG '{rel}' exceeds {MAX_SVG_BYTES} B."));
    }
    let trimmed = content.trim();
    let has_open = trimmed.starts_with("<svg") || (trimmed.starts_with("<?xml") && trimmed.contains("<svg"));
    if !has_open || !trimmed.ends_with("</svg>") {
        return Err(format!("[BRAND_SVG_SECURITY] Invalid SVG wrapper in '{rel}'."));
    }
    let lower = trimmed.to_ascii_lowercase();
    for bad in [
        "<script", "<!doctype", "<!entity", "<!element", "<![cdata[", "<?xml-stylesheet",
        "<foreignobject", "javascript:", "vbscript:", "data:", "https://",
    ] {
        if lower.contains(bad) {
            return Err(format!("[BRAND_SVG_SECURITY] Forbidden construct '{bad}' in '{rel}'."));
        }
    }
    for tag in [
        "script", "iframe", "object", "embed", "foreignobject", "animate",
        "animatetransform", "animatemotion", "animatecolor", "set", "use", "image", "text",
    ] {
        if has_tag(&lower, tag) {
            return Err(format!("[BRAND_SVG_SECURITY] Forbidden element '<{tag}>' in '{rel}'."));
        }
    }
    if has_attr(&lower, "srcdoc") || has_event_handler(&lower) || has_attr(&lower, "data-slot") {
        return Err(format!("[BRAND_SVG_SECURITY] Forbidden or unresolved attribute in '{rel}'."));
    }
    if lower.contains("<style") && (lower.contains("url(") || lower.contains("@import")) {
        return Err(format!("[BRAND_SVG_SECURITY] Forbidden <style> url() or @import in '{rel}'."));
    }
    let cleaned_http = lower
        .replace("http://www.w3.org/2000/svg", "")
        .replace("http://www.w3.org/1999/xlink", "");
    if cleaned_http.contains("http://") || lower.contains("=\"//") || lower.contains("='//") {
        return Err(format!("[BRAND_SVG_SECURITY] Forbidden external URL in '{rel}'."));
    }
    validate_color_attrs(rel, trimmed, is_print)?;

    if is_print {
        for forbidden in [
            "<lineargradient", "<radialgradient", "opacity=", "fill-opacity",
            "stroke-opacity", "<filter", "mix-blend-mode", "<mask", "transparent", "url(#",
        ] {
            if lower.contains(forbidden) {
                return Err(format!(
                    "[BRAND_SVG_SECURITY] Print SVG '{rel}' violates flatness rule ('{forbidden}')."
                ));
            }
        }
        if rel.ends_with("sticker-diecut.svg") {
            if !trimmed.contains("<g id=\"artwork\">") || !trimmed.contains("<g id=\"cut-contour\">") {
                return Err(format!(
                    "[BRAND_SVG_SECURITY] '{rel}' must contain <g id=\"artwork\"> and <g id=\"cut-contour\">."
                ));
            }
            if !trimmed.to_ascii_uppercase().contains(&cut_contour.to_ascii_uppercase()) {
                return Err(format!(
                    "[BRAND_SVG_SECURITY] '{rel}' missing cut-contour color '{cut_contour}'."
                ));
            }
        }
    }
    Ok(())
}

/// Validates every `#RRGGBB` literal in `content` belongs to the palette, `artwork_stops`, or `cut_contour`.
pub fn validate_svg_hex_palette(
    rel: &str,
    content: &str,
    spec: &BrandSpec,
    palette: &ThemePalette,
) -> Result<(), String> {
    let mut allowed: HashSet<String> = palette.all_hexes().into_iter().collect();
    for s in &spec.artwork_stops {
        allowed.insert(s.to_ascii_uppercase());
    }
    allowed.insert(spec.cut_contour.to_ascii_uppercase());
    let bytes = content.as_bytes();
    let mut i = 0_usize;
    while i + 6 < bytes.len() {
        if bytes[i] == b'#' {
            let slice = &bytes[i + 1..i + 7];
            let all_hex = slice.iter().all(u8::is_ascii_hexdigit);
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let after_ok = i + 7 == bytes.len() || !bytes[i + 7].is_ascii_alphanumeric();
            if all_hex && prev_ok && after_ok {
                let candidate = format!("#{}", content[i + 1..i + 7].to_ascii_uppercase());
                if !allowed.contains(&candidate) {
                    return Err(format!(
                        "[BRAND_HEX_DRIFT] '{rel}' contains unlisted color '{candidate}'."
                    ));
                }
                i += 7;
                continue;
            }
        }
        i += 1;
    }
    Ok(())
}

fn contains_zone1_term(haystack: &str, term: &str, exempt_prefixes: &[String]) -> bool {
    let lower_h = haystack.to_ascii_lowercase();
    let lower_t = term.to_ascii_lowercase();
    if lower_t.is_empty() {
        return false;
    }
    let mut start = 0_usize;
    while let Some(rel) = lower_h[start..].find(&lower_t) {
        let idx = start + rel;
        let end = idx + lower_t.len();
        let before = idx.checked_sub(1).and_then(|p| lower_h.as_bytes().get(p).copied());
        let after = lower_h.as_bytes().get(end).copied();
        let prev_boundary = before.is_none_or(|b| !b.is_ascii_alphanumeric());
        let next_boundary = after.is_none_or(|b| !b.is_ascii_alphanumeric());
        if prev_boundary && next_boundary {
            let token_start = lower_h[..idx]
                .rfind(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                .map_or(0, |p| p + 1);
            let token = &lower_h[token_start..end];
            if !exempt_prefixes.iter().any(|p| token.starts_with(&p.to_ascii_lowercase())) {
                return true;
            }
        }
        start = end;
    }
    false
}

fn scan_text_for_zone1(rel: &str, text: &str, deny: &Zone1Denylist) -> Result<(), String> {
    let lower = text.to_ascii_lowercase();
    for term in deny.zone2_banned.iter().chain(deny.rust_brand_banned.iter()) {
        if contains_zone1_term(&lower, term, &deny.exempt_prefixes) {
            return Err(format!("[BRAND_ZONE1] '{rel}' matches banned Zone-1 term '{term}'."));
        }
    }
    for url in &deny.legacy_urls {
        if lower.contains(&url.to_ascii_lowercase()) {
            return Err(format!("[BRAND_ZONE1] '{rel}' contains banned legacy URL '{url}'."));
        }
    }
    if contains_zone1_term(text, "cvd", &deny.exempt_prefixes) && !lower.contains("color-vision deficiency") {
        return Err(format!(
            "[BRAND_ZONE1] '{rel}' contains bare 'CVD' without 'color-vision deficiency'."
        ));
    }
    Ok(())
}

/// Scans Zone-1 repository specs, manifests, plates, SVGs, docs, and raster ASCII metadata.
pub fn check_zone1_airlock(
    repo_root: &Path,
    spec: &BrandSpec,
    walked_files: &[String],
) -> Result<(), String> {
    if spec.zone != Zone::Zone1 {
        return Ok(());
    }
    let deny_rel = spec.zone1_denylist.as_deref().ok_or_else(|| {
        "[BRAND_SPEC_INVALID] zone1 requires zone1_denylist.".to_owned()
    })?;
    check_no_symlink_ancestors(repo_root, deny_rel)?;
    let deny_text = read_regular_utf8_capped(&join_rel(repo_root, deny_rel)?, 64 * 1024)?;
    let deny = parse_zone1_denylist_yaml(&deny_text)?;

    for rel in walked_files {
        if rel == deny_rel {
            continue;
        }
        let path = join_rel(repo_root, rel)?;
        if rel.ends_with(".svg") || rel.ends_with(".md") || rel.ends_with(".yaml") || rel.ends_with(".toml") {
            let text = read_regular_utf8_capped(&path, MAX_TEXT_SCAN_BYTES)?;
            scan_text_for_zone1(rel, &text, &deny)?;
        } else if rel.ends_with(".png") || rel.ends_with(".jpg") || rel.ends_with(".jpeg") || rel.ends_with(".gif") {
            let bytes = read_regular_bytes_capped(&path, MAX_BINARY_SCAN_BYTES)?;
            let mut run = String::new();
            for &b in &bytes {
                if (0x20..=0x7E).contains(&b) {
                    run.push(b as char);
                } else if run.len() >= 8 {
                    scan_text_for_zone1(rel, &run, &deny)?;
                    run.clear();
                } else {
                    run.clear();
                }
            }
            if run.len() >= 8 {
                scan_text_for_zone1(rel, &run, &deny)?;
            }
        }
    }
    Ok(())
}

fn replace_marker_block(text: &str, id: &str, body: &str, rel: &str) -> Result<String, String> {
    let start_tag = format!("<!-- srx:brand:start:{id} -->");
    let end_tag = format!("<!-- srx:brand:end:{id} -->");
    let Some(s_idx) = text.find(&start_tag) else {
        return Err(format!("[BRAND_SPEC_INVALID] '{rel}' missing marker '{start_tag}'."));
    };
    if text[s_idx + start_tag.len()..].contains(&start_tag) {
        return Err(format!("[BRAND_SPEC_INVALID] '{rel}' has duplicate marker '{start_tag}'."));
    }
    let after_start = s_idx + start_tag.len();
    let Some(e_rel) = text[after_start..].find(&end_tag) else {
        return Err(format!("[BRAND_SPEC_INVALID] '{rel}' missing marker '{end_tag}'."));
    };
    let e_idx = after_start + e_rel;
    let mut out = String::with_capacity(text.len() + body.len());
    out.push_str(&text[..after_start]);
    out.push('\n');
    out.push_str(body.trim_end());
    out.push('\n');
    out.push_str(&text[e_idx..]);
    Ok(out)
}

fn parse_social_existing_cols(text: &str) -> HashMap<String, (String, String)> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let t = line.trim();
        if !t.starts_with('|') {
            continue;
        }
        let cols: Vec<&str> = t.split('|').map(str::trim).collect();
        if cols.len() >= 5 && cols[1].contains("brand/social/") {
            let key = cols[1].trim_matches('`').to_owned();
            map.insert(key, (cols[3].to_owned(), cols[4].to_owned()));
        }
    }
    map
}

fn render_table_for_marker(id: &str, existing: &str, m: &ManifestV2) -> String {
    match id {
        "inventory_assets" => {
            let mut s = String::from("| Path | Size | Bytes | SHA-256 |\n| :--- | :--- | ---: | :--- |\n");
            for e in m.generated.iter().filter(|e| e.path.starts_with("brand/assets/")) {
                let dim = match (e.width, e.height) {
                    (Some(w), Some(h)) => format!("{w}x{h}"),
                    _ => "vector".to_owned(),
                };
                s.push_str(&format!("| `{}` | {dim} | {} | `{}` |\n", e.path, e.bytes, &e.sha256[..12]));
            }
            s
        }
        "inventory_print" => {
            let mut s = String::from("| Path | Bytes | SHA-256 |\n| :--- | ---: | :--- |\n");
            for e in m.generated.iter().filter(|e| e.path.starts_with("brand/print/")) {
                s.push_str(&format!("| `{}` | {} | `{}` |\n", e.path, e.bytes, &e.sha256[..12]));
            }
            s
        }
        "inventory_social" => {
            let prev = parse_social_existing_cols(existing);
            let mut s = String::from("| Path | Size | Channel Key | Register | Bytes |\n| :--- | :--- | :--- | :--- | ---: |\n");
            for e in m.generated.iter().filter(|e| e.path.starts_with("brand/social/")) {
                let dim = match (e.width, e.height) {
                    (Some(w), Some(h)) => format!("{w}x{h}"),
                    _ => "—".to_owned(),
                };
                let (chan, reg) = prev
                    .get(&e.path)
                    .cloned()
                    .unwrap_or_else(|| ("active".to_owned(), "A".to_owned()));
                s.push_str(&format!("| `{}` | {dim} | {chan} | {reg} | {} |\n", e.path, e.bytes));
            }
            s
        }
        "inventory_wallpapers" => {
            let mut s = String::from("| Path | Class | Size | Bytes |\n| :--- | :--- | :--- | ---: |\n");
            for e in m.generated.iter().filter(|e| e.path.starts_with("brand/wallpapers/")) {
                let dim = match (e.width, e.height) {
                    (Some(w), Some(h)) => format!("{w}x{h}"),
                    _ => "—".to_owned(),
                };
                s.push_str(&format!("| `{}` | generated | {dim} | {} |\n", e.path, e.bytes));
            }
            for e in m.curated.iter().filter(|e| e.path.starts_with("brand/wallpapers/")) {
                let dim = match (e.width, e.height) {
                    (Some(w), Some(h)) => format!("{w}x{h}"),
                    _ => "—".to_owned(),
                };
                s.push_str(&format!("| `{}` | curated | {dim} | {} |\n", e.path, e.bytes));
            }
            s
        }
        _ => String::new(),
    }
}

const BRAND_DOC_MARKERS: &[(&str, &str)] = &[
    ("brand/ICONOGRAPHY.md", "inventory_assets"),
    ("brand/print/README.md", "inventory_print"),
    ("brand/social/README.md", "inventory_social"),
    ("brand/wallpapers/README.md", "inventory_wallpapers"),
];

/// Updates `<!-- srx:brand:start:<id> -->` blocks in existing docs, failing on missing markers.
pub fn sync_brand_doc_blocks(repo_root: &Path, manifest: &ManifestV2) -> Result<usize, String> {
    let mut updated_count = 0_usize;
    for &(rel, id) in BRAND_DOC_MARKERS {
        let path = join_rel(repo_root, rel)?;
        if !path.exists() {
            continue;
        }
        check_no_symlink_ancestors(repo_root, rel)?;
        let current = read_regular_utf8_capped(&path, MAX_TEXT_SCAN_BYTES)?;
        let body = render_table_for_marker(id, &current, manifest);
        let updated = replace_marker_block(&current, id, &body, rel)?;
        if updated != current {
            write_regular_atomic(repo_root, rel, updated.as_bytes())?;
            updated_count += 1;
        }
    }
    Ok(updated_count)
}

/// Validates `<!-- srx:brand:start:<id> -->` markers exist and match rendered tables on existing docs.
pub fn check_brand_doc_blocks(repo_root: &Path, manifest: &ManifestV2) -> Result<(), String> {
    for &(rel, id) in BRAND_DOC_MARKERS {
        let path = join_rel(repo_root, rel)?;
        if !path.exists() {
            continue;
        }
        check_no_symlink_ancestors(repo_root, rel)?;
        let current = read_regular_utf8_capped(&path, MAX_TEXT_SCAN_BYTES)?;
        let body = render_table_for_marker(id, &current, manifest);
        let expected = replace_marker_block(&current, id, &body, rel)?;
        if expected != current {
            return Err(format!(
                "[BRAND_DRIFT] Doc sync block '{id}' in '{rel}' is stale. Run 'srx-brand sync --repo .'."
            ));
        }
    }
    Ok(())
}
