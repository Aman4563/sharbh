//! Code-level Prangri M3B Batch 7 composite models (`53`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use std::collections::VecDeque;

use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on lines retained inside one [`DrawerSheetModel`].
pub const MAX_DRAWER_LINES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for drawer title, CTA, and lines.
pub const MAX_DRAWER_TEXT_BYTES: usize = 256;

/// Hard upper bound on columns retained inside one [`KanbanBoardModel`].
pub const MAX_KANBAN_COLUMNS: usize = 8;

/// Hard upper bound on cards retained inside one [`KanbanColumn`].
pub const MAX_KANBAN_CARDS: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for board, column, and card text.
pub const MAX_KANBAN_TEXT_BYTES: usize = 128;

/// Hard upper bound on scrollback lines retained inside one [`TerminalPaneModel`].
pub const MAX_TERMINAL_LINES: usize = 2_048;

/// Hard upper bound on UTF-8 bytes retained for one terminal line.
pub const MAX_TERMINAL_LINE_BYTES: usize = 512;

/// Edge where [`DrawerSheetModel`] docks inside its container bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerEdge {
    Left,
    #[default]
    Right,
    Bottom,
}

/// Non-modal edge-docked drawer suppressed whenever Band 2 safety seal is active.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerSheetModel {
    widget_id: u64,
    edge: DrawerEdge,
    title: String,
    lines: Vec<String>,
    action_label: Option<String>,
    extent_px: u32,
    open: bool,
    dismissible: bool,
    scroll_row: usize,
    focused: bool,
}

impl DrawerSheetModel {
    /// Creates a [`DrawerSheetModel`] docked to `edge` with sanitized bounded lines.
    #[must_use]
    pub fn new(
        widget_id: u64,
        edge: DrawerEdge,
        title: impl Into<String>,
        lines: Vec<String>,
        extent_px: u32,
        open: bool,
    ) -> Self {
        let clean_lines: Vec<String> = lines
            .into_iter()
            .take(MAX_DRAWER_LINES)
            .map(|l| sanitize_scrubbed_bounded(&l, MAX_DRAWER_TEXT_BYTES))
            .collect();
        Self {
            widget_id,
            edge,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_DRAWER_TEXT_BYTES),
            lines: clean_lines,
            action_label: None,
            extent_px: extent_px.max(16),
            open,
            dismissible: true,
            scroll_row: 0,
            focused: false,
        }
    }

    /// Attaches a sanitized CTA button label; empty or whitespace-only labels are dropped.
    #[must_use]
    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        let cleaned = sanitize_scrubbed_bounded(&label.into(), MAX_DRAWER_TEXT_BYTES);
        let trimmed = cleaned.trim();
        self.action_label = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        };
        self
    }

    /// Controls whether `Escape` closes the drawer.
    #[must_use]
    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Opens or closes the drawer.
    pub const fn set_open(&mut self, open: bool) {
        self.open = open;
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

    /// Returns the docking edge.
    #[must_use]
    pub const fn edge(&self) -> DrawerEdge {
        self.edge
    }

    /// Borrows the sanitized title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Borrows retained body lines.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Borrows the optional sanitized CTA label.
    #[must_use]
    pub fn action_label(&self) -> Option<&str> {
        self.action_label.as_deref()
    }

    /// Returns the sheet extent in pixels along its docking axis.
    #[must_use]
    pub const fn extent_px(&self) -> u32 {
        self.extent_px
    }

    /// Reports whether the drawer is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Reports whether `Escape` may dismiss the drawer.
    #[must_use]
    pub const fn is_dismissible(&self) -> bool {
        self.dismissible
    }

    /// Returns the current scroll offset in rows.
    #[must_use]
    pub const fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    /// Reports whether this drawer holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Dismisses the drawer when open and `dismissible`.
    pub const fn handle_escape(&mut self) -> bool {
        if self.open && self.dismissible {
            self.open = false;
            true
        } else {
            false
        }
    }

    /// Scrolls the drawer body by `delta` rows, clamped to valid bounds.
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

    /// Returns the bounded slice of currently visible body lines.
    #[must_use]
    pub fn visible_lines(&self, visible_rows: usize) -> &[String] {
        let start = self.scroll_row.min(self.lines.len());
        let end = start.saturating_add(visible_rows).min(self.lines.len());
        &self.lines[start..end]
    }
}

/// Non-color priority tag for one [`KanbanCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KanbanPriority {
    P0,
    P1,
    #[default]
    P2,
    P3,
}

impl KanbanPriority {
    /// Returns the non-color ASCII priority badge.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::P0 => "[P0]",
            Self::P1 => "[P1]",
            Self::P2 => "[P2]",
            Self::P3 => "[P3]",
        }
    }
}

/// Single work item inside a [`KanbanColumn`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanCard {
    pub id: u64,
    pub title: String,
    pub priority: KanbanPriority,
    pub disabled: bool,
}

impl KanbanCard {
    /// Creates an enabled sanitized [`KanbanCard`].
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, priority: KanbanPriority) -> Self {
        Self {
            id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_KANBAN_TEXT_BYTES),
            priority,
            disabled: false,
        }
    }

    /// Marks this card disabled so activation and moves ignore it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Formats the card row with its non-color active marker and priority tag.
    #[must_use]
    pub fn format_row(&self, active: bool) -> String {
        let marker = if active { ">" } else { " " };
        let lock = if self.disabled { "[-]" } else { "" };
        format!("{marker}{}{} {}", self.priority.tag(), lock, self.title)
    }
}

/// Named column holding bounded [`KanbanCard`] entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanColumn {
    pub id: u64,
    pub title: String,
    pub cards: Vec<KanbanCard>,
}

impl KanbanColumn {
    /// Creates a sanitized [`KanbanColumn`] capped at `MAX_KANBAN_CARDS`.
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, mut cards: Vec<KanbanCard>) -> Self {
        cards.truncate(MAX_KANBAN_CARDS);
        for card in &mut cards {
            card.title = sanitize_scrubbed_bounded(&card.title, MAX_KANBAN_TEXT_BYTES);
        }
        Self {
            id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_KANBAN_TEXT_BYTES),
            cards,
        }
    }
}

/// Keyboard-driven multi-column [`KanbanBoardModel`] (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanBoardModel {
    widget_id: u64,
    label: String,
    columns: Vec<KanbanColumn>,
    active_col: usize,
    active_card: usize,
    focused: bool,
}

impl KanbanBoardModel {
    /// Creates a [`KanbanBoardModel`] capped at `MAX_KANBAN_COLUMNS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut columns: Vec<KanbanColumn>) -> Self {
        columns.truncate(MAX_KANBAN_COLUMNS);
        for col in &mut columns {
            col.title = sanitize_scrubbed_bounded(&col.title, MAX_KANBAN_TEXT_BYTES);
            col.cards.truncate(MAX_KANBAN_CARDS);
            for card in &mut col.cards {
                card.title = sanitize_scrubbed_bounded(&card.title, MAX_KANBAN_TEXT_BYTES);
            }
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_KANBAN_TEXT_BYTES),
            columns,
            active_col: 0,
            active_card: 0,
            focused: false,
        }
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

    /// Borrows the sanitized board label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows all columns.
    #[must_use]
    pub fn columns(&self) -> &[KanbanColumn] {
        &self.columns
    }

    /// Returns the active column index.
    #[must_use]
    pub const fn active_column(&self) -> usize {
        self.active_col
    }

    /// Returns the active card index inside the active column.
    #[must_use]
    pub const fn active_card(&self) -> usize {
        self.active_card
    }

    /// Reports whether this board holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    fn clamp_card_index(&mut self) {
        let len = self
            .columns
            .get(self.active_col)
            .map_or(0, |c| c.cards.len());
        self.active_card = if len == 0 {
            0
        } else {
            self.active_card.min(len - 1)
        };
    }

    /// Moves focus across columns by `delta`, clamping to `0..columns.len()`.
    pub fn move_column(&mut self, delta: isize) -> bool {
        if self.columns.is_empty() || delta == 0 {
            return false;
        }
        let max_col = self.columns.len() - 1;
        let next = (self.active_col as isize)
            .saturating_add(delta)
            .clamp(0, max_col as isize) as usize;
        if next == self.active_col {
            return false;
        }
        self.active_col = next;
        self.clamp_card_index();
        true
    }

    /// Moves focus across cards within the active column by `delta`.
    pub fn move_card(&mut self, delta: isize) -> bool {
        let len = self
            .columns
            .get(self.active_col)
            .map_or(0, |c| c.cards.len());
        if len == 0 || delta == 0 {
            return false;
        }
        let next = (self.active_card as isize)
            .saturating_add(delta)
            .clamp(0, (len - 1) as isize) as usize;
        if next == self.active_card {
            return false;
        }
        self.active_card = next;
        true
    }

    /// Moves the active enabled card by `delta_col` columns if destination has capacity.
    pub fn move_active_card(&mut self, delta_col: isize) -> bool {
        if self.columns.is_empty() || delta_col == 0 {
            return false;
        }
        let target_i = (self.active_col as isize).saturating_add(delta_col);
        if target_i < 0 || target_i >= self.columns.len() as isize {
            return false;
        }
        let target = target_i as usize;
        if self.columns[target].cards.len() >= MAX_KANBAN_CARDS {
            return false;
        }
        let Some(card_ref) = self.columns[self.active_col].cards.get(self.active_card) else {
            return false;
        };
        if card_ref.disabled {
            return false;
        }
        let card = self.columns[self.active_col].cards.remove(self.active_card);
        let new_idx = self.columns[target].cards.len();
        self.columns[target].cards.push(card);
        self.active_col = target;
        self.active_card = new_idx;
        true
    }
}

/// Non-color line kind prefix for [`TerminalPaneModel`] rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TerminalLineKind {
    #[default]
    Output,
    Command,
    Error,
}

impl TerminalLineKind {
    /// Returns the non-color ASCII row prefix.
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Output => "  ",
            Self::Command => "$ ",
            Self::Error => "! ",
        }
    }
}

/// Single sanitized line retained in a [`TerminalPaneModel`] ring buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalLine {
    pub id: u64,
    pub kind: TerminalLineKind,
    pub text: String,
}

impl TerminalLine {
    /// Creates a sanitized [`TerminalLine`].
    #[must_use]
    pub fn new(id: u64, kind: TerminalLineKind, text: impl Into<String>) -> Self {
        Self {
            id,
            kind,
            text: sanitize_scrubbed_bounded(&text.into(), MAX_TERMINAL_LINE_BYTES),
        }
    }

    /// Formats the line with its non-color ASCII prefix.
    #[must_use]
    pub fn format_row(&self) -> String {
        format!("{}{}", self.kind.prefix(), self.text)
    }
}

/// Virtualized scrollback pane with `[TAIL]`/`[HOLD]` state (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalPaneModel {
    widget_id: u64,
    label: String,
    lines: VecDeque<TerminalLine>,
    max_lines: usize,
    scroll_row: usize,
    follow_tail: bool,
    selected_line: Option<usize>,
    focused: bool,
}

impl TerminalPaneModel {
    /// Creates an empty [`TerminalPaneModel`] with tail-following enabled.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TERMINAL_LINE_BYTES),
            lines: VecDeque::new(),
            max_lines: MAX_TERMINAL_LINES,
            scroll_row: 0,
            follow_tail: true,
            selected_line: None,
            focused: false,
        }
    }

    /// Sets a custom ring buffer capacity clamped to `1..=MAX_TERMINAL_LINES`.
    #[must_use]
    pub const fn with_max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = if max_lines == 0 {
            1
        } else if max_lines > MAX_TERMINAL_LINES {
            MAX_TERMINAL_LINES
        } else {
            max_lines
        };
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Enables or disables tail-following mode.
    pub fn set_follow_tail(&mut self, follow: bool) {
        self.follow_tail = follow;
        if follow {
            self.scroll_row = self.lines.len();
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized pane label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows buffered terminal lines.
    #[must_use]
    pub const fn lines(&self) -> &VecDeque<TerminalLine> {
        &self.lines
    }

    /// Reports whether new lines snap scroll to the bottom.
    #[must_use]
    pub const fn follow_tail(&self) -> bool {
        self.follow_tail
    }

    /// Returns the current scroll offset in rows.
    #[must_use]
    pub const fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    /// Returns the selected line index, if any.
    #[must_use]
    pub const fn selected_line(&self) -> Option<usize> {
        self.selected_line
    }

    /// Reports whether this pane holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Appends one sanitized line, evicting oldest when reaching `max_lines`.
    pub fn push_line(&mut self, mut line: TerminalLine) {
        line.text = sanitize_scrubbed_bounded(&line.text, MAX_TERMINAL_LINE_BYTES);
        while self.lines.len() >= self.max_lines {
            let _ = self.lines.pop_front();
        }
        self.lines.push_back(line);
        if self.follow_tail || self.scroll_row > self.lines.len() {
            self.scroll_row = self.lines.len();
        }
    }

    /// Clears all buffered scrollback lines.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.scroll_row = 0;
        self.selected_line = None;
    }

    /// Scrolls the scrollback view by `delta` rows, updating `follow_tail` automatically.
    pub fn scroll_by(&mut self, delta: isize, visible_rows: usize) -> usize {
        let max_scroll = self.lines.len().saturating_sub(visible_rows);
        let cur = self.scroll_row.min(max_scroll);
        let next = if delta >= 0 {
            cur.saturating_add(delta as usize)
        } else {
            cur.saturating_sub(delta.unsigned_abs())
        }
        .min(max_scroll);
        self.scroll_row = next;
        if delta < 0 && next < max_scroll {
            self.follow_tail = false;
        } else if next == max_scroll {
            self.follow_tail = true;
        }
        next
    }

    /// Returns references to the bounded slice of currently visible scrollback lines.
    #[must_use]
    pub fn visible_lines(&self, visible_rows: usize) -> Vec<&TerminalLine> {
        let max_scroll = self.lines.len().saturating_sub(visible_rows);
        let start = if self.follow_tail {
            max_scroll
        } else {
            self.scroll_row.min(max_scroll)
        };
        self.lines.iter().skip(start).take(visible_rows).collect()
    }
}
