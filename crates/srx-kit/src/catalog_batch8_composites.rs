//! Code-level Prangri M3B Batch 8 composite models (`58`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use std::collections::VecDeque;

use crate::composites::ToastSeverity;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on bars retained inside one [`MetricBarChartModel`].
pub const MAX_CHART_BARS: usize = 32;

/// Hard upper bound on UTF-8 bytes retained for chart labels and units.
pub const MAX_CHART_LABEL_BYTES: usize = 64;

/// Hard upper bound on notifications retained inside one [`NotificationCenterModel`].
pub const MAX_NOTIFICATIONS: usize = 128;

/// Hard upper bound on UTF-8 bytes retained for notification text fields.
pub const MAX_NOTIFICATION_TEXT_BYTES: usize = 160;

const fn severity_tag(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Info => "[i]",
        ToastSeverity::Pass => "[v]",
        ToastSeverity::Warn => "[!]",
        ToastSeverity::Fail => "[X]",
    }
}

/// Single horizontal bar datum inside [`MetricBarChartModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartBar {
    pub id: u64,
    pub label: String,
    pub value: u64,
    pub severity: ToastSeverity,
}

impl ChartBar {
    /// Creates a sanitized [`ChartBar`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, value: u64, severity: ToastSeverity) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CHART_LABEL_BYTES),
            value,
            severity,
        }
    }

    /// Returns the compact non-color severity marker for this bar.
    #[must_use]
    pub const fn severity_marker(&self) -> &'static str {
        severity_tag(self.severity)
    }
}

/// Overflow-safe horizontal bar chart model using `u128` ratio scaling (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricBarChartModel {
    widget_id: u64,
    label: String,
    unit: String,
    bars: Vec<ChartBar>,
    max_value_override: Option<u64>,
    active: usize,
    focused: bool,
}

impl MetricBarChartModel {
    /// Creates a [`MetricBarChartModel`] capped at `MAX_CHART_BARS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut bars: Vec<ChartBar>) -> Self {
        bars.truncate(MAX_CHART_BARS);
        for bar in &mut bars {
            bar.label = sanitize_scrubbed_bounded(&bar.label, MAX_CHART_LABEL_BYTES);
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CHART_LABEL_BYTES),
            unit: String::new(),
            bars,
            max_value_override: None,
            active: 0,
            focused: false,
        }
    }

    /// Attaches a sanitized unit suffix such as `"us"` or `"KB"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_scrubbed_bounded(&unit.into(), MAX_CHART_LABEL_BYTES);
        self
    }

    /// Overrides the scaling maximum (`0` normalized to `1` fail-closed).
    #[must_use]
    pub const fn with_max_value(mut self, max_value: u64) -> Self {
        self.max_value_override = Some(if max_value == 0 { 1 } else { max_value });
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

    /// Borrows the sanitized chart label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the sanitized unit suffix.
    #[must_use]
    pub fn unit(&self) -> &str {
        &self.unit
    }

    /// Borrows retained bars.
    #[must_use]
    pub fn bars(&self) -> &[ChartBar] {
        &self.bars
    }

    /// Returns the active keyboard bar index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Reports whether this chart holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Returns the positive denominator used for bar scaling.
    #[must_use]
    pub fn effective_max_value(&self) -> u64 {
        if let Some(m) = self.max_value_override {
            return m.max(1);
        }
        self.bars.iter().map(|b| b.value).max().unwrap_or(1).max(1)
    }

    /// Computes bar width ratio in basis points (`0..=10_000`) using overflow-safe `u128` math.
    #[must_use]
    pub fn bar_ratio_bps(&self, value: u64) -> u16 {
        let max = u128::from(self.effective_max_value().max(1));
        let scaled = (u128::from(value).saturating_mul(10_000)) / max;
        scaled.min(10_000) as u16
    }

    /// Moves the active bar cursor by `delta`, clamped to `0..bars.len()`.
    pub fn move_active(&mut self, delta: isize) -> bool {
        if self.bars.is_empty() || delta == 0 {
            return false;
        }
        let max_idx = (self.bars.len() - 1) as isize;
        let next = (self.active as isize)
            .saturating_add(delta)
            .clamp(0, max_idx) as usize;
        if next == self.active {
            return false;
        }
        self.active = next;
        true
    }

    /// Jumps focus to the first bar.
    pub const fn jump_first(&mut self) -> bool {
        if self.bars.is_empty() || self.active == 0 {
            return false;
        }
        self.active = 0;
        true
    }

    /// Jumps focus to the last bar.
    pub const fn jump_last(&mut self) -> bool {
        if self.bars.is_empty() {
            return false;
        }
        let last = self.bars.len() - 1;
        if self.active == last {
            return false;
        }
        self.active = last;
        true
    }
}

/// One retained notification item inside [`NotificationCenterModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationEntry {
    pub id: u64,
    pub severity: ToastSeverity,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub timestamp_ms: u64,
}

impl NotificationEntry {
    /// Creates an unread sanitized [`NotificationEntry`].
    #[must_use]
    pub fn new(
        id: u64,
        severity: ToastSeverity,
        title: impl Into<String>,
        body: impl Into<String>,
        timestamp_ms: u64,
    ) -> Self {
        Self {
            id,
            severity,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_NOTIFICATION_TEXT_BYTES),
            body: sanitize_scrubbed_bounded(&body.into(), MAX_NOTIFICATION_TEXT_BYTES),
            read: false,
            timestamp_ms,
        }
    }

    /// Sets initial read state.
    #[must_use]
    pub const fn with_read(mut self, read: bool) -> Self {
        self.read = read;
        self
    }

    /// Formats the notification row with non-color unread and severity markers.
    #[must_use]
    pub fn format_row(&self) -> String {
        let marker = if self.read { "[ ]" } else { "[*]" };
        format!(
            "{marker} {} {} - {}",
            severity_tag(self.severity),
            self.title,
            self.body
        )
    }
}

/// Virtualized inbox model with O(1) `unread_count` tracking (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationCenterModel {
    widget_id: u64,
    label: String,
    entries: VecDeque<NotificationEntry>,
    max_entries: usize,
    unread_count: usize,
    unread_only: bool,
    active: usize,
    focused: bool,
}

impl NotificationCenterModel {
    /// Creates an empty [`NotificationCenterModel`].
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_NOTIFICATION_TEXT_BYTES),
            entries: VecDeque::new(),
            max_entries: MAX_NOTIFICATIONS,
            unread_count: 0,
            unread_only: false,
            active: 0,
            focused: false,
        }
    }

    /// Sets a custom ring buffer capacity clamped to `1..=MAX_NOTIFICATIONS`.
    #[must_use]
    pub const fn with_max_entries(mut self, max_entries: usize) -> Self {
        self.max_entries = if max_entries == 0 {
            1
        } else if max_entries > MAX_NOTIFICATIONS {
            MAX_NOTIFICATIONS
        } else {
            max_entries
        };
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Appends a sanitized notification, evicting oldest and updating `unread_count` in O(1).
    pub fn push(&mut self, mut entry: NotificationEntry) {
        entry.title = sanitize_scrubbed_bounded(&entry.title, MAX_NOTIFICATION_TEXT_BYTES);
        entry.body = sanitize_scrubbed_bounded(&entry.body, MAX_NOTIFICATION_TEXT_BYTES);
        while self.entries.len() >= self.max_entries {
            if let Some(evicted) = self.entries.pop_front()
                && !evicted.read
            {
                self.unread_count = self.unread_count.saturating_sub(1);
            }
        }
        if !entry.read {
            self.unread_count = self.unread_count.saturating_add(1);
        }
        self.entries.push_back(entry);
        self.clamp_active();
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized inbox label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows all retained entries.
    #[must_use]
    pub const fn entries(&self) -> &VecDeque<NotificationEntry> {
        &self.entries
    }

    /// Returns the O(1)-tracked unread count.
    #[must_use]
    pub const fn unread_count(&self) -> usize {
        self.unread_count
    }

    /// Reports whether read entries are filtered out.
    #[must_use]
    pub const fn unread_only(&self) -> bool {
        self.unread_only
    }

    /// Returns the active visible entry index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Reports whether this inbox holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Sets unread-only filter mode.
    pub fn set_unread_only(&mut self, unread_only: bool) {
        self.unread_only = unread_only;
        self.clamp_active();
    }

    /// Returns the count of currently visible entries under `unread_only`.
    #[must_use]
    pub fn visible_count(&self) -> usize {
        if self.unread_only {
            self.unread_count
        } else {
            self.entries.len()
        }
    }

    /// Marks the entry with matching `id` as read.
    pub fn mark_read(&mut self, id: u64) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id && !e.read) {
            entry.read = true;
            self.unread_count = self.unread_count.saturating_sub(1);
            self.clamp_active();
            true
        } else {
            false
        }
    }

    /// Marks every retained entry read.
    pub fn mark_all_read(&mut self) {
        for entry in &mut self.entries {
            entry.read = true;
        }
        self.unread_count = 0;
        self.clamp_active();
    }

    fn visible_raw_index(&self, visible_idx: usize) -> Option<usize> {
        if !self.unread_only {
            return (visible_idx < self.entries.len()).then_some(visible_idx);
        }
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.read)
            .nth(visible_idx)
            .map(|(i, _)| i)
    }

    /// Removes the active visible entry.
    pub fn dismiss_active(&mut self) -> bool {
        let Some(raw_idx) = self.visible_raw_index(self.active) else {
            return false;
        };
        if let Some(removed) = self.entries.remove(raw_idx)
            && !removed.read
        {
            self.unread_count = self.unread_count.saturating_sub(1);
        }
        self.clamp_active();
        true
    }

    /// Moves the active visible cursor by `delta`, clamped to `0..visible_count()`.
    pub fn move_active(&mut self, delta: isize) -> bool {
        let count = self.visible_count();
        if count == 0 || delta == 0 {
            return false;
        }
        let next = (self.active as isize)
            .saturating_add(delta)
            .clamp(0, (count - 1) as isize) as usize;
        if next == self.active {
            return false;
        }
        self.active = next;
        true
    }

    /// Returns references to up to `max_rows` currently visible entries.
    #[must_use]
    pub fn visible_entries(&self, max_rows: usize) -> Vec<&NotificationEntry> {
        self.entries
            .iter()
            .filter(|e| !self.unread_only || !e.read)
            .take(max_rows)
            .collect()
    }

    fn clamp_active(&mut self) {
        let count = self.visible_count();
        self.active = if count == 0 {
            0
        } else {
            self.active.min(count - 1)
        };
    }
}
