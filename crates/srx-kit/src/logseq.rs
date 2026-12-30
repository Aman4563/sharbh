//! Clean-room passive one-way Logseq `config.edn` importer (`design/outliner.md` Wave 2A).
//!
//! Reads a user-selected Logseq vault directory or `logseq/config.edn` strictly read-only,
//! enforces `1 MiB`, nesting depth `16`, and entry cap `2,048`, validates directory paths
//! through `srx-policy`, checks shortcuts with [`SafetyCapsuleLock`], warns on `:org`,
//! and strips `:custom.js`, `:custom.css`, `:macros`, `:default-queries`, and `:view`.

use crate::overlay::{KeybindingRule, SafetyCapsuleLock};
use crate::sublime::ImportReport;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;
use thiserror::Error;

/// Maximum input bytes accepted for passive Logseq `config.edn` import (`1 MiB`).
pub const MAX_LOGSEQ_IMPORT_BYTES: usize = 1024 * 1024;
/// Maximum EDN collection nesting depth accepted during import.
pub const MAX_LOGSEQ_EDN_DEPTH: usize = 16;
/// Maximum total AST entries accepted during one EDN parse.
pub const MAX_LOGSEQ_ENTRIES: usize = 2_048;

/// Errors emitted by the passive Logseq EDN importer.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LogseqImportError {
    #[error("logseq config exceeds maximum size ({limit} bytes)")]
    TooLarge { limit: usize },
    #[error("logseq config exceeds maximum EDN nesting depth ({limit})")]
    DepthExceeded { limit: usize },
    #[error("logseq config exceeds maximum EDN entry count ({limit})")]
    TooManyEntries { limit: usize },
    #[error("logseq config EDN parse error: {0}")]
    Parse(String),
    #[error("logseq config I/O error: {0}")]
    Io(String),
}

/// Result returned by [`import_logseq_config_edn`] and [`import_logseq_vault_dir`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogseqImportOutcome {
    pub pages_dir: String,
    pub journals_dir: String,
    pub preferred_format: String,
    pub preferred_workflow: String,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub default_home: Option<String>,
    #[serde(default)]
    pub macros: std::collections::BTreeMap<String, String>,
    pub shortcuts: Vec<KeybindingRule>,
    pub warnings: Vec<String>,
    pub report: ImportReport,
    pub rendered_toml: String,
}

fn sanitize_logseq_page_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > 128
        || trimmed.contains("..")
        || trimmed.starts_with('/')
        || trimmed.ends_with('/')
        || trimmed.chars().any(char::is_control)
    {
        return None;
    }
    Some(trimmed.to_owned())
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum EdnValue {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Keyword(String),
    Symbol(String),
    Map(Vec<(EdnValue, EdnValue)>),
    Vec(Vec<EdnValue>),
    Set(Vec<EdnValue>),
}

/// Parses one or more top-level EDN values using the bounded passive reader.
pub(crate) fn parse_edn_stream(
    raw: &str,
    max_bytes: usize,
) -> Result<Vec<EdnValue>, LogseqImportError> {
    if raw.len() > max_bytes {
        return Err(LogseqImportError::TooLarge { limit: max_bytes });
    }
    let mut parser = EdnParser::new(raw);
    let mut out = Vec::new();
    loop {
        parser.skip_ws_and_comments();
        if parser.pos >= parser.bytes.len() {
            break;
        }
        out.push(parser.parse_value(0)?);
    }
    Ok(out)
}

struct EdnParser<'a> {
    bytes: &'a [u8],
    src: &'a str,
    pos: usize,
    entries: usize,
}

impl<'a> EdnParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            src,
            pos: 0,
            entries: 0,
        }
    }

    fn bump_entries(&mut self) -> Result<(), LogseqImportError> {
        self.entries = self.entries.saturating_add(1);
        if self.entries > MAX_LOGSEQ_ENTRIES {
            return Err(LogseqImportError::TooManyEntries {
                limit: MAX_LOGSEQ_ENTRIES,
            });
        }
        Ok(())
    }

    fn skip_ws_and_comments(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' | b',' => self.pos += 1,
                b';' => {
                    while self.pos < self.bytes.len() && self.bytes[self.pos] != b'\n' {
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<EdnValue, LogseqImportError> {
        if depth > MAX_LOGSEQ_EDN_DEPTH {
            return Err(LogseqImportError::DepthExceeded {
                limit: MAX_LOGSEQ_EDN_DEPTH,
            });
        }
        self.skip_ws_and_comments();
        let Some(&b) = self.bytes.get(self.pos) else {
            return Err(LogseqImportError::Parse("unexpected EOF".to_owned()));
        };
        match b {
            b'{' => self.parse_map(depth + 1),
            b'[' => self.parse_vec(b']', depth + 1),
            b'(' => self.parse_vec(b')', depth + 1),
            b'#' => {
                if self.bytes.get(self.pos + 1) == Some(&b'{') {
                    self.pos += 2;
                    let items = self.parse_seq_until(b'}', depth + 1)?;
                    Ok(EdnValue::Set(items))
                } else if self.bytes.get(self.pos + 1) == Some(&b'_') {
                    self.pos += 2;
                    let _discarded = self.parse_value(depth + 1)?;
                    self.parse_value(depth)
                } else {
                    Err(LogseqImportError::Parse(
                        "EDN reader tags/macros are rejected".to_owned(),
                    ))
                }
            }
            b'"' => self.parse_string().map(EdnValue::Str),
            b':' => self.parse_keyword(),
            _ => self.parse_atom(),
        }
    }

    fn parse_map(&mut self, depth: usize) -> Result<EdnValue, LogseqImportError> {
        if depth > MAX_LOGSEQ_EDN_DEPTH {
            return Err(LogseqImportError::DepthExceeded {
                limit: MAX_LOGSEQ_EDN_DEPTH,
            });
        }
        self.pos += 1; // '{'
        let mut pairs = Vec::new();
        loop {
            self.skip_ws_and_comments();
            let Some(&b) = self.bytes.get(self.pos) else {
                return Err(LogseqImportError::Parse("unclosed '{' in EDN".to_owned()));
            };
            if b == b'}' {
                self.pos += 1;
                return Ok(EdnValue::Map(pairs));
            }
            let key = self.parse_value(depth)?;
            let val = self.parse_value(depth)?;
            self.bump_entries()?;
            pairs.push((key, val));
        }
    }

    fn parse_vec(&mut self, close: u8, depth: usize) -> Result<EdnValue, LogseqImportError> {
        if depth > MAX_LOGSEQ_EDN_DEPTH {
            return Err(LogseqImportError::DepthExceeded {
                limit: MAX_LOGSEQ_EDN_DEPTH,
            });
        }
        self.pos += 1; // '[' or '('
        let items = self.parse_seq_until(close, depth)?;
        Ok(EdnValue::Vec(items))
    }

    fn parse_seq_until(
        &mut self,
        close: u8,
        depth: usize,
    ) -> Result<Vec<EdnValue>, LogseqImportError> {
        let mut items = Vec::new();
        loop {
            self.skip_ws_and_comments();
            let Some(&b) = self.bytes.get(self.pos) else {
                return Err(LogseqImportError::Parse(
                    "unclosed EDN collection".to_owned(),
                ));
            };
            if b == close {
                self.pos += 1;
                return Ok(items);
            }
            let item = self.parse_value(depth)?;
            self.bump_entries()?;
            items.push(item);
        }
    }

    fn parse_string(&mut self) -> Result<String, LogseqImportError> {
        self.pos += 1; // opening '"'
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let rest = &self.src[self.pos..];
            let Some(ch) = rest.chars().next() else {
                break;
            };
            self.pos += ch.len_utf8();
            match ch {
                '"' => return Ok(out),
                '\\' => {
                    let esc_rest = &self.src[self.pos..];
                    let Some(esc) = esc_rest.chars().next() else {
                        return Err(LogseqImportError::Parse("unterminated escape".to_owned()));
                    };
                    self.pos += esc.len_utf8();
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let hex = self.src.get(self.pos..self.pos + 4).ok_or_else(|| {
                                LogseqImportError::Parse("truncated \\u escape".to_owned())
                            })?;
                            let code = u32::from_str_radix(hex, 16).map_err(|_| {
                                LogseqImportError::Parse("invalid \\u hex escape".to_owned())
                            })?;
                            let decoded = char::from_u32(code).ok_or_else(|| {
                                LogseqImportError::Parse("invalid Unicode scalar in \\u".to_owned())
                            })?;
                            out.push(decoded);
                            self.pos += 4;
                        }
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
        Err(LogseqImportError::Parse("unterminated string".to_owned()))
    }

    fn parse_token(&mut self) -> &'a str {
        let start = self.pos;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' | b',' | b';' | b'{' | b'}' | b'[' | b']' | b'('
                | b')' | b'"' => break,
                _ => self.pos += 1,
            }
        }
        &self.src[start..self.pos]
    }

    fn parse_keyword(&mut self) -> Result<EdnValue, LogseqImportError> {
        self.pos += 1; // ':'
        let tok = self.parse_token();
        if tok.is_empty() {
            return Err(LogseqImportError::Parse("empty EDN keyword".to_owned()));
        }
        self.bump_entries()?;
        Ok(EdnValue::Keyword(tok.to_owned()))
    }

    fn parse_atom(&mut self) -> Result<EdnValue, LogseqImportError> {
        let tok = self.parse_token();
        if tok.is_empty() {
            return Err(LogseqImportError::Parse(format!(
                "unexpected token at byte {}",
                self.pos
            )));
        }
        self.bump_entries()?;
        match tok {
            "nil" => Ok(EdnValue::Nil),
            "true" => Ok(EdnValue::Bool(true)),
            "false" => Ok(EdnValue::Bool(false)),
            _ => {
                if let Ok(n) = tok.parse::<i64>() {
                    Ok(EdnValue::Int(n))
                } else if let Ok(f) = tok.parse::<f64>()
                    && f.is_finite()
                {
                    Ok(EdnValue::Float(f))
                } else {
                    Ok(EdnValue::Symbol(tok.to_owned()))
                }
            }
        }
    }
}

fn contains_view_keyword(val: &EdnValue) -> bool {
    match val {
        EdnValue::Keyword(k) => k == "view",
        EdnValue::Map(pairs) => pairs
            .iter()
            .any(|(k, v)| contains_view_keyword(k) || contains_view_keyword(v)),
        EdnValue::Vec(items) | EdnValue::Set(items) => items.iter().any(contains_view_keyword),
        _ => false,
    }
}

fn normalize_logseq_chord(raw: &str) -> String {
    raw.split('+')
        .map(|part| match part.trim().to_ascii_lowercase().as_str() {
            "mod" | "cmd" | "super" => "Primary".to_owned(),
            "ctrl" | "control" => "Ctrl".to_owned(),
            "alt" | "opt" | "option" => "Alt".to_owned(),
            "shift" => "Shift".to_owned(),
            "esc" | "escape" => "Esc".to_owned(),
            other if other.len() == 1 => other.to_ascii_uppercase(),
            other => other.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

fn map_logseq_shortcut_command(action: &str) -> Option<&'static str> {
    match action {
        "editor/open-journals" | "go/journals" => Some("outliner.open_journal"),
        "editor/toggle-brackets" => Some("outliner.toggle_raw"),
        "go/search" | "search" => Some("find.in_files"),
        "go/home" => Some("outliner.open_home"),
        "ui/toggle-right-sidebar" => Some("drawer.toggle_block_stack"),
        _ => None,
    }
}

fn escape_toml_basic(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) <= 0x1F || (c as u32) == 0x7F => {
                out.push_str(&format!("\\u{:04X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Parses and validates a raw Logseq `config.edn` string without executing any code.
pub fn import_logseq_config_edn(raw: &str) -> Result<LogseqImportOutcome, LogseqImportError> {
    if raw.len() > MAX_LOGSEQ_IMPORT_BYTES {
        return Err(LogseqImportError::TooLarge {
            limit: MAX_LOGSEQ_IMPORT_BYTES,
        });
    }
    let mut parser = EdnParser::new(raw);
    let root = parser.parse_value(0)?;
    parser.skip_ws_and_comments();
    if parser.pos < parser.bytes.len() {
        return Err(LogseqImportError::Parse(
            "trailing tokens after root EDN map".to_owned(),
        ));
    }
    let EdnValue::Map(entries) = root else {
        return Err(LogseqImportError::Parse(
            "Logseq config.edn root must be an EDN map".to_owned(),
        ));
    };

    let mut pages_dir = "pages".to_owned();
    let mut journals_dir = "journals".to_owned();
    let mut preferred_format = "markdown".to_owned();
    let mut preferred_workflow = "now".to_owned();
    let mut favorites: Vec<String> = Vec::new();
    let mut default_home: Option<String> = None;
    let mut shortcuts = Vec::new();
    let mut macros = std::collections::BTreeMap::new();
    let mut warnings = Vec::new();
    let mut report = ImportReport::default();

    for (key, val) in entries {
        let EdnValue::Keyword(k) = key else {
            continue;
        };
        match k.as_str() {
            "pages-directory" => {
                if let EdnValue::Str(dir) = val {
                    if srx_policy::is_safe_vault_rel_path(&dir) {
                        pages_dir = dir;
                        report.imported_count = report.imported_count.saturating_add(1);
                    } else {
                        report.rejected_paths.push(dir);
                        warnings.push(
                            "rejected unsafe :pages-directory; kept default 'pages'".to_owned(),
                        );
                    }
                }
            }
            "journals-directory" => {
                if let EdnValue::Str(dir) = val {
                    if srx_policy::is_safe_vault_rel_path(&dir) {
                        journals_dir = dir;
                        report.imported_count = report.imported_count.saturating_add(1);
                    } else {
                        report.rejected_paths.push(dir);
                        warnings.push(
                            "rejected unsafe :journals-directory; kept default 'journals'"
                                .to_owned(),
                        );
                    }
                }
            }
            "preferred-format" => {
                let raw_fmt = match val {
                    EdnValue::Keyword(f) | EdnValue::Str(f) => f.to_ascii_lowercase(),
                    _ => String::new(),
                };
                if raw_fmt == "org" {
                    preferred_format = "org".to_owned();
                    warnings.push(
                        ":preferred-format :org imported in passive OrgOutliner mode (zero Babel exec)"
                            .to_owned(),
                    );
                    report.imported_count = report.imported_count.saturating_add(1);
                } else if raw_fmt == "markdown" {
                    preferred_format = "markdown".to_owned();
                    report.imported_count = report.imported_count.saturating_add(1);
                }
            }
            "preferred-workflow" => {
                if let EdnValue::Keyword(wf) | EdnValue::Str(wf) = val {
                    preferred_workflow = wf.to_ascii_lowercase();
                    report.imported_count = report.imported_count.saturating_add(1);
                }
            }
            "favorites" => {
                if let EdnValue::Vec(items) | EdnValue::Set(items) = val {
                    let mut added_any = false;
                    for item in items {
                        let EdnValue::Str(raw_name) = item else {
                            continue;
                        };
                        if let Some(clean) = sanitize_logseq_page_name(&raw_name) {
                            if favorites.len() < 64 && !favorites.iter().any(|f| f == &clean) {
                                favorites.push(clean);
                                added_any = true;
                            }
                        } else {
                            report.rejected_paths.push(raw_name);
                            warnings.push("rejected unsafe :favorites entry".to_owned());
                        }
                    }
                    if added_any {
                        report.imported_count = report.imported_count.saturating_add(1);
                    }
                }
            }
            "default-home" => {
                let candidate = match val {
                    EdnValue::Str(s) => Some(s),
                    EdnValue::Map(pairs) => pairs.into_iter().find_map(|(mk, mv)| match (mk, mv) {
                        (EdnValue::Keyword(k), EdnValue::Str(s)) if k == "page" => Some(s),
                        _ => None,
                    }),
                    _ => None,
                };
                if let Some(raw_home) = candidate {
                    if let Some(clean) = sanitize_logseq_page_name(&raw_home) {
                        default_home = Some(clean);
                        report.imported_count = report.imported_count.saturating_add(1);
                    } else {
                        report.rejected_paths.push(raw_home);
                        warnings.push("rejected unsafe :default-home entry".to_owned());
                    }
                }
            }
            "custom.js" | "custom-js" => {
                warnings.push("stripped :custom.js (arbitrary JS execution forbidden)".to_owned());
                report.skipped_commands.push(format!(":{k}"));
            }
            "custom.css" | "custom-css" => {
                warnings.push("stripped :custom.css (custom CSS injection forbidden)".to_owned());
                report.skipped_commands.push(format!(":{k}"));
            }
            "macros" => {
                if let EdnValue::Map(entries) = val {
                    for (mk, mv) in entries {
                        if macros.len() >= 64 {
                            warnings.push("capped :macros at 64 entries".to_owned());
                            break;
                        }
                        let name = match mk {
                            EdnValue::Keyword(s) | EdnValue::Str(s) => {
                                s.trim().to_ascii_lowercase()
                            }
                            _ => continue,
                        };
                        let nbytes = name.as_bytes();
                        let valid_name = !nbytes.is_empty()
                            && nbytes.len() <= 32
                            && nbytes[0].is_ascii_alphabetic()
                            && nbytes[1..]
                                .iter()
                                .all(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
                            && !matches!(
                                name.as_str(),
                                "embed"
                                    | "embed-code"
                                    | "embed-thread"
                                    | "embed-terminal"
                                    | "cloze"
                                    | "query"
                                    | "video"
                                    | "renderer"
                            );
                        let EdnValue::Str(tpl) = mv else {
                            warnings.push(format!("stripped non-string :macros entry :{name}"));
                            report.skipped_commands.push(format!(":macros/{name}"));
                            continue;
                        };
                        let lower = tpl.to_ascii_lowercase();
                        let safe_tpl = !tpl.is_empty()
                            && tpl.len() <= 256
                            && !tpl.contains('\n')
                            && !tpl.contains('\r')
                            && !tpl.contains('<')
                            && !tpl.contains('>')
                            && !tpl.chars().any(srx_proto::is_invisible_or_control)
                            && !lower.contains("javascript:")
                            && !lower.contains("data:");
                        if !valid_name || !safe_tpl {
                            warnings.push(format!("stripped unsafe :macros entry :{name}"));
                            report.skipped_commands.push(format!(":macros/{name}"));
                            continue;
                        }
                        macros.insert(name, tpl);
                        report.imported_count = report.imported_count.saturating_add(1);
                    }
                } else {
                    warnings.push("stripped malformed :macros (expected map)".to_owned());
                    report.skipped_commands.push(":macros".to_owned());
                }
            }
            "default-queries" => {
                if contains_view_keyword(&val) {
                    warnings.push("stripped :default-queries containing :view lambda".to_owned());
                } else {
                    warnings.push(
                        "skipped :default-queries (import queries manually into pages or /datalog)"
                            .to_owned(),
                    );
                }
                report.skipped_commands.push(":default-queries".to_owned());
            }
            "shortcuts" => {
                if let EdnValue::Map(sc_entries) = val {
                    for (sc_key, sc_val) in sc_entries {
                        let action = match sc_key {
                            EdnValue::Keyword(s) | EdnValue::Str(s) => s,
                            _ => continue,
                        };
                        let raw_chord = match sc_val {
                            EdnValue::Str(c) => c,
                            EdnValue::Vec(items) => {
                                let Some(EdnValue::Str(first)) = items.first() else {
                                    continue;
                                };
                                first.clone()
                            }
                            _ => continue,
                        };
                        let chord = normalize_logseq_chord(&raw_chord);
                        if SafetyCapsuleLock::is_reserved_safety_chord(&chord) {
                            report.blocked_safety_chords.push(chord);
                            continue;
                        }
                        if let Some(cmd) = map_logseq_shortcut_command(&action) {
                            shortcuts.push(KeybindingRule {
                                chord,
                                mode: None,
                                when: None,
                                command_id: cmd.to_owned(),
                            });
                            report.imported_count = report.imported_count.saturating_add(1);
                        } else {
                            report.skipped_commands.push(action);
                        }
                    }
                }
            }
            _ => {
                if contains_view_keyword(&val) {
                    warnings.push(format!("stripped :{k} containing :view lambda"));
                    report.skipped_commands.push(format!(":{k}"));
                }
            }
        }
    }

    let mut rendered_toml = String::from("[outliner]\n");
    rendered_toml.push_str(&format!(
        "pages_directory = \"{}\"\n",
        escape_toml_basic(&pages_dir)
    ));
    rendered_toml.push_str(&format!(
        "journals_directory = \"{}\"\n",
        escape_toml_basic(&journals_dir)
    ));
    rendered_toml.push_str(&format!(
        "preferred_format = \"{}\"\n",
        escape_toml_basic(&preferred_format)
    ));
    rendered_toml.push_str(&format!(
        "preferred_workflow = \"{}\"\n",
        escape_toml_basic(&preferred_workflow)
    ));
    if let Some(home) = &default_home {
        rendered_toml.push_str(&format!("default_home = \"{}\"\n", escape_toml_basic(home)));
    }
    if !favorites.is_empty() {
        let escaped_items = favorites
            .iter()
            .map(|f| format!("\"{}\"", escape_toml_basic(f)))
            .collect::<Vec<_>>()
            .join(", ");
        rendered_toml.push_str(&format!("favorites = [{escaped_items}]\n"));
    }
    if !macros.is_empty() {
        rendered_toml.push_str("\n[outliner.macros]\n");
        for (name, tpl) in &macros {
            rendered_toml.push_str(&format!("{} = \"{}\"\n", name, escape_toml_basic(tpl)));
        }
    }
    if !shortcuts.is_empty() {
        rendered_toml.push_str("\n[[outliner.shortcuts]]\n");
        for (idx, rule) in shortcuts.iter().enumerate() {
            if idx > 0 {
                rendered_toml.push_str("\n[[outliner.shortcuts]]\n");
            }
            rendered_toml.push_str(&format!(
                "chord = \"{}\"\ncommand_id = \"{}\"\n",
                escape_toml_basic(&rule.chord),
                escape_toml_basic(&rule.command_id)
            ));
        }
    }

    Ok(LogseqImportOutcome {
        pages_dir,
        journals_dir,
        preferred_format,
        preferred_workflow,
        favorites,
        default_home,
        macros,
        shortcuts,
        warnings,
        report,
        rendered_toml,
    })
}

/// Passively reads `<dir>/logseq/config.edn` without modifying any files in `dir`.
pub fn import_logseq_vault_dir(dir: &Path) -> Result<LogseqImportOutcome, LogseqImportError> {
    let dir_meta = std::fs::symlink_metadata(dir)
        .map_err(|e| LogseqImportError::Io(format!("stat {}: {e}", dir.display())))?;
    if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
        return Err(LogseqImportError::Io(
            "vault directory must be a regular non-symlink directory".to_owned(),
        ));
    }
    let logseq_dir = dir.join("logseq");
    let logseq_meta = std::fs::symlink_metadata(&logseq_dir)
        .map_err(|e| LogseqImportError::Io(format!("stat {}: {e}", logseq_dir.display())))?;
    if logseq_meta.file_type().is_symlink() || !logseq_meta.file_type().is_dir() {
        return Err(LogseqImportError::Io(
            "logseq/ must be a regular non-symlink directory".to_owned(),
        ));
    }
    let cfg_path = logseq_dir.join("config.edn");
    let meta = std::fs::symlink_metadata(&cfg_path)
        .map_err(|e| LogseqImportError::Io(format!("stat {}: {e}", cfg_path.display())))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(LogseqImportError::Io(
            "logseq/config.edn must be a regular non-symlink file".to_owned(),
        ));
    }
    if meta.len() > MAX_LOGSEQ_IMPORT_BYTES as u64 {
        return Err(LogseqImportError::TooLarge {
            limit: MAX_LOGSEQ_IMPORT_BYTES,
        });
    }
    let file = srx_sys::open_regular_read_nofollow(&cfg_path)
        .map_err(|e| LogseqImportError::Io(format!("open {}: {e}", cfg_path.display())))?;
    let open_meta = file
        .metadata()
        .map_err(|e| LogseqImportError::Io(format!("fstat {}: {e}", cfg_path.display())))?;
    if !open_meta.file_type().is_file() || open_meta.len() > MAX_LOGSEQ_IMPORT_BYTES as u64 {
        return Err(LogseqImportError::Io(
            "logseq/config.edn failed post-open regular/size check".to_owned(),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if open_meta.dev() != meta.dev() || open_meta.ino() != meta.ino() {
            return Err(LogseqImportError::Io(
                "logseq/config.edn changed during open".to_owned(),
            ));
        }
    }
    let mut bytes = Vec::new();
    file.take((MAX_LOGSEQ_IMPORT_BYTES as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| LogseqImportError::Io(format!("read {}: {e}", cfg_path.display())))?;
    if bytes.len() > MAX_LOGSEQ_IMPORT_BYTES {
        return Err(LogseqImportError::TooLarge {
            limit: MAX_LOGSEQ_IMPORT_BYTES,
        });
    }
    let raw = String::from_utf8(bytes)
        .map_err(|_| LogseqImportError::Parse("config.edn must be valid UTF-8".to_owned()))?;
    let mut outcome = import_logseq_config_edn(&raw)?;

    for asset in ["custom.js", "custom.css"] {
        let p = dir.join("logseq").join(asset);
        if std::fs::symlink_metadata(&p).is_ok() {
            outcome
                .warnings
                .push(format!("ignored logseq/{asset} (not copied or executed)"));
            outcome
                .report
                .skipped_commands
                .push(format!("logseq/{asset}"));
        }
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_safe_logseq_config_and_strips_dangerous_keys() {
        let raw = r#"
        ; comment line
        {:preferred-format :org
         :preferred-workflow :todo
         :pages-directory "notes"
         :journals-directory "../escape"
         :custom.js "alert(1)"
         :custom.css "body { display: none; }"
         :macros {:badge "[$1] $2" :xss "<script>alert(1)</script>"}
         :default-queries {:journals [{:view (fn [] nil)}]}
         :shortcuts {:go/journals "mod+j"
                     :bad/override "alt+a"
                     :unknown/action "ctrl+q"}}
        "#;
        let out = import_logseq_config_edn(raw).unwrap_or_else(|e| panic!("import failed: {e}"));
        assert_eq!(out.pages_dir, "notes");
        assert_eq!(out.journals_dir, "journals");
        assert_eq!(out.preferred_format, "org");
        assert_eq!(out.preferred_workflow, "todo");
        assert_eq!(out.report.rejected_paths, vec!["../escape".to_owned()]);
        assert_eq!(out.report.blocked_safety_chords, vec!["Alt+A".to_owned()]);
        assert_eq!(out.shortcuts.len(), 1);
        assert_eq!(out.shortcuts[0].chord, "Primary+J");
        assert_eq!(out.shortcuts[0].command_id, "outliner.open_journal");
        assert!(out.warnings.iter().any(|w| w.contains(":org")));
        assert!(out.warnings.iter().any(|w| w.contains(":custom.js")));
        assert!(out.warnings.iter().any(|w| w.contains(":custom.css")));
        assert!(out.warnings.iter().any(|w| w.contains(":view")));
        assert!(out.rendered_toml.contains("[outliner]"));
        assert!(out.rendered_toml.contains("pages_directory = \"notes\""));
        assert_eq!(out.macros.get("badge").map(String::as_str), Some("[$1] $2"));
        assert!(!out.macros.contains_key("xss"));
        assert!(out.rendered_toml.contains("[outliner.macros]"));
        assert!(
            out.warnings
                .iter()
                .any(|w| w.contains(":macros entry :xss"))
        );
    }

    #[test]
    fn enforces_size_depth_and_vault_dir_checks() {
        let huge = format!("{{\"a\":\"{}\"}}", "x".repeat(MAX_LOGSEQ_IMPORT_BYTES));
        assert!(matches!(
            import_logseq_config_edn(&huge),
            Err(LogseqImportError::TooLarge { .. })
        ));

        let deep = format!(
            "{}{}",
            "[".repeat(MAX_LOGSEQ_EDN_DEPTH + 2),
            "]".repeat(MAX_LOGSEQ_EDN_DEPTH + 2)
        );
        assert!(matches!(
            import_logseq_config_edn(&deep),
            Err(LogseqImportError::DepthExceeded { .. })
        ));

        let dir = std::env::temp_dir().join(format!("srx-logseq-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("logseq")).unwrap_or_else(|e| panic!("mkdir: {e}"));
        std::fs::write(
            dir.join("logseq/config.edn"),
            "{:preferred-format :markdown}",
        )
        .unwrap_or_else(|e| panic!("write config.edn: {e}"));
        std::fs::write(dir.join("logseq/custom.js"), "console.log('x')")
            .unwrap_or_else(|e| panic!("write custom.js: {e}"));
        std::fs::write(dir.join("logseq/custom.css"), "body{}")
            .unwrap_or_else(|e| panic!("write custom.css: {e}"));

        let out = import_logseq_vault_dir(&dir).unwrap_or_else(|e| panic!("vault dir: {e}"));
        assert!(out.warnings.iter().any(|w| w.contains("logseq/custom.js")));
        assert!(out.warnings.iter().any(|w| w.contains("logseq/custom.css")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn escapes_control_chars_in_toml_and_rejects_symlinks() {
        let raw = r#"{:shortcuts {:go/journals "ctrl+j\n\"injected = true\u0007"}}"#;
        let out = import_logseq_config_edn(raw).unwrap_or_else(|e| panic!("import: {e}"));
        let chord_line = out
            .rendered_toml
            .lines()
            .find(|l| l.starts_with("chord = "))
            .unwrap_or_else(|| panic!("missing chord line: {}", out.rendered_toml));
        assert!(chord_line.starts_with("chord = \"") && chord_line.ends_with('"'));
        assert!(chord_line.contains("\\u0007"));
        assert!(!out.rendered_toml.contains("\ninjected"));

        #[cfg(unix)]
        {
            let root = std::env::temp_dir().join(format!("srx-logseq-sym-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let outside = root.join("outside");
            std::fs::create_dir_all(&outside).unwrap_or_else(|e| panic!("mkdir outside: {e}"));
            std::fs::write(outside.join("config.edn"), "{}").unwrap_or_else(|e| panic!("w: {e}"));

            let v_sym_dir = root.join("v-sym-dir");
            std::fs::create_dir_all(&v_sym_dir).unwrap_or_else(|e| panic!("mkdir v1: {e}"));
            std::os::unix::fs::symlink(&outside, v_sym_dir.join("logseq"))
                .unwrap_or_else(|e| panic!("sym dir: {e}"));
            assert!(matches!(
                import_logseq_vault_dir(&v_sym_dir),
                Err(LogseqImportError::Io(_))
            ));

            let v_sym_file = root.join("v-sym-file");
            std::fs::create_dir_all(v_sym_file.join("logseq"))
                .unwrap_or_else(|e| panic!("mkdir v2: {e}"));
            std::os::unix::fs::symlink(
                outside.join("config.edn"),
                v_sym_file.join("logseq/config.edn"),
            )
            .unwrap_or_else(|e| panic!("sym file: {e}"));
            assert!(matches!(
                import_logseq_vault_dir(&v_sym_file),
                Err(LogseqImportError::Io(_))
            ));

            let _ = std::fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn imports_favorites_and_default_home_and_rejects_unsafe_entries() {
        let raw = r#"
        {:favorites ["Architecture" "Roadmap" "Architecture" "../etc/passwd" ""]
         :default-home {:page "Contents"}}
        "#;
        let out = import_logseq_config_edn(raw).unwrap_or_else(|e| panic!("import failed: {e}"));
        assert_eq!(
            out.favorites,
            vec!["Architecture".to_owned(), "Roadmap".to_owned()]
        );
        assert_eq!(out.default_home.as_deref(), Some("Contents"));
        assert!(
            out.report
                .rejected_paths
                .contains(&"../etc/passwd".to_owned())
        );
        assert!(out.rendered_toml.contains("default_home = \"Contents\""));
        assert!(
            out.rendered_toml
                .contains("favorites = [\"Architecture\", \"Roadmap\"]")
        );

        let unsafe_home = r#"{:default-home "../secret"}"#;
        let out2 =
            import_logseq_config_edn(unsafe_home).unwrap_or_else(|e| panic!("import failed: {e}"));
        assert_eq!(out2.default_home, None);
        assert_eq!(out2.report.rejected_paths, vec!["../secret".to_owned()]);
    }
}
