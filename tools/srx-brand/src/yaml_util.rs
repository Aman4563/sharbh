//! Zero-dependency strict YAML subset helpers, hex parsing, and `zone1-denylist.yaml` parser.

use crate::fs_safe::{check_no_symlink_ancestors, join_rel, read_regular_utf8_capped};
use std::collections::HashSet;
use std::path::Path;

pub const DENYLIST_SCHEMA_VERSION: u32 = 1;
pub const MAX_SPEC_BYTES: u64 = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemePalette {
    pub bg_recessed: (u8, u8, u8),
    pub bg_canvas: (u8, u8, u8),
    pub fg_primary: (u8, u8, u8),
    pub fg_muted: (u8, u8, u8),
    pub accent_primary: (u8, u8, u8),
}

impl ThemePalette {
    pub fn hex(rgb: (u8, u8, u8)) -> String {
        format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2)
    }

    pub fn all_hexes(&self) -> Vec<String> {
        vec![
            Self::hex(self.bg_recessed),
            Self::hex(self.bg_canvas),
            Self::hex(self.fg_primary),
            Self::hex(self.fg_muted),
            Self::hex(self.accent_primary),
        ]
    }
}

/// Loads `bg_recessed`, `accent_primary`, and optional chrome colors from a theme TOML section.
pub fn load_theme_palette_from_toml(
    repo_root: &Path,
    theme_file: &str,
    theme_section: &str,
) -> Result<ThemePalette, String> {
    check_no_symlink_ancestors(repo_root, theme_file)?;
    let path = join_rel(repo_root, theme_file)?;
    let text = read_regular_utf8_capped(&path, 512 * 1024)?;
    let mut in_section = false;
    let mut saw_section = false;
    let (mut bg_recessed, mut bg_canvas, mut fg_primary, mut fg_muted, mut accent_primary) =
        (None, None, None, None, None);

    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed == theme_section;
            saw_section |= in_section;
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let Ok(val) = unquote_scalar(strip_yaml_comment(v).trim()) else {
            continue;
        };
        match k.trim() {
            "bg_recessed" => bg_recessed = Some(parse_hex_rgb(&val)?),
            "bg_canvas" => bg_canvas = Some(parse_hex_rgb(&val)?),
            "fg_primary" => fg_primary = Some(parse_hex_rgb(&val)?),
            "fg_muted" => fg_muted = Some(parse_hex_rgb(&val)?),
            "accent_primary" => accent_primary = Some(parse_hex_rgb(&val)?),
            _ => {}
        }
    }
    if !saw_section {
        return Err(format!(
            "[BRAND_SPEC_INVALID] Theme section '{theme_section}' not found in '{theme_file}'."
        ));
    }
    let bg_r = bg_recessed.ok_or_else(|| {
        format!("[BRAND_SPEC_INVALID] Missing 'bg_recessed' in '{theme_file}' {theme_section}.")
    })?;
    let accent = accent_primary.ok_or_else(|| {
        format!("[BRAND_SPEC_INVALID] Missing 'accent_primary' in '{theme_file}' {theme_section}.")
    })?;
    Ok(ThemePalette {
        bg_recessed: bg_r,
        bg_canvas: bg_canvas.unwrap_or(bg_r),
        fg_primary: fg_primary.unwrap_or((0xF8, 0xFA, 0xFC)),
        fg_muted: fg_muted.unwrap_or((0x94, 0xA3, 0xB8)),
        accent_primary: accent,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone1Denylist {
    pub schema_version: u32,
    pub exempt_prefixes: Vec<String>,
    pub zone2_banned: Vec<String>,
    pub rust_brand_banned: Vec<String>,
    pub legacy_urls: Vec<String>,
}

pub(crate) fn strip_yaml_comment(raw: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    let bytes = raw.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'#' if !in_single
                && !in_double
                && (i == 0 || bytes[i - 1].is_ascii_whitespace()) =>
            {
                return raw[..i].trim_end();
            }
            _ => {}
        }
    }
    raw.trim_end()
}

pub(crate) fn unquote_scalar(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        Ok(t[1..t.len() - 1].to_owned())
    } else if t.starts_with('"') || t.starts_with('\'') {
        Err(format!("[BRAND_SPEC_INVALID] Unclosed quote in '{t}'."))
    } else {
        Ok(t.to_owned())
    }
}

pub(crate) fn parse_opt_string(raw: &str) -> Result<Option<String>, String> {
    let val = unquote_scalar(raw)?;
    if val == "null" || val == "~" {
        Ok(None)
    } else if val.is_empty() {
        Err("[BRAND_SPEC_INVALID] Empty string value is forbidden; use null.".to_owned())
    } else {
        Ok(Some(val))
    }
}

fn split_flow_items(inner: &str) -> Result<Vec<String>, String> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    for ch in inner.chars() {
        match ch {
            '\'' if !in_double => {
                in_single = !in_single;
                cur.push(ch);
            }
            '"' if !in_single => {
                in_double = !in_double;
                cur.push(ch);
            }
            ',' if !in_single && !in_double => {
                let piece = cur.trim().to_owned();
                if !piece.is_empty() {
                    items.push(piece);
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if in_single || in_double {
        return Err("[BRAND_SPEC_INVALID] Unclosed quote in flow collection.".to_owned());
    }
    let last = cur.trim().to_owned();
    if !last.is_empty() {
        items.push(last);
    }
    Ok(items)
}

pub(crate) fn parse_flow_array(raw: &str) -> Result<Vec<String>, String> {
    let t = raw.trim();
    let Some(inner) = t.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Err(format!(
            "[BRAND_SPEC_INVALID] Expected array '[...]', got '{t}'."
        ));
    };
    let parts = split_flow_items(inner)?;
    let mut out = Vec::with_capacity(parts.len());
    for p in parts {
        out.push(unquote_scalar(&p)?);
    }
    Ok(out)
}

pub(crate) fn parse_flow_map(raw: &str) -> Result<Vec<(String, String)>, String> {
    let t = raw.trim();
    let Some(inner) = t.strip_prefix('{').and_then(|s| s.strip_suffix('}')) else {
        return Err(format!(
            "[BRAND_SPEC_INVALID] Expected inline mapping '{{...}}', got '{t}'."
        ));
    };
    let parts = split_flow_items(inner)?;
    let mut out = Vec::with_capacity(parts.len());
    let mut seen = HashSet::new();
    for part in parts {
        let Some((k, v)) = part.split_once(':') else {
            return Err(format!("[BRAND_SPEC_INVALID] Invalid mapping entry '{part}'."));
        };
        let key = k.trim().to_owned();
        if !seen.insert(key.clone()) {
            return Err(format!(
                "[BRAND_SPEC_INVALID] Duplicate key '{key}' in mapping."
            ));
        }
        out.push((key, v.trim().to_owned()));
    }
    Ok(out)
}

pub(crate) fn parse_u8_triple(raw: &str) -> Result<[u8; 3], String> {
    let arr = parse_flow_array(raw)?;
    if arr.len() != 3 {
        return Err(format!(
            "[BRAND_SPEC_INVALID] rim_rgb must have 3 elements, got {}.",
            arr.len()
        ));
    }
    let mut out = [0_u8; 3];
    for (slot, s) in out.iter_mut().zip(arr.iter()) {
        *slot = s
            .parse::<u8>()
            .map_err(|e| format!("[BRAND_SPEC_INVALID] Invalid rim_rgb byte '{s}': {e}."))?;
    }
    Ok(out)
}

pub(crate) fn parse_f32_array<const N: usize>(raw: &str, name: &str) -> Result<[f32; N], String> {
    let arr = parse_flow_array(raw)?;
    if arr.len() != N {
        return Err(format!(
            "[BRAND_SPEC_INVALID] {name} must have {N} floats, got {}.",
            arr.len()
        ));
    }
    let mut out = [0.0_f32; N];
    for (slot, s) in out.iter_mut().zip(arr.iter()) {
        let v = s
            .parse::<f32>()
            .map_err(|e| format!("[BRAND_SPEC_INVALID] Invalid {name} float '{s}': {e}."))?;
        if !v.is_finite() {
            return Err(format!("[BRAND_SPEC_INVALID] Non-finite {name} float '{s}'."));
        }
        *slot = v;
    }
    Ok(out)
}

pub fn parse_hex_rgb(raw: &str) -> Result<(u8, u8, u8), String> {
    let s = raw.trim();
    if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "[BRAND_SPEC_INVALID] Expected #RRGGBB hex color, got '{s}'."
        ));
    }
    let r = u8::from_str_radix(&s[1..3], 16)
        .map_err(|_| format!("[BRAND_SPEC_INVALID] Invalid hex red in '{s}'."))?;
    let g = u8::from_str_radix(&s[3..5], 16)
        .map_err(|_| format!("[BRAND_SPEC_INVALID] Invalid hex green in '{s}'."))?;
    let b = u8::from_str_radix(&s[5..7], 16)
        .map_err(|_| format!("[BRAND_SPEC_INVALID] Invalid hex blue in '{s}'."))?;
    Ok((r, g, b))
}

pub(crate) fn normalize_hex(raw: &str) -> Result<String, String> {
    let (r, g, b) = parse_hex_rgb(raw)?;
    Ok(format!("#{r:02X}{g:02X}{b:02X}"))
}

/// Parses `brand/zone1-denylist.yaml` (`schema_version: 1`).
pub fn parse_zone1_denylist_yaml(text: &str) -> Result<Zone1Denylist, String> {
    if text.len() as u64 > MAX_SPEC_BYTES {
        return Err(format!(
            "[BRAND_CAP_EXCEEDED] zone1-denylist.yaml exceeds {MAX_SPEC_BYTES} B."
        ));
    }
    let mut schema_version = None;
    let mut exempt_prefixes = None;
    let mut zone2_banned = None;
    let mut rust_brand_banned = None;
    let mut legacy_urls = None;
    let mut seen = HashSet::new();

    for (idx, raw) in text.lines().enumerate() {
        let clean = strip_yaml_comment(raw).trim();
        if clean.is_empty() {
            continue;
        }
        let Some((k, v)) = clean.split_once(':') else {
            return Err(format!(
                "[BRAND_SPEC_INVALID] Invalid denylist line {}: '{clean}'.",
                idx + 1
            ));
        };
        let key = k.trim();
        let val = v.trim();
        if !seen.insert(key.to_owned()) {
            return Err(format!(
                "[BRAND_SPEC_INVALID] Duplicate denylist key '{key}'."
            ));
        }
        match key {
            "schema_version" => {
                schema_version = Some(val.parse::<u32>().map_err(|e| {
                    format!("[BRAND_SPEC_INVALID] Invalid denylist schema_version '{val}': {e}.")
                })?);
            }
            "exempt_prefixes" => exempt_prefixes = Some(parse_flow_array(val)?),
            "zone2_banned" => zone2_banned = Some(parse_flow_array(val)?),
            "rust_brand_banned" => rust_brand_banned = Some(parse_flow_array(val)?),
            "legacy_urls" => legacy_urls = Some(parse_flow_array(val)?),
            other => {
                return Err(format!(
                    "[BRAND_SPEC_INVALID] Unknown denylist key '{other}'."
                ));
            }
        }
    }
    let sv = schema_version
        .ok_or_else(|| "[BRAND_SPEC_INVALID] Denylist missing schema_version.".to_owned())?;
    if sv != DENYLIST_SCHEMA_VERSION {
        return Err(format!(
            "[BRAND_SPEC_INVALID] Unsupported denylist schema_version {sv}. Expected {DENYLIST_SCHEMA_VERSION}."
        ));
    }
    Ok(Zone1Denylist {
        schema_version: sv,
        exempt_prefixes: exempt_prefixes.unwrap_or_default(),
        zone2_banned: zone2_banned.unwrap_or_default(),
        rust_brand_banned: rust_brand_banned.unwrap_or_default(),
        legacy_urls: legacy_urls.unwrap_or_default(),
    })
}
