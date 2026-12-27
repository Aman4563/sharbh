//! Pure-Rust bounded YAML subset codecs for Whiteboards and PDF ink sidecars (`FF-235`).
//!
//! Unconditional `wasm32`-clean, zero external YAML crates, zero anchors/aliases, zero `std::fs`.

use serde::{Deserialize, Serialize};

/// Hard byte ceiling for one whiteboard YAML file (`2 MiB`).
pub const MAX_WHITEBOARD_BYTES: usize = 2 * 1024 * 1024;
/// Hard ceiling on shapes inside one whiteboard document.
pub const MAX_WHITEBOARD_SHAPES: usize = 2_000;
/// Hard byte ceiling for one PDF annotation sidecar YAML file (`1 MiB`).
pub const MAX_PDF_ANNOT_BYTES: usize = 1024 * 1024;
/// Hard ceiling on annotations inside one PDF sidecar document.
pub const MAX_PDF_ANNOTATIONS: usize = 1_000;

/// Supported whiteboard shape variants stored in `whiteboards/<slug>.srx-board.yaml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhiteboardShapeKind {
    Rect,
    Text,
    Connector,
    PageEmbed,
    BlockEmbed,
}

impl WhiteboardShapeKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rect => "rect",
            Self::Text => "text",
            Self::Connector => "connector",
            Self::PageEmbed => "page_embed",
            Self::BlockEmbed => "block_embed",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "rect" => Ok(Self::Rect),
            "text" => Ok(Self::Text),
            "connector" => Ok(Self::Connector),
            "page_embed" => Ok(Self::PageEmbed),
            "block_embed" => Ok(Self::BlockEmbed),
            other => Err(format!("unknown whiteboard shape kind '{other}'")),
        }
    }
}

/// One vector shape inside a [`WhiteboardDocument`], using integer basis points (`0..=10_000`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WhiteboardShape {
    pub id: String,
    pub kind: WhiteboardShapeKind,
    pub x_bp: u16,
    pub y_bp: u16,
    pub w_bp: u16,
    pub h_bp: u16,
    pub label: String,
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Canonical pure-Rust whiteboard document persisted under `whiteboards/<slug>.srx-board.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WhiteboardDocument {
    pub version: u32,
    pub title: String,
    pub shapes: Vec<WhiteboardShape>,
}

/// Supported PDF sidecar annotation kinds stored in `assets/<stem>.pdf.annot.yaml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfAnnotKind {
    Highlight,
    InkStroke,
    StickyNote,
}

impl PdfAnnotKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Highlight => "highlight",
            Self::InkStroke => "ink_stroke",
            Self::StickyNote => "sticky_note",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "highlight" => Ok(Self::Highlight),
            "ink_stroke" => Ok(Self::InkStroke),
            "sticky_note" => Ok(Self::StickyNote),
            other => Err(format!("unknown pdf annotation kind '{other}'")),
        }
    }
}

/// One immutable-PDF sidecar annotation record using integer basis points (`0..=10_000`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfAnnotation {
    pub id: String,
    pub page: u32,
    pub kind: PdfAnnotKind,
    pub x_bp: u16,
    pub y_bp: u16,
    pub w_bp: u16,
    pub h_bp: u16,
    pub color: String,
    pub note_redacted: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_redacted: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_uuid: Option<String>,
}

/// Sidecar annotation file stored beside a read-only PDF under `assets/<stem>.pdf.annot.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfAnnotationSidecar {
    pub version: u32,
    pub pdf_stem: String,
    pub annotations: Vec<PdfAnnotation>,
}

const fn is_invisible_or_bidi(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn is_windows_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    matches!(
        stem.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn validate_safe_slug(raw: &str, label: &str) -> Result<(), String> {
    if raw.is_empty()
        || raw.len() > 128
        || raw.trim() != raw
        || raw == "."
        || raw.starts_with('.')
        || raw.ends_with('.')
        || raw.ends_with(' ')
        || raw.contains("..")
        || raw.contains('/')
        || raw.contains('\\')
        || raw.contains(':')
        || raw.to_ascii_lowercase().ends_with(".svg")
        || is_windows_reserved(raw)
        || raw
            .chars()
            .any(|c| c.is_control() || is_invisible_or_bidi(c))
    {
        return Err(format!("invalid {label} '{raw}'"));
    }
    Ok(())
}

/// Validates `slug` and returns `whiteboards/<slug>.srx-board.yaml`.
pub fn whiteboard_rel_path(slug: &str) -> Result<String, String> {
    validate_safe_slug(slug, "whiteboard slug")?;
    Ok(format!("whiteboards/{slug}.srx-board.yaml"))
}

/// Validates `stem` and returns `assets/<stem>.pdf.annot.yaml`.
pub fn pdf_annot_rel_path(stem: &str) -> Result<String, String> {
    validate_safe_slug(stem, "pdf stem")?;
    Ok(format!("assets/{stem}.pdf.annot.yaml"))
}

fn quote_yaml(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        if (ch.is_control() && ch != '\t' && ch != '\n') || is_invisible_or_bidi(ch) {
            continue;
        }
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn unquote_yaml(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('&') || trimmed.starts_with('*') || trimmed.starts_with('!') {
        return Err("YAML anchors, aliases, and custom tags are forbidden".to_owned());
    }
    let decoded = if let Some(rest) = trimmed.strip_prefix('"') {
        let Some(inner) = rest.strip_suffix('"') else {
            return Err("unterminated double-quoted YAML string".to_owned());
        };
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(other) => return Err(format!("unsupported YAML escape '\\{other}'")),
                    None => return Err("dangling escape in YAML string".to_owned()),
                }
            } else {
                out.push(ch);
            }
        }
        out
    } else if let Some(rest) = trimmed.strip_prefix('\'') {
        let Some(inner) = rest.strip_suffix('\'') else {
            return Err("unterminated single-quoted YAML string".to_owned());
        };
        inner.replace("''", "'")
    } else {
        trimmed.to_owned()
    };
    if decoded
        .chars()
        .any(|c| is_invisible_or_bidi(c) || (c.is_control() && !matches!(c, '\n' | '\t')))
    {
        return Err("YAML string contains forbidden control, BiDi, or invisible chars".to_owned());
    }
    Ok(decoded)
}

fn parse_kv(line: &str) -> Result<(&str, &str), String> {
    let Some((k, v)) = line.split_once(':') else {
        return Err(format!("expected key: value YAML line, got '{line}'"));
    };
    Ok((k.trim(), v.trim()))
}

fn normalized_for_xss_scan(text: &str) -> String {
    text.chars()
        .filter(|c| !is_invisible_or_bidi(*c) && !c.is_ascii_whitespace())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn reject_svg_or_script_payload(text: &str) -> Result<(), String> {
    if text
        .chars()
        .any(|ch| is_invisible_or_bidi(ch) || (ch.is_control() && !matches!(ch, '\n' | '\t')))
    {
        return Err("forbidden control, BiDi, or invisible characters detected".to_owned());
    }
    let normalized = normalized_for_xss_scan(text);
    for needle in [
        "<svg",
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "javascript:",
        "vbscript:",
        "data:text/html",
        "data:image/svg+xml",
        "onload=",
        "onerror=",
    ] {
        if normalized.contains(needle) {
            return Err("SVG or executable script payloads are forbidden".to_owned());
        }
    }
    Ok(())
}

fn validate_short_id(raw: &str, label: &str) -> Result<(), String> {
    if raw.is_empty()
        || raw.len() > 128
        || raw
            .chars()
            .any(|c| c.is_control() || is_invisible_or_bidi(c))
    {
        return Err(format!(
            "invalid {label}: must be 1..=128 bytes with no control or invisible chars"
        ));
    }
    reject_svg_or_script_payload(raw)
}

fn validate_hex_color(raw: &str) -> Result<(), String> {
    let Some(hex) = raw.strip_prefix('#') else {
        return Err(format!(
            "invalid color '{raw}': expected #rgb/#rrggbb/#rrggbbaa"
        ));
    };
    if !matches!(hex.len(), 3 | 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "invalid color '{raw}': expected #rgb/#rrggbb/#rrggbbaa"
        ));
    }
    Ok(())
}

fn validate_embed_target(target: &str) -> Result<(), String> {
    if target.is_empty() {
        return Ok(());
    }
    if target.len() > 256
        || target.starts_with('/')
        || target.contains('\0')
        || target.contains('\\')
        || target.contains(':')
        || target.contains("..")
    {
        return Err(format!("unsafe embed target '{target}'"));
    }
    reject_svg_or_script_payload(target)?;
    for seg in target.to_ascii_lowercase().split('/') {
        if matches!(
            seg,
            ".git" | ".ssh" | ".gnupg" | ".aws" | ".kube" | ".srx" | ".env"
        ) || seg.starts_with(".env.")
        {
            return Err(format!("sensitive embed target '{target}' rejected"));
        }
    }
    Ok(())
}

/// Renders a [`WhiteboardDocument`] into canonical bounded YAML.
pub fn render_whiteboard_yaml(doc: &WhiteboardDocument) -> Result<String, String> {
    use std::fmt::Write;
    if doc.version != 1 {
        return Err(format!("unsupported whiteboard version {}", doc.version));
    }
    if doc.shapes.len() > MAX_WHITEBOARD_SHAPES {
        return Err(format!(
            "whiteboard shapes {} exceed cap {MAX_WHITEBOARD_SHAPES}",
            doc.shapes.len()
        ));
    }
    reject_svg_or_script_payload(&doc.title)?;
    let mut out = String::new();
    let _ = writeln!(out, "version: {}", doc.version);
    let _ = writeln!(out, "title: {}", quote_yaml(&doc.title));
    if doc.shapes.is_empty() {
        out.push_str("shapes: []\n");
    } else {
        out.push_str("shapes:\n");
        for s in &doc.shapes {
            validate_short_id(&s.id, "whiteboard shape id")?;
            reject_svg_or_script_payload(&s.label)?;
            reject_svg_or_script_payload(&s.target)?;
            if matches!(
                s.kind,
                WhiteboardShapeKind::PageEmbed | WhiteboardShapeKind::BlockEmbed
            ) {
                validate_embed_target(&s.target)?;
            }
            let _ = writeln!(out, "  - id: {}", quote_yaml(&s.id));
            let _ = writeln!(out, "    kind: {}", s.kind.as_str());
            let _ = writeln!(out, "    x_bp: {}", s.x_bp.min(10_000));
            let _ = writeln!(out, "    y_bp: {}", s.y_bp.min(10_000));
            let _ = writeln!(out, "    w_bp: {}", s.w_bp.min(10_000));
            let _ = writeln!(out, "    h_bp: {}", s.h_bp.min(10_000));
            let _ = writeln!(out, "    label: {}", quote_yaml(&s.label));
            let _ = writeln!(out, "    target: {}", quote_yaml(&s.target));
            if let Some(from_id) = &s.from_id {
                validate_short_id(from_id, "whiteboard connector from_id")?;
                let _ = writeln!(out, "    from_id: {}", quote_yaml(from_id));
            }
            if let Some(to_id) = &s.to_id {
                validate_short_id(to_id, "whiteboard connector to_id")?;
                let _ = writeln!(out, "    to_id: {}", quote_yaml(to_id));
            }
            if let Some(color) = &s.color {
                validate_hex_color(color)?;
                let _ = writeln!(out, "    color: {}", quote_yaml(color));
            }
        }
    }
    if out.len() > MAX_WHITEBOARD_BYTES {
        return Err(format!(
            "whiteboard YAML {} bytes exceeds cap {MAX_WHITEBOARD_BYTES}",
            out.len()
        ));
    }
    Ok(out)
}

/// Parses and validates a canonical whiteboard YAML document.
pub fn parse_whiteboard_yaml(raw: &str) -> Result<WhiteboardDocument, String> {
    if raw.len() > MAX_WHITEBOARD_BYTES {
        return Err(format!(
            "whiteboard YAML {} bytes exceeds cap {MAX_WHITEBOARD_BYTES}",
            raw.len()
        ));
    }
    let mut version: Option<u32> = None;
    let mut title = String::new();
    let mut shapes: Vec<WhiteboardShape> = Vec::new();
    let mut current: Option<WhiteboardShape> = None;
    let mut in_shapes = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("<<:") || trimmed.starts_with('&') || trimmed.starts_with('*') {
            return Err("YAML anchors, aliases, and merge keys are forbidden".to_owned());
        }
        if !line.starts_with(' ') {
            if let Some(shape) = current.take() {
                shapes.push(shape);
            }
            let (k, v) = parse_kv(trimmed)?;
            match k {
                "version" => {
                    version = Some(
                        v.parse::<u32>()
                            .map_err(|_| format!("invalid version integer '{v}'"))?,
                    );
                    in_shapes = false;
                }
                "title" => {
                    let parsed = unquote_yaml(v)?;
                    reject_svg_or_script_payload(&parsed)?;
                    title = parsed;
                    in_shapes = false;
                }
                "shapes" => {
                    if v == "[]" {
                        in_shapes = false;
                    } else if v.is_empty() {
                        in_shapes = true;
                    } else {
                        return Err(format!("invalid shapes header '{v}'"));
                    }
                }
                other => return Err(format!("unknown whiteboard key '{other}'")),
            }
        } else if in_shapes {
            if let Some(rest) = trimmed.strip_prefix("- ") {
                if let Some(shape) = current.take() {
                    shapes.push(shape);
                }
                if shapes.len() >= MAX_WHITEBOARD_SHAPES {
                    return Err(format!(
                        "whiteboard shapes exceed cap {MAX_WHITEBOARD_SHAPES}"
                    ));
                }
                let mut shape = WhiteboardShape {
                    id: String::new(),
                    kind: WhiteboardShapeKind::Rect,
                    x_bp: 0,
                    y_bp: 0,
                    w_bp: 1_000,
                    h_bp: 600,
                    label: String::new(),
                    target: String::new(),
                    from_id: None,
                    to_id: None,
                    color: None,
                };
                let (k, v) = parse_kv(rest)?;
                apply_shape_field(&mut shape, k, v)?;
                current = Some(shape);
            } else if let Some(shape) = current.as_mut() {
                let (k, v) = parse_kv(trimmed)?;
                apply_shape_field(shape, k, v)?;
            } else {
                return Err(format!("unexpected indented whiteboard line '{trimmed}'"));
            }
        } else {
            return Err(format!(
                "unexpected indented line outside shapes: '{trimmed}'"
            ));
        }
    }
    if let Some(shape) = current.take() {
        shapes.push(shape);
    }
    if shapes.len() > MAX_WHITEBOARD_SHAPES {
        return Err(format!(
            "whiteboard shapes exceed cap {MAX_WHITEBOARD_SHAPES}"
        ));
    }
    let resolved_version = version.ok_or_else(|| "missing whiteboard version".to_owned())?;
    if resolved_version != 1 {
        return Err(format!("unsupported whiteboard version {resolved_version}"));
    }
    let mut seen_ids = std::collections::BTreeSet::new();
    for s in &shapes {
        validate_short_id(&s.id, "whiteboard shape id")?;
        if !seen_ids.insert(s.id.as_str()) {
            return Err(format!("duplicate whiteboard shape id '{}'", s.id));
        }
        if let Some(c) = s.color.as_deref() {
            validate_hex_color(c)?;
        }
        if matches!(
            s.kind,
            WhiteboardShapeKind::PageEmbed | WhiteboardShapeKind::BlockEmbed
        ) {
            validate_embed_target(&s.target)?;
        }
    }
    Ok(WhiteboardDocument {
        version: resolved_version,
        title,
        shapes,
    })
}

fn apply_shape_field(shape: &mut WhiteboardShape, key: &str, val: &str) -> Result<(), String> {
    match key {
        "id" => shape.id = unquote_yaml(val)?,
        "kind" => shape.kind = WhiteboardShapeKind::parse(&unquote_yaml(val)?)?,
        "x_bp" => shape.x_bp = parse_bp(val, "x_bp")?,
        "y_bp" => shape.y_bp = parse_bp(val, "y_bp")?,
        "w_bp" => shape.w_bp = parse_bp(val, "w_bp")?,
        "h_bp" => shape.h_bp = parse_bp(val, "h_bp")?,
        "label" => {
            let s = unquote_yaml(val)?;
            reject_svg_or_script_payload(&s)?;
            shape.label = s;
        }
        "target" => {
            let s = unquote_yaml(val)?;
            reject_svg_or_script_payload(&s)?;
            shape.target = s;
        }
        "from_id" => {
            let s = unquote_yaml(val)?;
            validate_short_id(&s, "whiteboard connector from_id")?;
            shape.from_id = Some(s);
        }
        "to_id" => {
            let s = unquote_yaml(val)?;
            validate_short_id(&s, "whiteboard connector to_id")?;
            shape.to_id = Some(s);
        }
        "color" => {
            let s = unquote_yaml(val)?;
            validate_hex_color(&s)?;
            shape.color = Some(s);
        }
        other => return Err(format!("unknown whiteboard shape key '{other}'")),
    }
    Ok(())
}

fn parse_bp(val: &str, field: &str) -> Result<u16, String> {
    let parsed = val
        .parse::<u16>()
        .map_err(|_| format!("invalid integer for {field}: '{val}'"))?;
    if parsed > 10_000 {
        return Err(format!("{field} {parsed} exceeds 10000 bp"));
    }
    Ok(parsed)
}

#[cfg(all(not(target_arch = "wasm32"), feature = "editor"))]
fn edn_num_to_bp(val: &crate::logseq::EdnValue) -> Option<u16> {
    match val {
        crate::logseq::EdnValue::Int(n) => Some((*n).clamp(0, 10_000) as u16),
        crate::logseq::EdnValue::Float(f) if f.is_finite() => {
            let scaled = if f.abs() <= 1.0 { f * 10_000.0 } else { *f };
            Some(scaled.round().clamp(0.0, 10_000.0) as u16)
        }
        _ => None,
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "editor"))]
fn collect_edn_whiteboard_shapes(
    val: &crate::logseq::EdnValue,
    shapes: &mut Vec<WhiteboardShape>,
    warnings: &mut Vec<String>,
    seq: &mut usize,
) {
    use crate::logseq::EdnValue;
    if shapes.len() >= MAX_WHITEBOARD_SHAPES {
        return;
    }
    match val {
        EdnValue::Map(entries) => {
            let mut has_unsafe = false;
            let mut text_val: Option<String> = None;
            let mut page_val: Option<String> = None;
            let mut block_val: Option<String> = None;
            let mut id_val: Option<String> = None;
            let mut from_val: Option<String> = None;
            let mut to_val: Option<String> = None;
            let mut color_val: Option<String> = None;
            let mut shape_kind_kw: Option<String> = None;
            let mut x_bp: Option<u16> = None;
            let mut y_bp: Option<u16> = None;
            let mut w_bp: Option<u16> = None;
            let mut h_bp: Option<u16> = None;
            let mut nested = Vec::new();

            for (k, v) in entries {
                let key = match k {
                    EdnValue::Keyword(s) | EdnValue::Str(s) => s.as_str(),
                    _ => {
                        nested.push(v);
                        continue;
                    }
                };
                match key {
                    "script" | "custom-js" | "custom.js" | "html" => {
                        has_unsafe = true;
                        warnings.push(format!("stripped unsafe EDN whiteboard key :{key}"));
                    }
                    "text" | "label" => {
                        if let EdnValue::Str(s) = v {
                            if reject_svg_or_script_payload(s).is_err() {
                                has_unsafe = true;
                                warnings
                                    .push("stripped unsafe EDN whiteboard text node".to_owned());
                            } else {
                                text_val = Some(s.clone());
                            }
                        }
                    }
                    "page-name" => {
                        if let EdnValue::Str(s) = v {
                            if validate_embed_target(s).is_err() {
                                has_unsafe = true;
                                warnings.push(format!(
                                    "stripped unsafe EDN page-name target: {}",
                                    s.chars().take(64).collect::<String>()
                                ));
                            } else {
                                page_val = Some(s.clone());
                            }
                        }
                    }
                    "block-uuid" => {
                        if let EdnValue::Str(s) = v
                            && validate_short_id(s, "block uuid").is_ok()
                        {
                            block_val = Some(s.clone());
                        }
                    }
                    "id" => {
                        if let EdnValue::Str(s) = v
                            && validate_short_id(s, "shape id").is_ok()
                        {
                            id_val = Some(s.clone());
                        }
                    }
                    "from" | "from-id" => {
                        if let EdnValue::Str(s) = v
                            && validate_short_id(s, "from id").is_ok()
                        {
                            from_val = Some(s.clone());
                        }
                    }
                    "to" | "to-id" => {
                        if let EdnValue::Str(s) = v
                            && validate_short_id(s, "to id").is_ok()
                        {
                            to_val = Some(s.clone());
                        }
                    }
                    "color" => {
                        if let EdnValue::Str(s) = v
                            && validate_hex_color(s).is_ok()
                        {
                            color_val = Some(s.clone());
                        }
                    }
                    "type" | "shape" => {
                        if let EdnValue::Keyword(s) | EdnValue::Str(s) = v {
                            shape_kind_kw = Some(s.to_ascii_lowercase());
                        }
                    }
                    "x" => x_bp = edn_num_to_bp(v),
                    "y" => y_bp = edn_num_to_bp(v),
                    "w" | "width" => w_bp = edn_num_to_bp(v),
                    "h" | "height" => h_bp = edn_num_to_bp(v),
                    _ => nested.push(v),
                }
            }

            if !has_unsafe {
                let kind_opt = if let Some(p) = page_val.clone() {
                    Some((WhiteboardShapeKind::PageEmbed, p.clone(), p))
                } else if let Some(b) = block_val.clone() {
                    Some((WhiteboardShapeKind::BlockEmbed, b.clone(), b))
                } else if from_val.is_some() && to_val.is_some() {
                    Some((
                        WhiteboardShapeKind::Connector,
                        text_val.unwrap_or_default(),
                        String::new(),
                    ))
                } else if let Some(t) = text_val {
                    Some((WhiteboardShapeKind::Text, t, String::new()))
                } else if matches!(shape_kind_kw.as_deref(), Some("rectangle" | "rect")) {
                    Some((WhiteboardShapeKind::Rect, String::new(), String::new()))
                } else {
                    None
                };

                if let Some((kind, label, target)) = kind_opt {
                    if shapes.len() >= MAX_WHITEBOARD_SHAPES {
                        warnings.push("truncated EDN whiteboard at shape cap".to_owned());
                        return;
                    }
                    *seq = seq.saturating_add(1);
                    let default_y =
                        u16::try_from(((*seq).saturating_mul(600)) % 9_000).unwrap_or(0);
                    let default_x = if matches!(kind, WhiteboardShapeKind::PageEmbed) {
                        3_500
                    } else {
                        500
                    };
                    let id = id_val.unwrap_or_else(|| format!("edn-{}", *seq));
                    shapes.push(WhiteboardShape {
                        id,
                        kind,
                        x_bp: x_bp.unwrap_or(default_x),
                        y_bp: y_bp.unwrap_or(default_y),
                        w_bp: w_bp.unwrap_or(if matches!(kind, WhiteboardShapeKind::PageEmbed) {
                            3_000
                        } else {
                            2_500
                        }),
                        h_bp: h_bp.unwrap_or(600),
                        label,
                        target,
                        from_id: from_val,
                        to_id: to_val,
                        color: color_val,
                    });
                }
            }

            for child in nested {
                collect_edn_whiteboard_shapes(child, shapes, warnings, seq);
            }
        }
        EdnValue::Vec(items) | EdnValue::Set(items) => {
            for item in items {
                collect_edn_whiteboard_shapes(item, shapes, warnings, seq);
            }
        }
        _ => {}
    }
}

/// Passively imports a Logseq `.edn` whiteboard file into a [`WhiteboardDocument`].
///
/// Uses the real EDN AST parser (`crate::logseq::parse_edn_stream`), preserves real coordinates
/// on minified single-line boards, and strips `:script`, `:custom-js`, `:html`, and SVG per node.
#[cfg(all(not(target_arch = "wasm32"), feature = "editor"))]
pub fn import_logseq_edn_whiteboard(
    title: &str,
    edn_raw: &str,
) -> Result<(WhiteboardDocument, Vec<String>), String> {
    reject_svg_or_script_payload(title)?;
    let values = crate::logseq::parse_edn_stream(edn_raw, MAX_WHITEBOARD_BYTES)
        .map_err(|e| format!("EDN whiteboard parse failed: {e}"))?;
    let mut warnings = Vec::new();
    let mut shapes = Vec::new();
    let mut seq = 0usize;
    for value in &values {
        collect_edn_whiteboard_shapes(value, &mut shapes, &mut warnings, &mut seq);
    }
    Ok((
        WhiteboardDocument {
            version: 1,
            title: title.to_owned(),
            shapes,
        },
        warnings,
    ))
}

/// Renders a [`PdfAnnotationSidecar`] into canonical bounded YAML.
pub fn render_pdf_annot_yaml(sidecar: &PdfAnnotationSidecar) -> Result<String, String> {
    use std::fmt::Write;
    if sidecar.version != 1 {
        return Err(format!(
            "unsupported pdf sidecar version {}",
            sidecar.version
        ));
    }
    validate_safe_slug(&sidecar.pdf_stem, "pdf stem")?;
    if sidecar.annotations.len() > MAX_PDF_ANNOTATIONS {
        return Err(format!(
            "pdf annotations {} exceed cap {MAX_PDF_ANNOTATIONS}",
            sidecar.annotations.len()
        ));
    }
    let mut out = String::new();
    let _ = writeln!(out, "version: {}", sidecar.version);
    let _ = writeln!(out, "pdf_stem: {}", quote_yaml(&sidecar.pdf_stem));
    if sidecar.annotations.is_empty() {
        out.push_str("annotations: []\n");
    } else {
        out.push_str("annotations:\n");
        for a in &sidecar.annotations {
            validate_short_id(&a.id, "pdf annotation id")?;
            if a.page == 0 {
                return Err("pdf annotation page must be >= 1".to_owned());
            }
            validate_hex_color(&a.color)?;
            reject_svg_or_script_payload(&a.note_redacted)?;
            let _ = writeln!(out, "  - id: {}", quote_yaml(&a.id));
            let _ = writeln!(out, "    page: {}", a.page);
            let _ = writeln!(out, "    kind: {}", a.kind.as_str());
            let _ = writeln!(out, "    x_bp: {}", a.x_bp.min(10_000));
            let _ = writeln!(out, "    y_bp: {}", a.y_bp.min(10_000));
            let _ = writeln!(out, "    w_bp: {}", a.w_bp.min(10_000));
            let _ = writeln!(out, "    h_bp: {}", a.h_bp.min(10_000));
            let _ = writeln!(out, "    color: {}", quote_yaml(&a.color));
            let _ = writeln!(out, "    note_redacted: {}", quote_yaml(&a.note_redacted));
            if let Some(q) = &a.quote_redacted {
                reject_svg_or_script_payload(q)?;
                let _ = writeln!(out, "    quote_redacted: {}", quote_yaml(q));
            }
            if let Some(u) = &a.block_uuid {
                validate_short_id(u, "pdf annotation block_uuid")?;
                let _ = writeln!(out, "    block_uuid: {}", quote_yaml(u));
            }
        }
    }
    if out.len() > MAX_PDF_ANNOT_BYTES {
        return Err(format!(
            "pdf annotation YAML {} bytes exceeds cap {MAX_PDF_ANNOT_BYTES}",
            out.len()
        ));
    }
    Ok(out)
}

/// Parses and validates a canonical PDF sidecar annotation YAML document.
pub fn parse_pdf_annot_yaml(raw: &str) -> Result<PdfAnnotationSidecar, String> {
    if raw.len() > MAX_PDF_ANNOT_BYTES {
        return Err(format!(
            "pdf annotation YAML {} bytes exceeds cap {MAX_PDF_ANNOT_BYTES}",
            raw.len()
        ));
    }
    let mut version: Option<u32> = None;
    let mut pdf_stem = String::new();
    let mut annotations: Vec<PdfAnnotation> = Vec::new();
    let mut current: Option<PdfAnnotation> = None;
    let mut in_annots = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("<<:") || trimmed.starts_with('&') || trimmed.starts_with('*') {
            return Err("YAML anchors, aliases, and merge keys are forbidden".to_owned());
        }
        if !line.starts_with(' ') {
            if let Some(a) = current.take() {
                annotations.push(a);
            }
            let (k, v) = parse_kv(trimmed)?;
            match k {
                "version" => {
                    version = Some(
                        v.parse::<u32>()
                            .map_err(|_| format!("invalid version integer '{v}'"))?,
                    );
                    in_annots = false;
                }
                "pdf_stem" => {
                    let parsed = unquote_yaml(v)?;
                    validate_safe_slug(&parsed, "pdf stem")?;
                    pdf_stem = parsed;
                    in_annots = false;
                }
                "annotations" => {
                    if v == "[]" {
                        in_annots = false;
                    } else if v.is_empty() {
                        in_annots = true;
                    } else {
                        return Err(format!("invalid annotations header '{v}'"));
                    }
                }
                other => return Err(format!("unknown pdf sidecar key '{other}'")),
            }
        } else if in_annots {
            if let Some(rest) = trimmed.strip_prefix("- ") {
                if let Some(a) = current.take() {
                    annotations.push(a);
                }
                if annotations.len() >= MAX_PDF_ANNOTATIONS {
                    return Err(format!("pdf annotations exceed cap {MAX_PDF_ANNOTATIONS}"));
                }
                let mut a = PdfAnnotation {
                    id: String::new(),
                    page: 1,
                    kind: PdfAnnotKind::Highlight,
                    x_bp: 0,
                    y_bp: 0,
                    w_bp: 0,
                    h_bp: 0,
                    color: "#fde047".to_owned(),
                    note_redacted: String::new(),
                    quote_redacted: None,
                    block_uuid: None,
                };
                let (k, v) = parse_kv(rest)?;
                apply_annot_field(&mut a, k, v)?;
                current = Some(a);
            } else if let Some(a) = current.as_mut() {
                let (k, v) = parse_kv(trimmed)?;
                apply_annot_field(a, k, v)?;
            } else {
                return Err(format!("unexpected indented pdf sidecar line '{trimmed}'"));
            }
        } else {
            return Err(format!(
                "unexpected indented line outside annotations: '{trimmed}'"
            ));
        }
    }
    if let Some(a) = current.take() {
        annotations.push(a);
    }
    if annotations.len() > MAX_PDF_ANNOTATIONS {
        return Err(format!("pdf annotations exceed cap {MAX_PDF_ANNOTATIONS}"));
    }
    let resolved_version = version.ok_or_else(|| "missing pdf sidecar version".to_owned())?;
    if resolved_version != 1 {
        return Err(format!(
            "unsupported pdf sidecar version {resolved_version}"
        ));
    }
    validate_safe_slug(&pdf_stem, "pdf stem")?;
    let mut seen_ids = std::collections::BTreeSet::new();
    for a in &annotations {
        validate_short_id(&a.id, "pdf annotation id")?;
        if !seen_ids.insert(a.id.as_str()) {
            return Err(format!("duplicate pdf annotation id '{}'", a.id));
        }
        if a.page == 0 {
            return Err("pdf annotation page must be >= 1".to_owned());
        }
        validate_hex_color(&a.color)?;
    }
    Ok(PdfAnnotationSidecar {
        version: resolved_version,
        pdf_stem,
        annotations,
    })
}

fn apply_annot_field(annot: &mut PdfAnnotation, key: &str, val: &str) -> Result<(), String> {
    match key {
        "id" => annot.id = unquote_yaml(val)?,
        "page" => {
            annot.page = val
                .parse::<u32>()
                .map_err(|_| format!("invalid page number '{val}'"))?;
        }
        "kind" => annot.kind = PdfAnnotKind::parse(&unquote_yaml(val)?)?,
        "x_bp" => annot.x_bp = parse_bp(val, "x_bp")?,
        "y_bp" => annot.y_bp = parse_bp(val, "y_bp")?,
        "w_bp" => annot.w_bp = parse_bp(val, "w_bp")?,
        "h_bp" => annot.h_bp = parse_bp(val, "h_bp")?,
        "color" => annot.color = unquote_yaml(val)?,
        "note_redacted" => {
            let s = unquote_yaml(val)?;
            reject_svg_or_script_payload(&s)?;
            annot.note_redacted = s;
        }
        "quote_redacted" => {
            let s = unquote_yaml(val)?;
            reject_svg_or_script_payload(&s)?;
            annot.quote_redacted = Some(s);
        }
        "block_uuid" => {
            let s = unquote_yaml(val)?;
            validate_short_id(&s, "pdf annotation block_uuid")?;
            annot.block_uuid = Some(s);
        }
        other => return Err(format!("unknown pdf annotation key '{other}'")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whiteboard_yaml_roundtrips_and_enforces_caps_and_safety() {
        let doc = WhiteboardDocument {
            version: 1,
            title: "Architecture \"v4\"".to_owned(),
            shapes: vec![WhiteboardShape {
                id: "s1".to_owned(),
                kind: WhiteboardShapeKind::PageEmbed,
                x_bp: 1_000,
                y_bp: 2_000,
                w_bp: 3_000,
                h_bp: 1_500,
                label: "Core\nLine".to_owned(),
                target: "pages/core.md".to_owned(),
                from_id: None,
                to_id: None,
                color: None,
            }],
        };
        let yaml = render_whiteboard_yaml(&doc).unwrap_or_else(|e| panic!("render: {e}"));
        let parsed = parse_whiteboard_yaml(&yaml).unwrap_or_else(|e| panic!("parse: {e}"));
        assert_eq!(parsed, doc);

        assert!(parse_whiteboard_yaml("version: 1\ntitle: &a \"x\"\nshapes: []\n").is_err());
        assert!(parse_whiteboard_yaml("version: 1\ntitle: \"<svg/>\"\nshapes: []\n").is_err());

        let mut too_many = doc.clone();
        too_many.shapes = (0..=MAX_WHITEBOARD_SHAPES)
            .map(|i| WhiteboardShape {
                id: format!("s{i}"),
                kind: WhiteboardShapeKind::Rect,
                x_bp: 0,
                y_bp: 0,
                w_bp: 100,
                h_bp: 100,
                label: String::new(),
                target: String::new(),
                from_id: None,
                to_id: None,
                color: None,
            })
            .collect();
        assert!(render_whiteboard_yaml(&too_many).is_err());
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "editor"))]
    #[test]
    fn passive_edn_import_strips_script_and_svg_nodes() {
        let edn = r#"
{:shapes [
  {:text "Safe box"}
  {:script "alert(1)"}
  {:custom-js "evil()"}
  {:html "<svg onload=x>"}
  {:page-name "Architecture"}
]}
"#;
        let (doc, warnings) =
            import_logseq_edn_whiteboard("Board", edn).unwrap_or_else(|e| panic!("import: {e}"));
        assert_eq!(doc.shapes.len(), 2);
        assert_eq!(warnings.len(), 3);
        assert_eq!(doc.shapes[0].label, "Safe box");
        assert_eq!(doc.shapes[1].target, "Architecture");
    }

    #[test]
    fn pdf_annot_yaml_roundtrips_and_validates_paths() {
        let sidecar = PdfAnnotationSidecar {
            version: 1,
            pdf_stem: "paper-2026".to_owned(),
            annotations: vec![PdfAnnotation {
                id: "a1".to_owned(),
                page: 3,
                kind: PdfAnnotKind::Highlight,
                x_bp: 500,
                y_bp: 1_200,
                w_bp: 4_000,
                h_bp: 300,
                color: "#fde047".to_owned(),
                note_redacted: "Key bound".to_owned(),
                quote_redacted: None,
                block_uuid: None,
            }],
        };
        let yaml = render_pdf_annot_yaml(&sidecar).unwrap_or_else(|e| panic!("render: {e}"));
        let parsed = parse_pdf_annot_yaml(&yaml).unwrap_or_else(|e| panic!("parse: {e}"));
        assert_eq!(parsed, sidecar);

        assert_eq!(
            whiteboard_rel_path("arch-1").ok(),
            Some("whiteboards/arch-1.srx-board.yaml".to_owned())
        );
        assert_eq!(
            pdf_annot_rel_path("paper-2026").ok(),
            Some("assets/paper-2026.pdf.annot.yaml".to_owned())
        );
        for bad in ["../evil", "a/b", "CON", "bad.svg", "", "a\u{202E}b", "a\\b"] {
            assert!(
                whiteboard_rel_path(bad).is_err(),
                "expected reject: {bad:?}"
            );
            assert!(pdf_annot_rel_path(bad).is_err(), "expected reject: {bad:?}");
        }
    }

    #[test]
    fn batch_ay_hardens_xss_split_invisible_edn_and_sidecar_invariants() {
        assert!(whiteboard_rel_path("a\u{3164}b").is_err());
        assert!(pdf_annot_rel_path("a\u{3164}b").is_err());

        for bad_wb in [
            "version: 1\ntitle: \"<\u{200B}svg/>\"\nshapes: []\n",
            "version: 1\ntitle: \"vbscript:alert(1)\"\nshapes: []\n",
            "version: 1\ntitle: \"data:text/html,hi\"\nshapes: []\n",
            "version: 1\ntitle: \"onload=1\"\nshapes: []\n",
            "version: 1\ntitle: \"ok\"\nshapes:\n  - id: \"s1\"\n    kind: page_embed\n    x_bp: 0\n    y_bp: 0\n    w_bp: 100\n    h_bp: 100\n    label: \"x\"\n    target: \"../../.env\"\n",
        ] {
            assert!(
                parse_whiteboard_yaml(bad_wb).is_err(),
                "expected whiteboard reject for {bad_wb:?}"
            );
        }

        for bad_pdf in [
            "version: 1\nannotations: []\n",
            "version: 0\npdf_stem: \"paper\"\nannotations: []\n",
            "version: 1\npdf_stem: \"paper\"\nannotations:\n  - id: \"a1\"\n    page: 0\n    kind: highlight\n    x_bp: 0\n    y_bp: 0\n    w_bp: 100\n    h_bp: 100\n    color: \"#fff\"\n    note_redacted: \"ok\"\n",
            "version: 1\npdf_stem: \"paper\"\nannotations:\n  - id: \"a1\"\n    page: 1\n    kind: highlight\n    x_bp: 0\n    y_bp: 0\n    w_bp: 100\n    h_bp: 100\n    color: \"red;background:url(x)\"\n    note_redacted: \"ok\"\n",
        ] {
            assert!(
                parse_pdf_annot_yaml(bad_pdf).is_err(),
                "expected pdf sidecar reject for {bad_pdf:?}"
            );
        }

        #[cfg(all(not(target_arch = "wasm32"), feature = "editor"))]
        {
            assert!(import_logseq_edn_whiteboard("<script>x</script>", "{:shapes []}").is_err());
            let (doc, warnings) = import_logseq_edn_whiteboard(
                "Clean",
                "{:shapes [\n  {:text \"Quoted \\\"ok\\\"\"}\n  {:page-name \"../../.env\"}\n]}\n",
            )
            .unwrap_or_else(|e| panic!("edn import: {e}"));
            assert_eq!(doc.shapes.len(), 1);
            assert_eq!(doc.shapes[0].label, "Quoted \"ok\"");
            assert_eq!(warnings.len(), 1);
        }
    }
}
