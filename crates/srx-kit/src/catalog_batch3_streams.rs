//! Code-level Prangri M3B Batch 3 stream and shortcut sheet models (`33/43` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use std::collections::VecDeque;

use crate::components::fold_text_ascii;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on entries retained inside one [`LogStreamViewerModel`].
pub const MAX_LOG_ENTRIES: usize = 10_000;
/// Hard upper bound on UTF-8 bytes retained for one log message or source label.
pub const MAX_LOG_MESSAGE_BYTES: usize = 512;
/// Hard upper bound on entries retained inside one [`ShortcutHelpSheetModel`].
pub const MAX_SHORTCUT_ENTRIES: usize = 128;
/// Hard upper bound on UTF-8 bytes retained for shortcut fields.
pub const MAX_SHORTCUT_TEXT_BYTES: usize = 128;

/// Severity rank for structured log filtering and non-color ASCII tags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Trace,
    #[default]
    Info,
    Warn,
    Error,
}

impl LogLevel {
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::Trace => 0,
            Self::Info => 1,
            Self::Warn => 2,
            Self::Error => 3,
        }
    }

    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Trace => "[TRC]",
            Self::Info => "[INF]",
            Self::Warn => "[WRN]",
            Self::Error => "[ERR]",
        }
    }
}

/// One scrubbed structured log line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub id: u64,
    pub timestamp_ms: u64,
    pub level: LogLevel,
    pub source: String,
    pub message: String,
}

impl LogEntry {
    /// Creates a scrubbed [`LogEntry`].
    #[must_use]
    pub fn new(
        id: u64,
        timestamp_ms: u64,
        level: LogLevel,
        source: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            id,
            timestamp_ms,
            level,
            source: sanitize_scrubbed_bounded(&source.into(), MAX_LOG_MESSAGE_BYTES),
            message: sanitize_scrubbed_bounded(&message.into(), MAX_LOG_MESSAGE_BYTES),
        }
    }
}

/// Ring-bounded structured log stream viewer model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogStreamViewerModel {
    widget_id: u64,
    label: String,
    entries: VecDeque<LogEntry>,
    max_entries: usize,
    min_level: LogLevel,
    filter_query: String,
    folded_query: String,
    filtered_count: usize,
    follow_tail: bool,
}

impl LogStreamViewerModel {
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_LOG_MESSAGE_BYTES),
            entries: VecDeque::new(),
            max_entries: MAX_LOG_ENTRIES,
            min_level: LogLevel::Trace,
            filter_query: String::new(),
            folded_query: String::new(),
            filtered_count: 0,
            follow_tail: true,
        }
    }

    /// Sets the retained ring capacity clamped to `1..=MAX_LOG_ENTRIES`.
    #[must_use]
    pub fn with_max_entries(mut self, max_entries: usize) -> Self {
        self.max_entries = max_entries.clamp(1, MAX_LOG_ENTRIES);
        while self.entries.len() > self.max_entries {
            if let Some(evicted) = self.entries.pop_front()
                && self.matches_entry(&evicted)
            {
                self.filtered_count = self.filtered_count.saturating_sub(1);
            }
        }
        self
    }

    #[must_use]
    pub const fn max_entries(&self) -> usize {
        self.max_entries
    }

    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    #[must_use]
    pub fn entries(&self) -> &VecDeque<LogEntry> {
        &self.entries
    }

    #[must_use]
    pub const fn min_level(&self) -> LogLevel {
        self.min_level
    }

    #[must_use]
    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    #[must_use]
    pub const fn follow_tail(&self) -> bool {
        self.follow_tail
    }

    #[must_use]
    pub const fn filtered_count(&self) -> usize {
        self.filtered_count
    }

    fn matches_entry(&self, entry: &LogEntry) -> bool {
        if entry.level.rank() < self.min_level.rank() {
            return false;
        }
        if self.folded_query.is_empty() {
            return true;
        }
        fold_text_ascii(&entry.source).contains(&self.folded_query)
            || fold_text_ascii(&entry.message).contains(&self.folded_query)
    }

    /// Appends one scrubbed entry, evicting the oldest when at `max_entries`.
    pub fn push_entry(&mut self, mut entry: LogEntry) {
        entry.source = sanitize_scrubbed_bounded(&entry.source, MAX_LOG_MESSAGE_BYTES);
        entry.message = sanitize_scrubbed_bounded(&entry.message, MAX_LOG_MESSAGE_BYTES);
        if self.entries.len() >= self.max_entries
            && let Some(evicted) = self.entries.pop_front()
            && self.matches_entry(&evicted)
        {
            self.filtered_count = self.filtered_count.saturating_sub(1);
        }
        if self.matches_entry(&entry) {
            self.filtered_count = self.filtered_count.saturating_add(1);
        }
        self.entries.push_back(entry);
    }

    pub fn set_min_level(&mut self, min_level: LogLevel) {
        self.min_level = min_level;
        self.recount();
    }

    pub fn set_filter_query(&mut self, query: impl Into<String>) {
        self.filter_query = sanitize_scrubbed_bounded(&query.into(), MAX_LOG_MESSAGE_BYTES);
        self.folded_query = fold_text_ascii(&self.filter_query);
        self.recount();
    }

    pub fn set_follow_tail(&mut self, follow: bool) {
        self.follow_tail = follow;
    }

    fn recount(&mut self) {
        self.filtered_count = self
            .entries
            .iter()
            .filter(|e| self.matches_entry(e))
            .count();
    }

    #[must_use]
    pub fn filtered_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for (idx, entry) in self.entries.iter().enumerate() {
            if self.matches_entry(entry) {
                out.push(idx);
            }
        }
        out
    }

    /// Returns up to `max_rows` visible entries (tail slice when `follow_tail`, head otherwise).
    #[must_use]
    pub fn visible_entries(&self, max_rows: usize) -> Vec<&LogEntry> {
        if max_rows == 0 {
            return Vec::new();
        }
        let matching: Vec<&LogEntry> = self
            .entries
            .iter()
            .filter(|e| self.matches_entry(e))
            .collect();
        if self.follow_tail && matching.len() > max_rows {
            matching[matching.len() - max_rows..].to_vec()
        } else {
            matching.into_iter().take(max_rows).collect()
        }
    }
}

/// One documented keybinding row inside [`ShortcutHelpSheetModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutEntry {
    pub id: u64,
    pub category: String,
    pub chord: String,
    pub description: String,
}

impl ShortcutEntry {
    /// Creates a scrubbed [`ShortcutEntry`].
    #[must_use]
    pub fn new(
        id: u64,
        category: impl Into<String>,
        chord: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            id,
            category: sanitize_scrubbed_bounded(&category.into(), MAX_SHORTCUT_TEXT_BYTES),
            chord: sanitize_scrubbed_bounded(&chord.into(), MAX_SHORTCUT_TEXT_BYTES),
            description: sanitize_scrubbed_bounded(&description.into(), MAX_SHORTCUT_TEXT_BYTES),
        }
    }
}

/// Filterable Band-1 keybinding reference sheet model (`0` Band 2 ops; suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutHelpSheetModel {
    widget_id: u64,
    title: String,
    entries: Vec<ShortcutEntry>,
    filter_query: String,
    folded_query: String,
    open: bool,
}

impl ShortcutHelpSheetModel {
    /// Creates a [`ShortcutHelpSheetModel`] capped at [`MAX_SHORTCUT_ENTRIES`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        title: impl Into<String>,
        mut entries: Vec<ShortcutEntry>,
        open: bool,
    ) -> Self {
        entries.truncate(MAX_SHORTCUT_ENTRIES);
        for e in &mut entries {
            e.category = sanitize_scrubbed_bounded(&e.category, MAX_SHORTCUT_TEXT_BYTES);
            e.chord = sanitize_scrubbed_bounded(&e.chord, MAX_SHORTCUT_TEXT_BYTES);
            e.description = sanitize_scrubbed_bounded(&e.description, MAX_SHORTCUT_TEXT_BYTES);
        }
        Self {
            widget_id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_SHORTCUT_TEXT_BYTES),
            entries,
            filter_query: String::new(),
            folded_query: String::new(),
            open,
        }
    }

    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn entries(&self) -> &[ShortcutEntry] {
        &self.entries
    }

    #[must_use]
    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    pub fn set_filter_query(&mut self, query: impl Into<String>) {
        self.filter_query = sanitize_scrubbed_bounded(&query.into(), MAX_SHORTCUT_TEXT_BYTES);
        self.folded_query = fold_text_ascii(&self.filter_query);
    }

    #[must_use]
    pub fn filtered_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for (idx, e) in self.entries.iter().enumerate() {
            if self.folded_query.is_empty()
                || fold_text_ascii(&e.category).contains(&self.folded_query)
                || fold_text_ascii(&e.chord).contains(&self.folded_query)
                || fold_text_ascii(&e.description).contains(&self.folded_query)
            {
                out.push(idx);
            }
        }
        out
    }
}
