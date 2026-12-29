//! Code-level Prangri M3B Batch 5 control models (`43`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::components::{fold_text_ascii, is_unsafe_ui_char};
use crate::controls::{ActionItemModel, sanitize_scrubbed_bounded, step_cyclic_candidate};

/// Hard upper bound on lines retained inside one [`TextAreaModel`].
pub const MAX_TEXT_AREA_LINES: usize = 512;
/// Hard upper bound on UTF-8 bytes retained for one line.
pub const MAX_TEXT_AREA_LINE_BYTES: usize = 512;
/// Hard upper bound on total UTF-8 bytes across all lines (excluding `\n` joins).
pub const MAX_TEXT_AREA_TOTAL_BYTES: usize = 16_384;
/// Hard upper bound on options retained inside one [`ComboboxModel`].
pub const MAX_COMBOBOX_OPTIONS: usize = 256;
/// Hard upper bound on UTF-8 bytes retained for combobox query/labels.
pub const MAX_COMBOBOX_QUERY_BYTES: usize = 128;
/// Hard upper bound on segments retained inside one [`SegmentedControlModel`].
pub const MAX_SEGMENTS: usize = 12;
/// Hard upper bound on UTF-8 bytes retained for one segment label.
pub const MAX_SEGMENT_LABEL_BYTES: usize = 64;

fn char_to_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(idx, _)| idx)
}

/// Bounded multi-line text input model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextAreaModel {
    widget_id: u64,
    label: String,
    placeholder: String,
    lines: Vec<String>,
    total_bytes: usize,
    cursor_line: usize,
    cursor_col: usize,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl TextAreaModel {
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, placeholder: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TEXT_AREA_LINE_BYTES),
            placeholder: sanitize_scrubbed_bounded(&placeholder.into(), MAX_TEXT_AREA_LINE_BYTES),
            lines: vec![String::new()],
            total_bytes: 0,
            cursor_line: 0,
            cursor_col: 0,
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    #[must_use]
    pub fn with_text(mut self, raw: &str) -> Self {
        self.set_text(raw);
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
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
    pub fn placeholder(&self) -> &str {
        &self.placeholder
    }

    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Returns a scrubbed, bounded display copy of line `idx` (`cccd729b`).
    #[must_use]
    pub fn display_line(&self, idx: usize) -> Option<String> {
        self.lines
            .get(idx)
            .map(|raw| sanitize_scrubbed_bounded(raw, MAX_TEXT_AREA_LINE_BYTES))
    }

    #[must_use]
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    #[must_use]
    pub const fn cursor(&self) -> (usize, usize) {
        (self.cursor_line, self.cursor_col)
    }

    #[must_use]
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    #[must_use]
    pub const fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        self.read_only
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Replaces content with scrubbed lines capped at line and total byte bounds.
    pub fn set_text(&mut self, raw: &str) {
        let mut out = Vec::new();
        let mut used = 0usize;
        for part in raw.split('\n').take(MAX_TEXT_AREA_LINES) {
            let rem = MAX_TEXT_AREA_TOTAL_BYTES.saturating_sub(used);
            if rem == 0 {
                break;
            }
            let cap = MAX_TEXT_AREA_LINE_BYTES.min(rem);
            let cleaned = sanitize_scrubbed_bounded(part, cap);
            used = used.saturating_add(cleaned.len());
            out.push(cleaned);
        }
        if out.is_empty() {
            out.push(String::new());
        }
        self.cursor_line = out.len() - 1;
        self.cursor_col = out[self.cursor_line].chars().count();
        self.total_bytes = used;
        self.lines = out;
    }

    /// Inserts one safe character at the cursor (`'\n'` delegates to `insert_newline`).
    pub fn insert_char(&mut self, ch: char) -> bool {
        if self.disabled || self.read_only {
            return false;
        }
        if ch == '\n' {
            return self.insert_newline();
        }
        if is_unsafe_ui_char(ch) {
            return false;
        }
        let ch_len = ch.len_utf8();
        if self.total_bytes.saturating_add(ch_len) > MAX_TEXT_AREA_TOTAL_BYTES {
            return false;
        }
        let Some(line) = self.lines.get_mut(self.cursor_line) else {
            return false;
        };
        if line.len().saturating_add(ch_len) > MAX_TEXT_AREA_LINE_BYTES {
            return false;
        }
        let byte_idx = char_to_byte(line, self.cursor_col);
        line.insert(byte_idx, ch);
        self.cursor_col = self.cursor_col.saturating_add(1);
        self.total_bytes = self.total_bytes.saturating_add(ch_len);
        true
    }

    /// Splits the active line at the cursor when below [`MAX_TEXT_AREA_LINES`].
    pub fn insert_newline(&mut self) -> bool {
        if self.disabled || self.read_only || self.lines.len() >= MAX_TEXT_AREA_LINES {
            return false;
        }
        let Some(line) = self.lines.get_mut(self.cursor_line) else {
            return false;
        };
        let byte_idx = char_to_byte(line, self.cursor_col);
        let tail = line.split_off(byte_idx);
        self.cursor_line = self.cursor_line.saturating_add(1);
        self.cursor_col = 0;
        self.lines.insert(self.cursor_line, tail);
        true
    }

    /// Deletes the character before the cursor, or merges with the previous line if it fits.
    pub fn backspace(&mut self) -> bool {
        if self.disabled || self.read_only {
            return false;
        }
        if self.cursor_col > 0 {
            let Some(line) = self.lines.get_mut(self.cursor_line) else {
                return false;
            };
            let prev_col = self.cursor_col - 1;
            let start = char_to_byte(line, prev_col);
            let end = char_to_byte(line, self.cursor_col);
            let removed = end.saturating_sub(start);
            line.drain(start..end);
            self.cursor_col = prev_col;
            self.total_bytes = self.total_bytes.saturating_sub(removed);
            return true;
        }
        if self.cursor_line == 0 {
            return false;
        }
        let prev_len = self.lines[self.cursor_line - 1].len();
        let cur_len = self.lines[self.cursor_line].len();
        if prev_len.saturating_add(cur_len) > MAX_TEXT_AREA_LINE_BYTES {
            return false;
        }
        let cur = self.lines.remove(self.cursor_line);
        self.cursor_line -= 1;
        let prev = &mut self.lines[self.cursor_line];
        self.cursor_col = prev.chars().count();
        prev.push_str(&cur);
        true
    }
}

/// Filterable single-choice combobox model (`0` Band 2 ops; dropdown suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxModel {
    widget_id: u64,
    label: String,
    placeholder: String,
    options: Vec<ActionItemModel>,
    query: String,
    folded_query: String,
    filtered: Vec<usize>,
    selected_raw: Option<usize>,
    active_filtered: usize,
    open: bool,
    focused: bool,
}

impl ComboboxModel {
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        placeholder: impl Into<String>,
        mut options: Vec<ActionItemModel>,
    ) -> Self {
        options.truncate(MAX_COMBOBOX_OPTIONS);
        for opt in &mut options {
            opt.label = sanitize_scrubbed_bounded(&opt.label, MAX_COMBOBOX_QUERY_BYTES);
        }
        let filtered: Vec<usize> = (0..options.len()).collect();
        let mut combo = Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_COMBOBOX_QUERY_BYTES),
            placeholder: sanitize_scrubbed_bounded(&placeholder.into(), MAX_COMBOBOX_QUERY_BYTES),
            options,
            query: String::new(),
            folded_query: String::new(),
            filtered,
            selected_raw: None,
            active_filtered: 0,
            open: false,
            focused: false,
        };
        let _ = combo.focus_first_enabled();
        combo
    }

    #[must_use]
    pub fn with_selected(mut self, raw_index: usize) -> Self {
        if self.options.get(raw_index).is_some_and(|o| !o.disabled) {
            self.selected_raw = Some(raw_index);
        }
        self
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
    pub fn placeholder(&self) -> &str {
        &self.placeholder
    }

    #[must_use]
    pub fn options(&self) -> &[ActionItemModel] {
        &self.options
    }

    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_raw
    }

    #[must_use]
    pub fn filtered_indices(&self) -> &[usize] {
        &self.filtered
    }

    #[must_use]
    pub fn active_filtered_index(&self) -> Option<usize> {
        self.is_enabled_at_filtered(self.active_filtered)
            .then_some(self.active_filtered)
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = sanitize_scrubbed_bounded(&query.into(), MAX_COMBOBOX_QUERY_BYTES);
        self.folded_query = fold_text_ascii(&self.query);
        self.refilter();
    }

    fn refilter(&mut self) {
        self.filtered.clear();
        for (idx, opt) in self.options.iter().enumerate() {
            if self.folded_query.is_empty()
                || fold_text_ascii(&opt.label).contains(&self.folded_query)
            {
                self.filtered.push(idx);
            }
        }
        self.active_filtered = 0;
        let _ = self.focus_first_enabled();
    }

    fn is_enabled_at_filtered(&self, f_idx: usize) -> bool {
        self.filtered
            .get(f_idx)
            .and_then(|&raw| self.options.get(raw))
            .is_some_and(|o| !o.disabled)
    }

    fn focus_first_enabled(&mut self) -> bool {
        if let Some(pos) = (0..self.filtered.len()).find(|&i| self.is_enabled_at_filtered(i)) {
            self.active_filtered = pos;
            true
        } else {
            false
        }
    }

    pub fn move_next(&mut self) -> Option<usize> {
        let candidates: Vec<usize> = (0..self.filtered.len())
            .filter(|&i| self.is_enabled_at_filtered(i))
            .collect();
        let next = step_cyclic_candidate(&candidates, Some(self.active_filtered), 1)?;
        self.active_filtered = next;
        Some(next)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        let candidates: Vec<usize> = (0..self.filtered.len())
            .filter(|&i| self.is_enabled_at_filtered(i))
            .collect();
        let prev = step_cyclic_candidate(&candidates, Some(self.active_filtered), -1)?;
        self.active_filtered = prev;
        Some(prev)
    }

    /// Commits the active enabled filtered option, closes the dropdown, and returns its raw index.
    pub fn commit_active(&mut self) -> Option<usize> {
        let f_idx = self.active_filtered_index()?;
        let raw = *self.filtered.get(f_idx)?;
        self.selected_raw = Some(raw);
        self.open = false;
        Some(raw)
    }
}

/// One selectable option inside a [`SegmentedControlModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentItem {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
}

impl SegmentItem {
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SEGMENT_LABEL_BYTES),
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Formats a non-color ASCII segment marker matching Prangri's `SegmentItem::format_marker`.
    #[must_use]
    pub fn format_marker(&self, selected: bool) -> String {
        if self.disabled {
            if self.label.is_empty() {
                "[-]".to_owned()
            } else {
                format!("[-] {}", self.label)
            }
        } else if selected {
            if self.label.is_empty() {
                "[*]".to_owned()
            } else {
                format!("[*{}*]", self.label)
            }
        } else {
            self.label.clone()
        }
    }
}

/// Compact horizontal mode switcher model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentedControlModel {
    widget_id: u64,
    label: String,
    items: Vec<SegmentItem>,
    selected_index: Option<usize>,
    focus_idx: usize,
    focused: bool,
}

impl SegmentedControlModel {
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut items: Vec<SegmentItem>) -> Self {
        items.truncate(MAX_SEGMENTS);
        for item in &mut items {
            item.label = sanitize_scrubbed_bounded(&item.label, MAX_SEGMENT_LABEL_BYTES);
        }
        let focus_idx = items.iter().position(|i| !i.disabled).unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SEGMENT_LABEL_BYTES),
            items,
            selected_index: None,
            focus_idx,
            focused: false,
        }
    }

    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.items.get(index).is_some_and(|i| !i.disabled) {
            self.selected_index = Some(index);
            self.focus_idx = index;
        }
        self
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
    pub fn items(&self) -> &[SegmentItem] {
        &self.items
    }

    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        self.items
            .get(self.focus_idx)
            .filter(|i| !i.disabled)
            .map(|_| self.focus_idx)
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn move_next(&mut self) -> Option<usize> {
        let candidates: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| (!item.disabled).then_some(i))
            .collect();
        let next = step_cyclic_candidate(&candidates, Some(self.focus_idx), 1)?;
        self.focus_idx = next;
        Some(next)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        let candidates: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| (!item.disabled).then_some(i))
            .collect();
        let prev = step_cyclic_candidate(&candidates, Some(self.focus_idx), -1)?;
        self.focus_idx = prev;
        Some(prev)
    }

    pub fn select_index(&mut self, index: usize) -> bool {
        if self.items.get(index).is_some_and(|i| !i.disabled) {
            self.selected_index = Some(index);
            self.focus_idx = index;
            true
        } else {
            false
        }
    }

    pub fn select_active(&mut self) -> Option<usize> {
        let idx = self.active_index()?;
        self.selected_index = Some(idx);
        Some(idx)
    }
}
