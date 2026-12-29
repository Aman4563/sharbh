//! Code-level Prangri M3B Batch 9 composite models (`63`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::components::is_unsafe_ui_char;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on queued files retained inside one [`FileDropZoneModel`].
pub const MAX_DROP_FILES: usize = 32;

/// Hard upper bound on allowed extensions in one [`FileDropZoneModel`] allowlist.
pub const MAX_DROP_EXTENSIONS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for file names and zone labels.
pub const MAX_DROP_NAME_BYTES: usize = 128;

/// Hard upper bound on parsed lines retained inside one [`MarkdownViewerModel`].
pub const MAX_MARKDOWN_LINES: usize = 1_024;

/// Hard upper bound on UTF-8 bytes retained for one markdown line or viewer title.
pub const MAX_MARKDOWN_LINE_BYTES: usize = 256;

/// Formats `bytes` with pure-integer binary units (`B`, `KB`, `MB`, `GB`).
#[must_use]
pub fn format_size_bytes(bytes: u64) -> String {
    const KB: u64 = 1_024;
    const MB: u64 = 1_024 * KB;
    const GB: u64 = 1_024 * MB;
    if bytes >= GB {
        format!("{} GB", bytes / GB)
    } else if bytes >= MB {
        format!("{} MB", bytes / MB)
    } else if bytes >= KB {
        format!("{} KB", bytes / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Rejection reason returned by [`FileDropZoneModel::try_add_file`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropRejectReason {
    CapacityFull,
    UnsafeName,
    DisallowedExtension,
}

/// One accepted file attachment inside [`FileDropZoneModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedFile {
    pub id: u64,
    pub name: String,
    pub size_bytes: u64,
}

/// Validated file attachment list rejecting traversal and unsafe names (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDropZoneModel {
    widget_id: u64,
    label: String,
    allowed_extensions: Vec<String>,
    files: Vec<DroppedFile>,
    active: usize,
    disabled: bool,
    focused: bool,
}

impl FileDropZoneModel {
    /// Creates an empty [`FileDropZoneModel`].
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_DROP_NAME_BYTES),
            allowed_extensions: Vec::new(),
            files: Vec::new(),
            active: 0,
            disabled: false,
            focused: false,
        }
    }

    /// Configures a sanitized extension allowlist capped at `MAX_DROP_EXTENSIONS`.
    #[must_use]
    pub fn with_allowed_extensions<I, S>(mut self, exts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut out = Vec::new();
        for ext in exts {
            if out.len() >= MAX_DROP_EXTENSIONS {
                break;
            }
            let raw = sanitize_scrubbed_bounded(&ext.into(), MAX_DROP_NAME_BYTES);
            let trimmed = raw.trim().trim_start_matches('.').to_ascii_lowercase();
            if !trimmed.is_empty()
                && trimmed
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                && !out.contains(&trimmed)
            {
                out.push(trimmed);
            }
        }
        self.allowed_extensions = out;
        self
    }

    /// Disables file removal and navigation actions when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized zone label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the configured extension allowlist.
    #[must_use]
    pub fn allowed_extensions(&self) -> &[String] {
        &self.allowed_extensions
    }

    /// Borrows accepted files.
    #[must_use]
    pub fn files(&self) -> &[DroppedFile] {
        &self.files
    }

    /// Returns the active keyboard file index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Reports whether the zone is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this zone holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Validates and appends a file entry, failing closed on traversal or unsafe chars.
    pub fn try_add_file(
        &mut self,
        id: u64,
        raw_name: &str,
        size_bytes: u64,
    ) -> Result<(), DropRejectReason> {
        if self.files.len() >= MAX_DROP_FILES {
            return Err(DropRejectReason::CapacityFull);
        }
        if raw_name.is_empty()
            || raw_name != raw_name.trim()
            || raw_name.len() > MAX_DROP_NAME_BYTES
            || raw_name == "."
            || raw_name.ends_with('.')
            || raw_name.contains('/')
            || raw_name.contains('\\')
            || raw_name.contains(':')
            || raw_name.contains("..")
            || raw_name
                .chars()
                .any(|c| c.is_control() || is_unsafe_ui_char(c))
        {
            return Err(DropRejectReason::UnsafeName);
        }
        if !self.allowed_extensions.is_empty() {
            let Some((stem, ext)) = raw_name.rsplit_once('.') else {
                return Err(DropRejectReason::DisallowedExtension);
            };
            if stem.is_empty() || ext.is_empty() {
                return Err(DropRejectReason::DisallowedExtension);
            }
            let ext_lower = ext.to_ascii_lowercase();
            if !self.allowed_extensions.iter().any(|a| a == &ext_lower) {
                return Err(DropRejectReason::DisallowedExtension);
            }
        }
        let clean = sanitize_scrubbed_bounded(raw_name, MAX_DROP_NAME_BYTES);
        if clean.is_empty() {
            return Err(DropRejectReason::UnsafeName);
        }
        self.files.push(DroppedFile {
            id,
            name: clean,
            size_bytes,
        });
        Ok(())
    }

    /// Removes the active file entry unless disabled, returning `true` if one existed.
    pub fn remove_active(&mut self) -> bool {
        if self.disabled || self.files.is_empty() {
            return false;
        }
        let idx = self.active.min(self.files.len() - 1);
        let _ = self.files.remove(idx);
        self.active = if self.files.is_empty() {
            0
        } else {
            self.active.min(self.files.len() - 1)
        };
        true
    }

    /// Moves the active file cursor by `delta`, clamped to `0..files.len()`.
    pub fn move_active(&mut self, delta: isize) -> bool {
        if self.files.is_empty() || delta == 0 {
            return false;
        }
        let max_idx = (self.files.len() - 1) as isize;
        let next = (self.active as isize)
            .saturating_add(delta)
            .clamp(0, max_idx) as usize;
        if next == self.active {
            return false;
        }
        self.active = next;
        true
    }
}

/// Structural block classification for one rendered markdown row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarkdownBlockKind {
    Heading1,
    Heading2,
    Heading3,
    Bullet,
    Quote,
    Code,
    Rule,
    #[default]
    Paragraph,
}

impl MarkdownBlockKind {
    /// Returns the non-color ASCII row prefix for this block kind.
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Heading1 => "# ",
            Self::Heading2 => "## ",
            Self::Heading3 => "### ",
            Self::Bullet => "* ",
            Self::Quote => "> ",
            Self::Code => "| ",
            Self::Rule => "---",
            Self::Paragraph => "  ",
        }
    }
}

/// One sanitized, line-oriented markdown block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownLine {
    pub kind: MarkdownBlockKind,
    pub text: String,
}

impl MarkdownLine {
    /// Formats this markdown row with its ASCII block prefix.
    #[must_use]
    pub fn format_row(&self) -> String {
        if matches!(self.kind, MarkdownBlockKind::Rule) {
            self.kind.prefix().to_owned()
        } else {
            format!("{}{}", self.kind.prefix(), self.text)
        }
    }
}

/// Parses bounded CommonMark-subset source into sanitized [`MarkdownLine`] rows.
///
/// Scrubs ANSI/controls/Bidi sequences before fence or heading classification (`ee68d178`).
#[must_use]
pub fn parse_markdown_lines(source: &str) -> Vec<MarkdownLine> {
    let mut out = Vec::new();
    let mut in_code = false;
    for raw in source.lines() {
        if out.len() >= MAX_MARKDOWN_LINES {
            break;
        }
        let clean_raw = sanitize_scrubbed_bounded(raw, MAX_MARKDOWN_LINE_BYTES);
        let trimmed = clean_raw.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            out.push(MarkdownLine {
                kind: MarkdownBlockKind::Code,
                text: clean_raw,
            });
            continue;
        }
        let (kind, body) = if let Some(rest) = trimmed.strip_prefix("### ") {
            (MarkdownBlockKind::Heading3, rest)
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            (MarkdownBlockKind::Heading2, rest)
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            (MarkdownBlockKind::Heading1, rest)
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            (MarkdownBlockKind::Bullet, rest)
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            (MarkdownBlockKind::Quote, rest)
        } else if trimmed.trim_end() == "---" || trimmed.trim_end() == "***" {
            (MarkdownBlockKind::Rule, "")
        } else {
            (MarkdownBlockKind::Paragraph, clean_raw.as_str())
        };
        out.push(MarkdownLine {
            kind,
            text: body.to_owned(),
        });
    }
    out
}

/// Read-only virtualized markdown document viewer (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownViewerModel {
    widget_id: u64,
    title: String,
    lines: Vec<MarkdownLine>,
    scroll_row: usize,
    focused: bool,
}

impl MarkdownViewerModel {
    /// Creates a [`MarkdownViewerModel`] parsed from `source`.
    #[must_use]
    pub fn new(widget_id: u64, title: impl Into<String>, source: &str) -> Self {
        Self {
            widget_id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_MARKDOWN_LINE_BYTES),
            lines: parse_markdown_lines(source),
            scroll_row: 0,
            focused: false,
        }
    }

    /// Replaces parsed markdown content and resets `scroll_row` to `0`.
    pub fn set_source(&mut self, source: &str) {
        self.lines = parse_markdown_lines(source);
        self.scroll_row = 0;
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized viewer title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Borrows parsed markdown lines.
    #[must_use]
    pub fn lines(&self) -> &[MarkdownLine] {
        &self.lines
    }

    /// Returns the current scroll offset in rows.
    #[must_use]
    pub const fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    /// Reports whether this viewer holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Scrolls the viewer by `delta` rows, clamped to valid bounds.
    pub fn scroll_by(&mut self, delta: isize, visible_rows: usize) -> usize {
        let max_scroll = self.lines.len().saturating_sub(visible_rows);
        let next = if delta >= 0 {
            self.scroll_row.saturating_add(delta as usize)
        } else {
            self.scroll_row.saturating_sub(delta.unsigned_abs())
        };
        self.scroll_row = next.min(max_scroll);
        self.scroll_row
    }

    /// Returns the bounded slice of currently visible markdown rows.
    #[must_use]
    pub fn visible_lines(&self, visible_rows: usize) -> &[MarkdownLine] {
        let start = self.scroll_row.min(self.lines.len());
        let end = start.saturating_add(visible_rows).min(self.lines.len());
        &self.lines[start..end]
    }
}
