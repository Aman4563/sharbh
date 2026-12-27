//! Bounded untrusted SVG preview rasterizer for `srx-webview` (`--mode media`).
//!
//! Uses `resvg` with `system-fonts` disabled and a bundled clean-room in-memory `srx-font`
//! TTF fallback so untrusted SVGs never trigger network requests, local file reads,
//! DTD/entity expansion, scripts, foreignObjects, or system font enumeration.

use crate::image_preview::RasterPreviewOutput;
use crate::types::WebviewError;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{ImageHrefResolver, Options, Tree, fontdb};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

/// Hard maximum untrusted SVG input size (`1 MiB`).
pub const MAX_SVG_INPUT_BYTES: usize = 1024 * 1024;
/// Hard maximum rendered SVG width or height in pixels (`2048 px`).
pub const MAX_SVG_RENDER_DIM: u32 = 2048;
/// Hard maximum decoded RGBA8 buffer size (`16 MiB`, matching `MAX_RASTER_RGBA_BYTES`).
pub const MAX_SVG_RGBA_BYTES: usize = 16 * 1024 * 1024;
/// Hard maximum element count accepted in an untrusted SVG.
pub const MAX_SVG_ELEMENTS: usize = 8_192;
/// Hard maximum `<use>` elements accepted in an untrusted SVG.
pub const MAX_SVG_USE_ELEMENTS: usize = 64;
/// Hard maximum `<filter>` elements accepted in an untrusted SVG.
pub const MAX_SVG_FILTER_ELEMENTS: usize = 16;
/// Hard maximum `<fe*>` filter primitive elements accepted in an untrusted SVG.
pub const MAX_SVG_FILTER_PRIMITIVES: usize = 64;
/// Hard maximum nested `<use>` reference depth.
pub const MAX_SVG_USE_DEPTH: usize = 4;
/// Hard maximum total expanded `<use>` instances.
pub const MAX_SVG_USE_EXPANDED_INSTANCES: usize = 256;
/// Hard maximum intrinsic SVG width or height in user units.
pub const MAX_SVG_INTRINSIC_DIM: f32 = 65_536.0;

const BUNDLED_FONT_FAMILY: &str = "Sharbh Sans";

static BUNDLED_FONTDB: OnceLock<Arc<fontdb::Database>> = OnceLock::new();

fn bundled_fontdb() -> Arc<fontdb::Database> {
    Arc::clone(BUNDLED_FONTDB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        let mut glyphs = vec![srx_font::latin::build_notdef(srx_font::FontWeight::Regular)];
        glyphs.extend(srx_font::latin::build_latin_and_symbols(
            srx_font::FontWeight::Regular,
            srx_font::FontStyle::Upright,
            srx_font::GlyphMetricMode::Proportional,
        ));
        let meta = srx_font::FontMetadata {
            family: BUNDLED_FONT_FAMILY.to_owned(),
            subfamily: "Regular".to_owned(),
            full_name: "Sharbh Sans Regular".to_owned(),
            postscript_name: "SharbhSans-Regular".to_owned(),
            unique_id: "SharbhSans-Regular".to_owned(),
            version_str: "Version 0.001".to_owned(),
            weight_class: 400,
            is_italic: false,
            is_fixed_pitch: false,
            panose_proportion: 3,
            copyright: "Sharbh".to_owned(),
            manufacturer: "Sharbh".to_owned(),
            designer: "Sharbh".to_owned(),
            description: "Bundled SVG fallback font".to_owned(),
            vendor_url: "https://sharbh.dev".to_owned(),
            license_desc: "Apache-2.0".to_owned(),
            license_url: "https://www.apache.org/licenses/LICENSE-2.0".to_owned(),
        };
        if let Ok(ttf_bytes) = srx_font::build_ttf(&meta, &glyphs, &[], &[]) {
            db.load_font_data(ttf_bytes);
            db.set_sans_serif_family(BUNDLED_FONT_FAMILY);
            db.set_serif_family(BUNDLED_FONT_FAMILY);
            db.set_monospace_family(BUNDLED_FONT_FAMILY);
        }
        Arc::new(db)
    }))
}

fn contains_inline_event_handler(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut i = 0usize;
    while i + 4 < bytes.len() {
        let is_delim = bytes[i].is_ascii_whitespace() || matches!(bytes[i], b'/' | b'"' | b'\'');
        if is_delim && bytes[i + 1] == b'o' && bytes[i + 2] == b'n' {
            let mut j = i + 3;
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j > start {
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'=' {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

fn decode_numeric_char_refs(input: &str) -> Result<String, WebviewError> {
    let mut out = String::with_capacity(input.len());
    let mut pos = 0usize;
    while let Some(rel_amp) = input[pos..].find('&') {
        let amp = pos + rel_amp;
        out.push_str(&input[pos..amp]);
        let rest = &input[amp..];
        if let Some(after_hash) = rest.strip_prefix("&#") {
            let (radix, digits_start) = match after_hash.as_bytes().first().copied() {
                Some(b'x' | b'X') => (16, 1),
                _ => (10, 0),
            };
            let candidate = &after_hash[digits_start..];
            if let Some(semi) = candidate.find(';')
                && semi > 0
                && semi <= 8
            {
                let num_str = &candidate[..semi];
                let ok_digits = match radix {
                    16 => num_str.bytes().all(|b| b.is_ascii_hexdigit()),
                    _ => num_str.bytes().all(|b| b.is_ascii_digit()),
                };
                if ok_digits && let Ok(code) = u32::from_str_radix(num_str, radix) {
                    if code == 0 {
                        return Err(WebviewError::ImageRejected(
                            "SVG payload contains NUL character reference".to_owned(),
                        ));
                    }
                    if let Some(ch) = char::from_u32(code) {
                        out.push(ch);
                        pos = amp + 2 + digits_start + semi + 1;
                        continue;
                    }
                }
            }
        }
        out.push('&');
        pos = amp + 1;
    }
    out.push_str(&input[pos..]);
    Ok(out)
}

fn validate_svg_processing_instructions(text: &str) -> Result<(), WebviewError> {
    let mut pos = 0usize;
    let mut seen_xml_decl = false;
    while pos < text.len() {
        let rest = &text[pos..];
        if let Some(after_comment) = rest.strip_prefix("<!--") {
            let end = after_comment.find("-->").ok_or_else(|| {
                WebviewError::ImageRejected("unterminated XML comment in SVG".to_owned())
            })?;
            pos += 4 + end + 3;
            continue;
        }
        if let Some(after_cdata) = rest.strip_prefix("<![CDATA[") {
            let end = after_cdata.find("]]>").ok_or_else(|| {
                WebviewError::ImageRejected("unterminated CDATA section in SVG".to_owned())
            })?;
            pos += 9 + end + 3;
            continue;
        }
        if rest.starts_with("<?") {
            let before = text[..pos].trim_start_matches('\u{FEFF}').trim();
            let is_xml_decl = rest.len() >= 6
                && rest[..5].eq_ignore_ascii_case("<?xml")
                && rest.as_bytes()[5].is_ascii_whitespace();
            if seen_xml_decl || !before.is_empty() || !is_xml_decl {
                return Err(WebviewError::ImageRejected(
                    "forbidden XML processing instruction in SVG".to_owned(),
                ));
            }
            let close = rest.find("?>").ok_or_else(|| {
                WebviewError::ImageRejected("unterminated XML declaration in SVG".to_owned())
            })?;
            seen_xml_decl = true;
            pos += close + 2;
            continue;
        }
        let next_lt = rest.as_bytes()[1..]
            .iter()
            .position(|&b| b == b'<')
            .map_or(rest.len(), |idx| idx + 1);
        pos += next_lt;
    }
    Ok(())
}

fn extract_tag_attr(attrs: &str, wanted_names: &[&str]) -> Option<String> {
    let bytes = attrs.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'/' {
            break;
        }
        let name_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        let name = &attrs[name_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let val = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            let val_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            let v = &attrs[val_start..i];
            if i < bytes.len() {
                i += 1;
            }
            v
        } else {
            let val_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'/' {
                i += 1;
            }
            &attrs[val_start..i]
        };
        if wanted_names.iter().any(|w| name.eq_ignore_ascii_case(w)) {
            return Some(val.to_owned());
        }
    }
    None
}

fn find_tag_end(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let mut quote: Option<u8> = None;
    for (idx, &b) in bytes.iter().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(idx),
            None => {}
        }
    }
    None
}

fn check_use_graph_node(
    target: &str,
    edges: &BTreeMap<String, Vec<String>>,
    visiting: &mut BTreeSet<String>,
    memo: &mut BTreeMap<String, usize>,
    depth: usize,
) -> Result<usize, WebviewError> {
    if depth > MAX_SVG_USE_DEPTH {
        return Err(WebviewError::ImageRejected(
            "SVG <use> nesting depth exceeds cap".to_owned(),
        ));
    }
    if visiting.contains(target) {
        return Err(WebviewError::ImageRejected(
            "SVG <use> reference cycle is forbidden".to_owned(),
        ));
    }
    if let Some(&cached) = memo.get(target) {
        return Ok(cached);
    }
    let Some(children) = edges.get(target) else {
        return Ok(1);
    };
    visiting.insert(target.to_owned());
    let mut total = 1usize;
    for child in children {
        let sub = check_use_graph_node(child, edges, visiting, memo, depth + 1)?;
        total = total.saturating_add(sub);
        if total > MAX_SVG_USE_EXPANDED_INSTANCES {
            return Err(WebviewError::ImageRejected(
                "SVG <use> expansion exceeds instance cap".to_owned(),
            ));
        }
    }
    visiting.remove(target);
    memo.insert(target.to_owned(), total);
    Ok(total)
}

fn validate_svg_structure_bounds(text: &str) -> Result<(), WebviewError> {
    let mut element_count = 0usize;
    let mut use_count = 0usize;
    let mut filter_count = 0usize;
    let mut fe_prim_count = 0usize;
    let mut open_ids: Vec<Option<String>> = Vec::new();
    let mut use_edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut root_uses: Vec<String> = Vec::new();

    let mut pos = 0usize;
    while let Some(rel_lt) = text[pos..].find('<') {
        let lt = pos + rel_lt;
        let rest = &text[lt..];
        if let Some(after_comment) = rest.strip_prefix("<!--") {
            let end = after_comment.find("-->").ok_or_else(|| {
                WebviewError::ImageRejected("unterminated XML comment in SVG".to_owned())
            })?;
            pos = lt + 4 + end + 3;
            continue;
        }
        if let Some(after_cdata) = rest.strip_prefix("<![CDATA[") {
            let end = after_cdata.find("]]>").ok_or_else(|| {
                WebviewError::ImageRejected("unterminated CDATA section in SVG".to_owned())
            })?;
            pos = lt + 9 + end + 3;
            continue;
        }
        if rest.starts_with("<?") {
            let end = rest.find("?>").ok_or_else(|| {
                WebviewError::ImageRejected("unterminated XML processing instruction".to_owned())
            })?;
            pos = lt + end + 2;
            continue;
        }
        if rest.starts_with("<!") {
            return Err(WebviewError::ImageRejected(
                "XML declarations are forbidden in SVG".to_owned(),
            ));
        }
        let end = find_tag_end(rest)
            .ok_or_else(|| WebviewError::ImageRejected("unterminated XML tag in SVG".to_owned()))?;
        let inner = rest[1..end].trim();
        pos = lt + end + 1;
        if inner.is_empty() {
            continue;
        }
        if inner.starts_with('/') {
            let _ = open_ids.pop();
            continue;
        }
        let self_closing = inner.ends_with('/');
        let tag_body = inner.trim_end_matches('/');
        let name_end = tag_body
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(tag_body.len());
        let raw_name = &tag_body[..name_end];
        let attrs = &tag_body[name_end..];
        let local = raw_name
            .rsplit_once(':')
            .map_or(raw_name, |(_, l)| l)
            .to_ascii_lowercase();

        element_count = element_count.saturating_add(1);
        if element_count > MAX_SVG_ELEMENTS {
            return Err(WebviewError::ImageRejected(
                "SVG element count exceeds cap".to_owned(),
            ));
        }
        if local == "set" {
            return Err(WebviewError::ImageRejected(
                "SVG SMIL set elements are forbidden".to_owned(),
            ));
        }
        if local == "filter" {
            filter_count = filter_count.saturating_add(1);
            if filter_count > MAX_SVG_FILTER_ELEMENTS {
                return Err(WebviewError::ImageRejected(
                    "SVG filter count exceeds cap".to_owned(),
                ));
            }
        } else if local.starts_with("fe") && local != "fepointlight" && local != "fedistantlight" {
            fe_prim_count = fe_prim_count.saturating_add(1);
            if fe_prim_count > MAX_SVG_FILTER_PRIMITIVES {
                return Err(WebviewError::ImageRejected(
                    "SVG filter primitive count exceeds cap".to_owned(),
                ));
            }
        }

        let elem_id = extract_tag_attr(attrs, &["id"]).filter(|s| !s.is_empty());
        if local == "use" {
            use_count = use_count.saturating_add(1);
            if use_count > MAX_SVG_USE_ELEMENTS {
                return Err(WebviewError::ImageRejected(
                    "SVG <use> element count exceeds cap".to_owned(),
                ));
            }
            if let Some(raw_href) = extract_tag_attr(attrs, &["href", "xlink:href"]) {
                let decoded_href = decode_numeric_char_refs(&raw_href)?;
                let trimmed = decoded_href.trim();
                let Some(target) = trimmed.strip_prefix('#').filter(|t| !t.is_empty()) else {
                    return Err(WebviewError::ImageRejected(
                        "SVG <use> href must reference a local #id".to_owned(),
                    ));
                };
                if let Some(container_id) = open_ids.iter().rev().flatten().next() {
                    use_edges
                        .entry(container_id.clone())
                        .or_default()
                        .push(target.to_owned());
                } else {
                    root_uses.push(target.to_owned());
                }
            }
        }

        if !self_closing {
            open_ids.push(elem_id);
        }
    }

    let mut memo: BTreeMap<String, usize> = BTreeMap::new();
    let mut visiting: BTreeSet<String> = BTreeSet::new();
    let mut total_expanded = 0usize;
    for target in &root_uses {
        let count = check_use_graph_node(target, &use_edges, &mut visiting, &mut memo, 1)?;
        total_expanded = total_expanded.saturating_add(count);
        if total_expanded > MAX_SVG_USE_EXPANDED_INSTANCES {
            return Err(WebviewError::ImageRejected(
                "SVG <use> expansion exceeds instance cap".to_owned(),
            ));
        }
    }
    for container in use_edges.keys() {
        let _ = check_use_graph_node(container, &use_edges, &mut visiting, &mut memo, 0)?;
    }
    Ok(())
}

fn validate_untrusted_svg(svg_bytes: &[u8]) -> Result<(), WebviewError> {
    if svg_bytes.is_empty() || svg_bytes.len() > MAX_SVG_INPUT_BYTES {
        return Err(WebviewError::ImageRejected(format!(
            "SVG byte length must be 1..={MAX_SVG_INPUT_BYTES}"
        )));
    }
    if svg_bytes.contains(&0) {
        return Err(WebviewError::ImageRejected(
            "SVG payload contains embedded NUL byte".to_owned(),
        ));
    }
    let text = std::str::from_utf8(svg_bytes)
        .map_err(|_| WebviewError::ImageRejected("SVG payload must be valid UTF-8".to_owned()))?;
    let lower = text.to_ascii_lowercase();
    if !lower.contains("<svg") {
        return Err(WebviewError::ImageRejected(
            "SVG payload missing <svg root element".to_owned(),
        ));
    }
    validate_svg_processing_instructions(text)?;
    let decoded = decode_numeric_char_refs(text)?.to_ascii_lowercase();
    let compact_decoded: String = decoded
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();

    const FORBIDDEN_SUBSTRINGS: &[(&str, &str)] = &[
        ("<!entity", "XML entity declarations are forbidden"),
        ("<!doctype", "XML DOCTYPE declarations are forbidden"),
        ("<!attlist", "XML ATTLIST declarations are forbidden"),
        ("<!element", "XML ELEMENT declarations are forbidden"),
        ("<!notation", "XML NOTATION declarations are forbidden"),
        (
            "<?xml-stylesheet",
            "XML stylesheet processing instructions are forbidden",
        ),
        (
            "<?import",
            "XML import processing instructions are forbidden",
        ),
        ("<script", "SVG script elements are forbidden"),
        ("</script", "SVG script elements are forbidden"),
        (":script", "namespaced SVG script elements are forbidden"),
        ("<foreignobject", "SVG foreignObject elements are forbidden"),
        (
            ":foreignobject",
            "namespaced SVG foreignObject elements are forbidden",
        ),
        ("<iframe", "SVG iframe elements are forbidden"),
        (":iframe", "namespaced SVG iframe elements are forbidden"),
        ("<embed", "SVG embed elements are forbidden"),
        ("<object", "SVG object elements are forbidden"),
        ("<applet", "SVG applet elements are forbidden"),
        ("<animate", "SVG SMIL animate elements are forbidden"),
        ("<feimage", "SVG feImage elements are forbidden"),
        (":feimage", "namespaced SVG feImage elements are forbidden"),
        ("javascript:", "javascript: URIs are forbidden in SVG"),
        ("vbscript:", "vbscript: URIs are forbidden in SVG"),
        (
            "http://",
            "external http:// references are forbidden in SVG",
        ),
        (
            "https://",
            "external https:// references are forbidden in SVG",
        ),
        ("file://", "local file:// references are forbidden in SVG"),
        ("ftp://", "external ftp:// references are forbidden in SVG"),
        ("data:image/svg", "nested SVG data URIs are forbidden"),
        ("data:text/html", "HTML data URIs are forbidden in SVG"),
        (
            "data:application/",
            "application data URIs are forbidden in SVG",
        ),
        ("xlink:href=\"http", "external xlink:href is forbidden"),
        ("xlink:href='http", "external xlink:href is forbidden"),
        ("xlink:href=\"file", "local file xlink:href is forbidden"),
        ("xlink:href='file", "local file xlink:href is forbidden"),
        (
            "xlink:href=\"//",
            "protocol-relative xlink:href is forbidden",
        ),
        (
            "xlink:href='//",
            "protocol-relative xlink:href is forbidden",
        ),
        ("href=\"http", "external href is forbidden"),
        ("href='http", "external href is forbidden"),
        ("href=\"file", "local file href is forbidden"),
        ("href='file", "local file href is forbidden"),
        ("href=\"//", "protocol-relative href is forbidden"),
        ("href='//", "protocol-relative href is forbidden"),
        ("url(http", "external CSS url() is forbidden"),
        ("url(\"http", "external CSS url() is forbidden"),
        ("url('http", "external CSS url() is forbidden"),
        ("url(file", "local file CSS url() is forbidden"),
        ("url(\"file", "local file CSS url() is forbidden"),
        ("url('file", "local file CSS url() is forbidden"),
        ("url(//", "protocol-relative CSS url() is forbidden"),
        ("url(\"//", "protocol-relative CSS url() is forbidden"),
        ("url('//", "protocol-relative CSS url() is forbidden"),
        ("url(\"data:image/svg", "nested SVG CSS url() is forbidden"),
        ("url('data:image/svg", "nested SVG CSS url() is forbidden"),
    ];
    for &(needle, reason) in FORBIDDEN_SUBSTRINGS {
        if lower.contains(needle) || decoded.contains(needle) {
            return Err(WebviewError::ImageRejected(reason.to_owned()));
        }
    }
    const COMPACT_URI_NEEDLES: &[(&str, &str)] = &[
        ("javascript:", "javascript: URIs are forbidden in SVG"),
        ("vbscript:", "vbscript: URIs are forbidden in SVG"),
        (
            "http://",
            "external http:// references are forbidden in SVG",
        ),
        (
            "https://",
            "external https:// references are forbidden in SVG",
        ),
        ("file://", "local file:// references are forbidden in SVG"),
        ("ftp://", "external ftp:// references are forbidden in SVG"),
        ("data:image/svg", "nested SVG data URIs are forbidden"),
        ("data:text/html", "HTML data URIs are forbidden in SVG"),
        (
            "data:application/",
            "application data URIs are forbidden in SVG",
        ),
        ("href=\"//", "protocol-relative href is forbidden"),
        ("href='//", "protocol-relative href is forbidden"),
        ("url(//", "protocol-relative CSS url() is forbidden"),
        ("url(\"//", "protocol-relative CSS url() is forbidden"),
        ("url('//", "protocol-relative CSS url() is forbidden"),
        ("url(http", "external CSS url() is forbidden"),
        ("url(\"http", "external CSS url() is forbidden"),
        ("url('http", "external CSS url() is forbidden"),
        ("url(file", "local file CSS url() is forbidden"),
        ("url(\"file", "local file CSS url() is forbidden"),
        ("url('file", "local file CSS url() is forbidden"),
    ];
    for &(needle, reason) in COMPACT_URI_NEEDLES {
        if compact_decoded.contains(needle) {
            return Err(WebviewError::ImageRejected(reason.to_owned()));
        }
    }
    if contains_inline_event_handler(&lower) || contains_inline_event_handler(&decoded) {
        return Err(WebviewError::ImageRejected(
            "inline SVG event handler attributes are forbidden".to_owned(),
        ));
    }
    validate_svg_structure_bounds(text)?;
    Ok(())
}

/// Validates and rasterizes an untrusted SVG into a bounded RGBA8 pixel buffer.
pub fn render_svg_preview(
    svg_bytes: &[u8],
    max_width: u32,
    max_height: u32,
) -> Result<RasterPreviewOutput, WebviewError> {
    if max_width == 0
        || max_height == 0
        || max_width > MAX_SVG_RENDER_DIM
        || max_height > MAX_SVG_RENDER_DIM
    {
        return Err(WebviewError::ImageRejected(format!(
            "SVG target bounds {max_width}x{max_height} must be in 1..={MAX_SVG_RENDER_DIM}"
        )));
    }
    validate_untrusted_svg(svg_bytes)?;

    let options = Options {
        resources_dir: None,
        font_family: BUNDLED_FONT_FAMILY.to_owned(),
        fontdb: bundled_fontdb(),
        image_href_resolver: ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Options::default()
    };

    let tree = Tree::from_data(svg_bytes, &options)
        .map_err(|e| WebviewError::ImageRejected(format!("SVG parse failed: {e}")))?;

    let svg_size = tree.size();
    let src_w = svg_size.width();
    let src_h = svg_size.height();
    if !src_w.is_finite()
        || !src_h.is_finite()
        || src_w <= 0.0
        || src_h <= 0.0
        || src_w > MAX_SVG_INTRINSIC_DIM
        || src_h > MAX_SVG_INTRINSIC_DIM
    {
        return Err(WebviewError::ImageRejected(
            "SVG intrinsic dimensions must be finite, positive, and within cap".to_owned(),
        ));
    }

    let scale = (max_width as f32 / src_w)
        .min(max_height as f32 / src_h)
        .min(1.0);
    let width = ((src_w * scale).round() as u32).clamp(1, max_width);
    let height = ((src_h * scale).round() as u32).clamp(1, max_height);

    let rgba_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| WebviewError::ImageRejected("SVG RGBA byte size overflow".to_owned()))?;
    if rgba_len > MAX_SVG_RGBA_BYTES {
        return Err(WebviewError::ImageRejected(format!(
            "SVG RGBA size {rgba_len} exceeds cap {MAX_SVG_RGBA_BYTES}"
        )));
    }

    let mut pixmap = Pixmap::new(width, height).ok_or_else(|| {
        WebviewError::ImageRejected(format!("failed to allocate {width}x{height} SVG pixmap"))
    })?;
    let sx = width as f32 / src_w;
    let sy = height as f32 / src_h;
    if !sx.is_finite() || !sy.is_finite() || sx <= 0.0 || sy <= 0.0 {
        return Err(WebviewError::ImageRejected(
            "SVG render scale must be finite and positive".to_owned(),
        ));
    }
    let transform = Transform::from_scale(sx, sy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    Ok(RasterPreviewOutput {
        format: "svg".to_owned(),
        width,
        height,
        rgba_pixels: pixmap.take(),
    })
}
