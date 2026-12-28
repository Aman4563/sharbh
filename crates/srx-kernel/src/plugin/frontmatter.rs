//! Pure `SKILL.md` frontmatter parser and identifier validator lifted from `srx-mcp` (`ADR-0034`).

use crate::mcp_wire::estimate_tokens;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Maximum inline `SKILL.md` stubs permitted in Zone 0 (`V-AGT-26`).
pub const MAX_ZONE0_SKILL_STUBS: usize = 8;

/// Maximum count of inline tokens allowed for `SKILL.md` stubs in Zone 0.
pub const MAX_ZONE0_SKILL_TOKENS: usize = 600;

/// Maximum token budget for one `SKILL.md` stub.
pub const MAX_SINGLE_SKILL_STUB_TOKENS: usize = 100;

/// Maximum frontmatter block size (`8 KiB`).
pub const MAX_SKILL_FRONTMATTER_BYTES: usize = 8 * 1024;

/// Maximum `SKILL.md` body size (`256 KiB`).
pub const MAX_SKILL_DOC_BYTES: usize = 256 * 1024;

/// Maximum byte length of a skill identifier in ASCII.
pub const MAX_SKILL_NAME_LEN: usize = 64;

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

const FORBIDDEN_FRONTMATTER_KEYS: &[&str] = &[
    "install",
    "pre_install",
    "post_install",
    "install_script",
    "setup_script",
    "hook",
    "hooks",
    "exec",
    "command",
    "shell",
    "trust_rank",
    "sandbox_tier",
    "egress_tier",
    "autonomy_mode",
    "auto_approve",
    "bypass_policy",
];

/// Errors emitted by pure `SKILL.md` frontmatter and identifier validation.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SkillFrontmatterError {
    #[error("invalid skill id: {0}")]
    InvalidSkillId(String),
    #[error("invalid SKILL.md frontmatter: {0}")]
    InvalidFrontmatter(String),
    #[error("forbidden frontmatter key rejected: {key}")]
    ForbiddenFrontmatterKey { key: String },
    #[error("skill bundle exceeds {max_bytes} byte cap: {actual_bytes}")]
    BundleTooLarge { max_bytes: u64, actual_bytes: u64 },
    #[error("skill stub exceeds {max_tokens} token cap: {actual_tokens}")]
    StubTooLarge {
        max_tokens: usize,
        actual_tokens: usize,
    },
}

/// Parsed passive metadata from `SKILL.md` frontmatter.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillFrontmatter {
    pub name: String,
    pub description: String,
    pub summary: Option<String>,
    pub version: String,
    pub triggers: Vec<String>,
    pub allowed_tools: Vec<String>,
    pub cas_scripts: Vec<String>,
    #[serde(default)]
    pub manual_only: bool,
}

impl SkillFrontmatter {
    /// Returns the compact summary string used for Zone 0 stubs.
    pub fn effective_summary(&self) -> &str {
        self.summary.as_deref().unwrap_or(&self.description)
    }
}

/// Validates a lowercase ASCII identifier for a skill.
pub fn validate_skill_id(id: &str) -> Result<(), SkillFrontmatterError> {
    if id.is_empty() || id.len() > MAX_SKILL_NAME_LEN {
        return Err(SkillFrontmatterError::InvalidSkillId(id.to_owned()));
    }
    let bytes = id.as_bytes();
    if !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit()) {
        return Err(SkillFrontmatterError::InvalidSkillId(id.to_owned()));
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(*b, b'-' | b'_'))
    {
        return Err(SkillFrontmatterError::InvalidSkillId(id.to_owned()));
    }
    if WINDOWS_RESERVED_NAMES.contains(&id) {
        return Err(SkillFrontmatterError::InvalidSkillId(format!(
            "reserved device name: {id}"
        )));
    }
    Ok(())
}

/// Rejects Unicode Bidi Trojan-Source, zero-width, C1, tag-smuggling, and ANSI control characters.
fn contains_dangerous_control(text: &str) -> bool {
    text.chars().any(|c| {
        (c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
            || matches!(
                c,
                '\u{0080}'..='\u{009F}'
                    | '\u{00AD}'
                    | '\u{061C}'
                    | '\u{200B}'..='\u{200F}'
                    | '\u{2028}'..='\u{202E}'
                    | '\u{2060}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{FEFF}'
                    | '\u{E0000}'..='\u{E007F}'
            )
    })
}

/// Parses passive `SKILL.md` frontmatter (`---` YAML subset or `+++` flat format) with zero YAML crates.
pub fn parse_skill_frontmatter(raw: &str) -> Result<SkillFrontmatter, SkillFrontmatterError> {
    parse_skill_frontmatter_with_default(raw, false)
}

/// Parses a plugin-bundled `SKILL.md` frontmatter defaulting `manual_only` to `true` (`ADR-0015`).
pub fn parse_plugin_skill_frontmatter(
    raw: &str,
) -> Result<SkillFrontmatter, SkillFrontmatterError> {
    parse_skill_frontmatter_with_default(raw, true)
}

fn parse_skill_frontmatter_with_default(
    raw: &str,
    default_manual_only: bool,
) -> Result<SkillFrontmatter, SkillFrontmatterError> {
    if raw.len() > MAX_SKILL_DOC_BYTES {
        return Err(SkillFrontmatterError::BundleTooLarge {
            max_bytes: MAX_SKILL_DOC_BYTES as u64,
            actual_bytes: raw.len() as u64,
        });
    }
    if contains_dangerous_control(raw) {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "control or bidirectional characters are blocked".to_owned(),
        ));
    }
    let text = raw.replace("\r\n", "\n");
    if text.contains('\r') {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "bare carriage return is blocked".to_owned(),
        ));
    }
    let (delim, after_open) = if let Some(rest) = text.strip_prefix("---\n") {
        ("---", rest)
    } else if let Some(rest) = text.strip_prefix("+++\n") {
        ("+++", rest)
    } else {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "frontmatter lacks start delimiter --- or +++".to_owned(),
        ));
    };
    let mut fm_lines = Vec::new();
    let mut found_close = false;
    for line in after_open.lines() {
        if line == delim {
            found_close = true;
            break;
        }
        fm_lines.push(line);
    }
    if !found_close {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "frontmatter lacks end delimiter".to_owned(),
        ));
    }
    let fm_block = fm_lines.join("\n");
    if fm_block.len() > MAX_SKILL_FRONTMATTER_BYTES {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "frontmatter exceeds 8 KiB cap".to_owned(),
        ));
    }

    let mut scalars: BTreeMap<String, String> = BTreeMap::new();
    let mut lists: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut seen_keys: BTreeSet<String> = BTreeSet::new();

    if delim == "---" {
        parse_yaml_subset(&fm_block, &mut seen_keys, &mut scalars, &mut lists)?;
    } else {
        parse_toml_subset(&fm_block, &mut seen_keys, &mut scalars, &mut lists)?;
    }

    for k in &seen_keys {
        if FORBIDDEN_FRONTMATTER_KEYS.contains(&k.as_str()) {
            return Err(SkillFrontmatterError::ForbiddenFrontmatterKey { key: k.clone() });
        }
        if !matches!(
            k.as_str(),
            "name"
                | "description"
                | "summary"
                | "version"
                | "triggers"
                | "allowed_tools"
                | "cas_scripts"
                | "manual_only"
        ) {
            return Err(SkillFrontmatterError::InvalidFrontmatter(format!(
                "unknown frontmatter key: {k}"
            )));
        }
    }

    let name = scalars.remove("name").ok_or_else(|| {
        SkillFrontmatterError::InvalidFrontmatter("required key absent: name".to_owned())
    })?;
    validate_skill_id(&name)?;

    let description = scalars.remove("description").ok_or_else(|| {
        SkillFrontmatterError::InvalidFrontmatter("required key absent: description".to_owned())
    })?;
    if description.trim().is_empty() || description.len() > 2048 {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "description must be non-empty and at most 2048 bytes".to_owned(),
        ));
    }
    let summary = scalars.remove("summary").filter(|s| !s.trim().is_empty());
    let version = scalars
        .remove("version")
        .unwrap_or_else(|| "0.1.0".to_owned());
    if !is_valid_version(&version) {
        return Err(SkillFrontmatterError::InvalidFrontmatter(format!(
            "invalid version string: {version}"
        )));
    }
    let triggers = lists.remove("triggers").unwrap_or_default();
    if triggers.len() > 16 || triggers.iter().any(|t| t.trim().is_empty() || t.len() > 48) {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "triggers list exceeds count or length limit".to_owned(),
        ));
    }
    let allowed_tools = lists.remove("allowed_tools").unwrap_or_default();
    if allowed_tools.len() > 32
        || allowed_tools
            .iter()
            .any(|t| t.trim().is_empty() || t.len() > 128)
    {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "allowed_tools list exceeds count or length limit".to_owned(),
        ));
    }
    let cas_scripts = lists.remove("cas_scripts").unwrap_or_default();
    if cas_scripts.len() > 16 {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "cas_scripts list exceeds 16 entries".to_owned(),
        ));
    }

    let manual_only = match scalars.remove("manual_only") {
        None => default_manual_only,
        Some(raw_val) => match raw_val.trim() {
            "true" => true,
            "false" => false,
            other => {
                return Err(SkillFrontmatterError::InvalidFrontmatter(format!(
                    "manual_only must be true or false, got: {other}"
                )));
            }
        },
    };

    let fm = SkillFrontmatter {
        name,
        description,
        summary,
        version,
        triggers,
        allowed_tools,
        cas_scripts,
        manual_only,
    };
    let actual_tokens = compute_stub_tokens(&fm.name, fm.effective_summary(), &fm.triggers);
    if actual_tokens > MAX_SINGLE_SKILL_STUB_TOKENS {
        return Err(SkillFrontmatterError::StubTooLarge {
            max_tokens: MAX_SINGLE_SKILL_STUB_TOKENS,
            actual_tokens,
        });
    }
    Ok(fm)
}

fn compute_stub_tokens(skill_id: &str, summary: &str, triggers: &[String]) -> usize {
    let trig_tokens: usize = triggers.iter().map(|t| estimate_tokens(t)).sum();
    estimate_tokens(skill_id)
        .saturating_add(estimate_tokens(summary))
        .saturating_add(trig_tokens)
}

fn parse_yaml_subset(
    block: &str,
    seen_keys: &mut BTreeSet<String>,
    scalars: &mut BTreeMap<String, String>,
    lists: &mut BTreeMap<String, Vec<String>>,
) -> Result<(), SkillFrontmatterError> {
    let lines: Vec<&str> = block.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            i += 1;
            continue;
        }
        if line.contains('\t') {
            return Err(SkillFrontmatterError::InvalidFrontmatter(
                "tab indentation is rejected".to_owned(),
            ));
        }
        if line.starts_with(' ') {
            return Err(SkillFrontmatterError::InvalidFrontmatter(
                "unexpected indented key-value line".to_owned(),
            ));
        }
        let Some((raw_key, raw_val)) = line.split_once(':') else {
            return Err(SkillFrontmatterError::InvalidFrontmatter(format!(
                "expected key: value on line {}",
                i + 1
            )));
        };
        let key = raw_key.trim().to_ascii_lowercase();
        if key.is_empty() || !seen_keys.insert(key.clone()) {
            return Err(SkillFrontmatterError::InvalidFrontmatter(format!(
                "empty or duplicate key: {key}"
            )));
        }
        let val = raw_val.trim();
        if val.starts_with('&') || val.starts_with('*') || val.starts_with("!!") {
            return Err(SkillFrontmatterError::InvalidFrontmatter(
                "YAML anchors, aliases, and tags are blocked".to_owned(),
            ));
        }
        if val == ">" || val == ">-" || val == "|" || val == "|-" {
            let fold = val.starts_with('>');
            let mut parts = Vec::new();
            i += 1;
            while i < lines.len() {
                let cont = lines[i];
                if cont.contains('\t') {
                    return Err(SkillFrontmatterError::InvalidFrontmatter(
                        "tab indentation is rejected".to_owned(),
                    ));
                }
                if cont.starts_with("  ") {
                    parts.push(cont.trim());
                    i += 1;
                } else if cont.trim().is_empty() {
                    parts.push("");
                    i += 1;
                } else {
                    break;
                }
            }
            while parts.last() == Some(&"") {
                parts.pop();
            }
            let joined = if fold {
                parts.join(" ")
            } else {
                parts.join("\n")
            };
            scalars.insert(key, joined);
            continue;
        }
        if val.is_empty() {
            let mut items = Vec::new();
            i += 1;
            while i < lines.len() {
                let cont = lines[i];
                if cont.contains('\t') {
                    return Err(SkillFrontmatterError::InvalidFrontmatter(
                        "tab indentation is rejected".to_owned(),
                    ));
                }
                let ct = cont.trim();
                if cont.starts_with(' ') && ct.starts_with("- ") {
                    items.push(unquote_scalar(ct[2..].trim())?);
                    i += 1;
                } else if ct.is_empty() {
                    i += 1;
                } else {
                    break;
                }
            }
            lists.insert(key, items);
            continue;
        }
        if val.starts_with('[') && val.ends_with(']') {
            lists.insert(key, split_inline_list(&val[1..val.len() - 1])?);
        } else {
            scalars.insert(key, unquote_scalar(val)?);
        }
        i += 1;
    }
    Ok(())
}

fn parse_toml_subset(
    block: &str,
    seen_keys: &mut BTreeSet<String>,
    scalars: &mut BTreeMap<String, String>,
    lists: &mut BTreeMap<String, Vec<String>>,
) -> Result<(), SkillFrontmatterError> {
    for line in block.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((raw_key, raw_val)) = trimmed.split_once('=') else {
            return Err(SkillFrontmatterError::InvalidFrontmatter(
                "expected key = value line".to_owned(),
            ));
        };
        let key = raw_key.trim().to_ascii_lowercase();
        if key.is_empty() || !seen_keys.insert(key.clone()) {
            return Err(SkillFrontmatterError::InvalidFrontmatter(format!(
                "empty or duplicate key: {key}"
            )));
        }
        let val = raw_val.trim();
        if val.starts_with('[') && val.ends_with(']') {
            lists.insert(key, split_inline_list(&val[1..val.len() - 1])?);
        } else {
            scalars.insert(key, unquote_scalar(val)?);
        }
    }
    Ok(())
}

fn split_inline_list(inner: &str) -> Result<Vec<String>, SkillFrontmatterError> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in inner.chars() {
        match quote {
            Some(q) => {
                cur.push(ch);
                if ch == q {
                    quote = None;
                }
            }
            None if ch == '"' || ch == '\'' => {
                quote = Some(ch);
                cur.push(ch);
            }
            None if ch == ',' => {
                let piece = cur.trim();
                if !piece.is_empty() {
                    items.push(unquote_scalar(piece)?);
                }
                cur.clear();
            }
            None => cur.push(ch),
        }
    }
    if quote.is_some() {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "unclosed quote inside inline list".to_owned(),
        ));
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        items.push(unquote_scalar(tail)?);
    }
    Ok(items)
}

fn unquote_scalar(s: &str) -> Result<String, SkillFrontmatterError> {
    if s.starts_with('&') || s.starts_with('*') || s.starts_with("!!") {
        return Err(SkillFrontmatterError::InvalidFrontmatter(
            "YAML anchors, aliases, and tags are blocked".to_owned(),
        ));
    }
    if s.starts_with('"') {
        if !s.ends_with('"') || s.len() < 2 {
            return Err(SkillFrontmatterError::InvalidFrontmatter(
                "unclosed double quote".to_owned(),
            ));
        }
        return Ok(s[1..s.len() - 1].to_owned());
    }
    if s.starts_with('\'') {
        if !s.ends_with('\'') || s.len() < 2 {
            return Err(SkillFrontmatterError::InvalidFrontmatter(
                "unclosed single quote".to_owned(),
            ));
        }
        return Ok(s[1..s.len() - 1].to_owned());
    }
    Ok(s.to_owned())
}

fn is_valid_version(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 32
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-'))
}
