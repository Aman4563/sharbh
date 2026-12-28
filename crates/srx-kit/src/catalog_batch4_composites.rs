//! Code-level Prangri M3B Batch 4 composite models (`38/43` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::components::fold_text_ascii;
use crate::composites::ToastSeverity;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on rows retained inside one [`PropertyInspectorModel`].
pub const MAX_INSPECTOR_ROWS: usize = 512;
/// Hard upper bound on UTF-8 bytes retained for inspector fields.
pub const MAX_INSPECTOR_TEXT_BYTES: usize = 256;
/// Hard upper bound on UTF-8 bytes retained for alert banner fields.
pub const MAX_ALERT_TEXT_BYTES: usize = 512;

/// One scrubbed section/key/value row inside a [`PropertyInspectorModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyEntry {
    pub id: u64,
    pub section: String,
    pub key: String,
    pub value: String,
    pub read_only: bool,
}

impl PropertyEntry {
    #[must_use]
    pub fn new(
        id: u64,
        section: impl Into<String>,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id,
            section: sanitize_scrubbed_bounded(&section.into(), MAX_INSPECTOR_TEXT_BYTES),
            key: sanitize_scrubbed_bounded(&key.into(), MAX_INSPECTOR_TEXT_BYTES),
            value: sanitize_scrubbed_bounded(&value.into(), MAX_INSPECTOR_TEXT_BYTES),
            read_only: false,
        }
    }

    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
}

/// Filterable virtualized key/value property inspector model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyInspectorModel {
    widget_id: u64,
    label: String,
    entries: Vec<PropertyEntry>,
    filter_query: String,
    folded_query: String,
    filtered_count: usize,
    active_filtered_idx: usize,
}

impl PropertyInspectorModel {
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut entries: Vec<PropertyEntry>) -> Self {
        entries.truncate(MAX_INSPECTOR_ROWS);
        for e in &mut entries {
            e.section = sanitize_scrubbed_bounded(&e.section, MAX_INSPECTOR_TEXT_BYTES);
            e.key = sanitize_scrubbed_bounded(&e.key, MAX_INSPECTOR_TEXT_BYTES);
            e.value = sanitize_scrubbed_bounded(&e.value, MAX_INSPECTOR_TEXT_BYTES);
        }
        let filtered_count = entries.len();
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_INSPECTOR_TEXT_BYTES),
            entries,
            filter_query: String::new(),
            folded_query: String::new(),
            filtered_count,
            active_filtered_idx: 0,
        }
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
    pub fn entries(&self) -> &[PropertyEntry] {
        &self.entries
    }

    #[must_use]
    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    #[must_use]
    pub const fn filtered_count(&self) -> usize {
        self.filtered_count
    }

    #[must_use]
    pub const fn active_filtered_index(&self) -> usize {
        self.active_filtered_idx
    }

    fn matches_entry(&self, entry: &PropertyEntry) -> bool {
        if self.folded_query.is_empty() {
            return true;
        }
        fold_text_ascii(&entry.section).contains(&self.folded_query)
            || fold_text_ascii(&entry.key).contains(&self.folded_query)
            || fold_text_ascii(&entry.value).contains(&self.folded_query)
    }

    pub fn push_entry(&mut self, mut entry: PropertyEntry) -> bool {
        if self.entries.len() >= MAX_INSPECTOR_ROWS {
            return false;
        }
        entry.section = sanitize_scrubbed_bounded(&entry.section, MAX_INSPECTOR_TEXT_BYTES);
        entry.key = sanitize_scrubbed_bounded(&entry.key, MAX_INSPECTOR_TEXT_BYTES);
        entry.value = sanitize_scrubbed_bounded(&entry.value, MAX_INSPECTOR_TEXT_BYTES);
        if self.matches_entry(&entry) {
            self.filtered_count = self.filtered_count.saturating_add(1);
        }
        self.entries.push(entry);
        true
    }

    pub fn set_filter_query(&mut self, query: impl Into<String>) {
        self.filter_query = sanitize_scrubbed_bounded(&query.into(), MAX_INSPECTOR_TEXT_BYTES);
        self.folded_query = fold_text_ascii(&self.filter_query);
        self.filtered_count = self
            .entries
            .iter()
            .filter(|e| self.matches_entry(e))
            .count();
        self.active_filtered_idx = if self.filtered_count == 0 {
            0
        } else {
            self.active_filtered_idx.min(self.filtered_count - 1)
        };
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

    pub fn move_next(&mut self) -> Option<usize> {
        if self.filtered_count == 0 {
            return None;
        }
        self.active_filtered_idx = (self.active_filtered_idx + 1) % self.filtered_count;
        Some(self.active_filtered_idx)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        if self.filtered_count == 0 {
            return None;
        }
        self.active_filtered_idx = if self.active_filtered_idx == 0 {
            self.filtered_count - 1
        } else {
            self.active_filtered_idx - 1
        };
        Some(self.active_filtered_idx)
    }

    /// Activates the focused filtered row if editable (returns `None` when read-only).
    #[must_use]
    pub fn activate_active(&self) -> Option<u64> {
        let indices = self.filtered_indices();
        let raw_idx = *indices.get(self.active_filtered_idx)?;
        let entry = self.entries.get(raw_idx)?;
        (!entry.read_only).then_some(entry.id)
    }

    #[must_use]
    pub fn visible_entries(&self, max_rows: usize) -> Vec<&PropertyEntry> {
        self.entries
            .iter()
            .filter(|e| self.matches_entry(e))
            .take(max_rows)
            .collect()
    }
}

/// Inline status banner model with non-color severity tag (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertBannerModel {
    widget_id: u64,
    severity: ToastSeverity,
    title: String,
    message: String,
    action_label: Option<String>,
    dismissible: bool,
    dismissed: bool,
    focused: bool,
}

impl AlertBannerModel {
    #[must_use]
    pub fn new(
        widget_id: u64,
        severity: ToastSeverity,
        title: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            widget_id,
            severity,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_ALERT_TEXT_BYTES),
            message: sanitize_scrubbed_bounded(&message.into(), MAX_ALERT_TEXT_BYTES),
            action_label: None,
            dismissible: false,
            dismissed: false,
            focused: false,
        }
    }

    #[must_use]
    pub fn with_action_label(mut self, label: impl Into<String>) -> Self {
        let cleaned = sanitize_scrubbed_bounded(&label.into(), MAX_ALERT_TEXT_BYTES);
        let trimmed = cleaned.trim();
        self.action_label = (!trimmed.is_empty()).then(|| trimmed.to_owned());
        self
    }

    #[must_use]
    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    #[must_use]
    pub const fn severity(&self) -> ToastSeverity {
        self.severity
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    #[must_use]
    pub fn action_label(&self) -> Option<&str> {
        self.action_label.as_deref()
    }

    #[must_use]
    pub const fn is_dismissible(&self) -> bool {
        self.dismissible
    }

    #[must_use]
    pub const fn is_dismissed(&self) -> bool {
        self.dismissed
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn dismiss(&mut self) -> bool {
        if !self.dismissible || self.dismissed {
            return false;
        }
        self.dismissed = true;
        true
    }

    pub fn reopen(&mut self) {
        self.dismissed = false;
    }

    /// Formats the non-color inline alert banner text matching Prangri's `AlertBanner::format_banner`.
    #[must_use]
    pub fn format_banner(&self) -> String {
        let tag = match self.severity {
            ToastSeverity::Info => "[INFO]",
            ToastSeverity::Pass => "[OK]",
            ToastSeverity::Warn => "[WARN]",
            ToastSeverity::Fail => "[FAIL]",
        };
        let mut out = if self.message.is_empty() {
            format!("{tag} {}", self.title)
        } else if self.title.is_empty() {
            format!("{tag} {}", self.message)
        } else {
            format!("{tag} {}: {}", self.title, self.message)
        };
        if let Some(action) = &self.action_label {
            out.push_str(" [");
            out.push_str(action);
            out.push(']');
        }
        if self.dismissible {
            out.push_str(" [Esc]");
        }
        out
    }
}
