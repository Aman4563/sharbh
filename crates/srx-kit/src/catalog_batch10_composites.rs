//! Code-level Prangri M3B Batch 10 composite models (`68/68` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use std::collections::VecDeque;

use crate::composites::ToastSeverity;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on items retained inside one [`CommandBarModel`].
pub const MAX_COMMAND_BAR_ITEMS: usize = 24;

/// Hard upper bound on UTF-8 bytes retained for command labels and shortcuts.
pub const MAX_COMMAND_LABEL_BYTES: usize = 48;

/// Hard upper bound on events retained inside one [`TimelineFeedModel`].
pub const MAX_TIMELINE_EVENTS: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for timeline text fields.
pub const MAX_TIMELINE_TEXT_BYTES: usize = 160;

const fn severity_marker(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Info => "[*]",
        ToastSeverity::Pass => "[v]",
        ToastSeverity::Warn => "[!]",
        ToastSeverity::Fail => "[X]",
    }
}

/// Classification of one [`CommandBarItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CommandBarItemKind {
    #[default]
    Button,
    Toggle,
    Separator,
}

/// Single command button, toggle, or separator inside [`CommandBarModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBarItem {
    pub id: u64,
    pub kind: CommandBarItemKind,
    pub label: String,
    pub shortcut: String,
    pub pressed: bool,
    pub disabled: bool,
}

impl CommandBarItem {
    /// Creates a button item.
    #[must_use]
    pub fn button(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            kind: CommandBarItemKind::Button,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_COMMAND_LABEL_BYTES),
            shortcut: String::new(),
            pressed: false,
            disabled: false,
        }
    }

    /// Creates a stateful toggle item.
    #[must_use]
    pub fn toggle(id: u64, label: impl Into<String>, pressed: bool) -> Self {
        Self {
            id,
            kind: CommandBarItemKind::Toggle,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_COMMAND_LABEL_BYTES),
            shortcut: String::new(),
            pressed,
            disabled: false,
        }
    }

    /// Creates a non-interactive separator item.
    #[must_use]
    pub const fn separator(id: u64) -> Self {
        Self {
            id,
            kind: CommandBarItemKind::Separator,
            label: String::new(),
            shortcut: String::new(),
            pressed: false,
            disabled: true,
        }
    }

    /// Attaches a sanitized shortcut hint.
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = sanitize_scrubbed_bounded(&shortcut.into(), MAX_COMMAND_LABEL_BYTES);
        self
    }

    /// Marks the item disabled when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Reports whether this item can hold focus or be activated.
    #[must_use]
    pub const fn is_focusable(&self) -> bool {
        !self.disabled && !matches!(self.kind, CommandBarItemKind::Separator)
    }

    /// Formats the chip label with toggle state and optional shortcut hint.
    #[must_use]
    pub fn format_chip(&self) -> String {
        let base = match self.kind {
            CommandBarItemKind::Separator => return "|".to_owned(),
            CommandBarItemKind::Toggle if self.pressed => format!("[x] {}", self.label),
            CommandBarItemKind::Toggle => format!("[ ] {}", self.label),
            CommandBarItemKind::Button => format!("[{}]", self.label),
        };
        if self.shortcut.is_empty() {
            base
        } else {
            format!("{base} ({})", self.shortcut)
        }
    }
}

/// Keyboard-navigable horizontal toolbar with overflow indicator (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBarModel {
    widget_id: u64,
    label: String,
    items: Vec<CommandBarItem>,
    active: usize,
    focused: bool,
}

impl CommandBarModel {
    /// Creates a [`CommandBarModel`] capped at `MAX_COMMAND_BAR_ITEMS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut items: Vec<CommandBarItem>) -> Self {
        items.truncate(MAX_COMMAND_BAR_ITEMS);
        for item in &mut items {
            item.label = sanitize_scrubbed_bounded(&item.label, MAX_COMMAND_LABEL_BYTES);
            item.shortcut = sanitize_scrubbed_bounded(&item.shortcut, MAX_COMMAND_LABEL_BYTES);
        }
        let active = items
            .iter()
            .position(CommandBarItem::is_focusable)
            .unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_COMMAND_LABEL_BYTES),
            items,
            active,
            focused: false,
        }
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Moves focus to the next/previous focusable item, skipping disabled/separator items.
    pub fn move_active(&mut self, delta: isize) -> bool {
        if self.items.is_empty() || delta == 0 {
            return false;
        }
        let step: isize = if delta > 0 { 1 } else { -1 };
        let mut idx = self.active as isize;
        let len = self.items.len() as isize;
        loop {
            idx += step;
            if idx < 0 || idx >= len {
                return false;
            }
            if self.items[idx as usize].is_focusable() {
                self.active = idx as usize;
                return true;
            }
        }
    }

    /// Activates the current item if focusable, toggling state for [`CommandBarItemKind::Toggle`].
    pub fn activate_active(&mut self) -> Option<u64> {
        let item = self.items.get_mut(self.active)?;
        if !item.is_focusable() {
            return None;
        }
        if matches!(item.kind, CommandBarItemKind::Toggle) {
            item.pressed = !item.pressed;
        }
        Some(item.id)
    }

    /// Reports whether item at `idx` currently holds keyboard focus (`18ea7fb`).
    #[must_use]
    pub fn is_item_focused(&self, idx: usize) -> bool {
        self.focused
            && idx == self.active
            && self
                .items
                .get(idx)
                .is_some_and(CommandBarItem::is_focusable)
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized toolbar label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows retained toolbar items.
    #[must_use]
    pub fn items(&self) -> &[CommandBarItem] {
        &self.items
    }

    /// Returns the active item index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Reports whether the toolbar holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// One chronological activity record inside [`TimelineFeedModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineEvent {
    pub id: u64,
    pub severity: ToastSeverity,
    pub timestamp: String,
    pub actor: String,
    pub summary: String,
}

impl TimelineEvent {
    /// Creates a sanitized [`TimelineEvent`].
    #[must_use]
    pub fn new(
        id: u64,
        severity: ToastSeverity,
        timestamp: impl Into<String>,
        actor: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            id,
            severity,
            timestamp: sanitize_scrubbed_bounded(&timestamp.into(), MAX_TIMELINE_TEXT_BYTES),
            actor: sanitize_scrubbed_bounded(&actor.into(), MAX_TIMELINE_TEXT_BYTES),
            summary: sanitize_scrubbed_bounded(&summary.into(), MAX_TIMELINE_TEXT_BYTES),
        }
    }

    /// Formats this event with its non-color ASCII severity prefix.
    #[must_use]
    pub fn format_row(&self) -> String {
        format!(
            "{} {} {}: {}",
            severity_marker(self.severity),
            self.timestamp,
            self.actor,
            self.summary
        )
    }
}

/// Virtualized chronological feed with O(1) ring eviction (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineFeedModel {
    widget_id: u64,
    label: String,
    events: VecDeque<TimelineEvent>,
    active: usize,
    scroll_row: usize,
    focused: bool,
}

impl TimelineFeedModel {
    /// Creates a [`TimelineFeedModel`] keeping at most the newest `MAX_TIMELINE_EVENTS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, events: Vec<TimelineEvent>) -> Self {
        let mut feed = Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TIMELINE_TEXT_BYTES),
            events: VecDeque::new(),
            active: 0,
            scroll_row: 0,
            focused: false,
        };
        for ev in events {
            feed.push_event(ev);
        }
        feed
    }

    /// Appends one sanitized event, evicting the oldest and shifting `active` in O(1) (`18ea7fb`).
    pub fn push_event(&mut self, mut event: TimelineEvent) {
        event.timestamp = sanitize_scrubbed_bounded(&event.timestamp, MAX_TIMELINE_TEXT_BYTES);
        event.actor = sanitize_scrubbed_bounded(&event.actor, MAX_TIMELINE_TEXT_BYTES);
        event.summary = sanitize_scrubbed_bounded(&event.summary, MAX_TIMELINE_TEXT_BYTES);
        if self.events.len() >= MAX_TIMELINE_EVENTS {
            let _ = self.events.pop_front();
            self.active = self.active.saturating_sub(1);
            self.scroll_row = self.scroll_row.saturating_sub(1);
        }
        self.events.push_back(event);
        if !self.events.is_empty() {
            self.active = self.active.min(self.events.len() - 1);
        }
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Moves the active row cursor by `delta`, clamped to retained events.
    pub fn move_active(&mut self, delta: isize) -> bool {
        if self.events.is_empty() || delta == 0 {
            return false;
        }
        let max_idx = (self.events.len() - 1) as isize;
        let next = (self.active as isize)
            .saturating_add(delta)
            .clamp(0, max_idx) as usize;
        if next == self.active {
            return false;
        }
        self.active = next;
        true
    }

    /// Scrolls the feed by `delta` rows, clamped to valid bounds.
    pub fn scroll_by(&mut self, delta: isize, visible_rows: usize) -> usize {
        let max_scroll = self.events.len().saturating_sub(visible_rows);
        let next = if delta >= 0 {
            self.scroll_row.saturating_add(delta as usize)
        } else {
            self.scroll_row.saturating_sub(delta.unsigned_abs())
        };
        self.scroll_row = next.min(max_scroll);
        self.scroll_row
    }

    /// Returns the bounded slice of currently visible events.
    #[must_use]
    pub fn visible_events(&self, visible_rows: usize) -> Vec<&TimelineEvent> {
        let start = self.scroll_row.min(self.events.len());
        self.events.iter().skip(start).take(visible_rows).collect()
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized feed label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows retained events.
    #[must_use]
    pub const fn events(&self) -> &VecDeque<TimelineEvent> {
        &self.events
    }

    /// Returns the active keyboard row index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Returns the current scroll offset in rows.
    #[must_use]
    pub const fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    /// Reports whether the feed holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}
