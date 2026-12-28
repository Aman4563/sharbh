//! Code-level Prangri M3B Batch 6 composite models (`48`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::controls::{SplitTabItem, sanitize_scrubbed_bounded, step_cyclic_candidate};

/// Hard upper bound on tab pages retained inside one [`TabPanelContainerModel`].
pub const MAX_TAB_PANELS: usize = 16;

/// Hard upper bound on lines retained inside one tab panel page.
pub const MAX_PANEL_LINES: usize = 512;

/// Hard upper bound on UTF-8 bytes retained for one panel line.
pub const MAX_PANEL_LINE_BYTES: usize = 256;

/// Hard upper bound on steps retained inside one [`StepperWizardModel`].
pub const MAX_WIZARD_STEPS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for wizard text fields.
pub const MAX_WIZARD_TEXT_BYTES: usize = 160;

/// One tab header paired with sanitized virtualized body lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabPanelPage {
    pub tab: SplitTabItem,
    pub lines: Vec<String>,
}

impl TabPanelPage {
    /// Creates an enabled [`TabPanelPage`] with bounded, sanitized lines.
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, lines: Vec<String>) -> Self {
        let clean_label = sanitize_scrubbed_bounded(&label.into(), MAX_PANEL_LINE_BYTES);
        let clean_lines = lines
            .into_iter()
            .take(MAX_PANEL_LINES)
            .map(|l| sanitize_scrubbed_bounded(&l, MAX_PANEL_LINE_BYTES))
            .collect();
        Self {
            tab: SplitTabItem::new(id, clean_label),
            lines: clean_lines,
        }
    }

    /// Marks the underlying tab disabled so keyboard and pointer navigation skip it.
    #[must_use]
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.tab = self.tab.with_disabled(disabled);
        self
    }

    /// Formats the non-color tab label marker (`[-]`, `[*label*]`, or plain label).
    #[must_use]
    pub fn format_marker(&self, selected: bool) -> String {
        if self.tab.disabled {
            if self.tab.label.is_empty() {
                "[-]".to_owned()
            } else {
                format!("[-] {}", self.tab.label)
            }
        } else if selected {
            if self.tab.label.is_empty() {
                "[*]".to_owned()
            } else {
                format!("[*{}*]", self.tab.label)
            }
        } else {
            self.tab.label.clone()
        }
    }
}

/// Accessible tab strip bound to a scrollable panel body (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabPanelContainerModel {
    widget_id: u64,
    label: String,
    pages: Vec<TabPanelPage>,
    active: usize,
    scroll_row: usize,
    focused: bool,
}

impl TabPanelContainerModel {
    /// Creates a [`TabPanelContainerModel`] selecting the first enabled page.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut pages: Vec<TabPanelPage>) -> Self {
        pages.truncate(MAX_TAB_PANELS);
        for page in &mut pages {
            page.tab.label = sanitize_scrubbed_bounded(&page.tab.label, MAX_PANEL_LINE_BYTES);
            page.lines.truncate(MAX_PANEL_LINES);
            for line in &mut page.lines {
                *line = sanitize_scrubbed_bounded(line, MAX_PANEL_LINE_BYTES);
            }
        }
        let active = pages.iter().position(|p| !p.tab.disabled).unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_PANEL_LINE_BYTES),
            pages,
            active,
            scroll_row: 0,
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

    /// Borrows the sanitized container label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the active tab page index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the active tab page, if any.
    #[must_use]
    pub fn active_page(&self) -> Option<&TabPanelPage> {
        self.pages.get(self.active)
    }

    /// Borrows all retained tab pages.
    #[must_use]
    pub fn pages(&self) -> &[TabPanelPage] {
        &self.pages
    }

    /// Returns the current body scroll row offset.
    #[must_use]
    pub const fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    /// Reports whether this container holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Switches active page if `idx` refers to an enabled page; resets `scroll_row`.
    pub fn set_active(&mut self, idx: usize) -> bool {
        if self.pages.get(idx).is_none_or(|p| p.tab.disabled) {
            return false;
        }
        self.active = idx;
        self.scroll_row = 0;
        true
    }

    /// Replaces the sanitized lines for page `idx`, clamping `scroll_row` if active shrinks.
    pub fn set_page_lines(&mut self, idx: usize, lines: Vec<String>) {
        let Some(page) = self.pages.get_mut(idx) else {
            return;
        };
        page.lines = lines
            .into_iter()
            .take(MAX_PANEL_LINES)
            .map(|l| sanitize_scrubbed_bounded(&l, MAX_PANEL_LINE_BYTES))
            .collect();
        if idx == self.active {
            let max_start = page.lines.len().saturating_sub(1);
            if self.scroll_row > max_start {
                self.scroll_row = max_start;
            }
        }
    }

    fn enabled_indices(&self) -> Vec<usize> {
        self.pages
            .iter()
            .enumerate()
            .filter_map(|(idx, p)| (!p.tab.disabled).then_some(idx))
            .collect()
    }

    /// Steps cyclically to the next enabled tab page.
    pub fn step_next(&mut self) -> bool {
        let enabled = self.enabled_indices();
        let Some(next) = step_cyclic_candidate(&enabled, Some(self.active), 1) else {
            return false;
        };
        if next == self.active {
            return false;
        }
        self.set_active(next)
    }

    /// Steps cyclically to the previous enabled tab page.
    pub fn step_prev(&mut self) -> bool {
        let enabled = self.enabled_indices();
        let Some(prev) = step_cyclic_candidate(&enabled, Some(self.active), -1) else {
            return false;
        };
        if prev == self.active {
            return false;
        }
        self.set_active(prev)
    }

    /// Jumps to the first enabled tab page.
    pub fn jump_first(&mut self) -> bool {
        let Some(idx) = self.pages.iter().position(|p| !p.tab.disabled) else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.set_active(idx)
    }

    /// Jumps to the last enabled tab page.
    pub fn jump_last(&mut self) -> bool {
        let Some(idx) = self.pages.iter().rposition(|p| !p.tab.disabled) else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.set_active(idx)
    }

    /// Scrolls the active panel body by `delta` rows, clamped to valid bounds.
    pub fn scroll_by(&mut self, delta: isize, visible_rows: usize) -> usize {
        let total = self.active_page().map_or(0, |p| p.lines.len());
        let max_scroll = total.saturating_sub(visible_rows);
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
        let Some(page) = self.active_page() else {
            return &[];
        };
        let start = self.scroll_row.min(page.lines.len());
        let end = start.saturating_add(visible_rows).min(page.lines.len());
        &page.lines[start..end]
    }
}

/// Non-color progress state for one [`WizardStep`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WizardStepStatus {
    #[default]
    Pending,
    Active,
    Completed,
    Error,
    Skipped,
}

impl WizardStepStatus {
    /// Returns the ASCII non-color status marker.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Pending => "[ ]",
            Self::Active => "[*]",
            Self::Completed => "[v]",
            Self::Error => "[!]",
            Self::Skipped => "[-]",
        }
    }
}

/// Layout orientation for [`StepperWizardModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WizardOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Single step entry inside a [`StepperWizardModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WizardStep {
    pub id: u64,
    pub label: String,
    pub detail: String,
    pub status: WizardStepStatus,
    pub disabled: bool,
}

impl WizardStep {
    /// Creates a sanitized pending [`WizardStep`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_WIZARD_TEXT_BYTES),
            detail: sanitize_scrubbed_bounded(&detail.into(), MAX_WIZARD_TEXT_BYTES),
            status: WizardStepStatus::Pending,
            disabled: false,
        }
    }

    /// Sets the step status marker.
    #[must_use]
    pub const fn with_status(mut self, status: WizardStepStatus) -> Self {
        self.status = status;
        self
    }

    /// Marks this step disabled so navigation skips it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Formats the step row with its ASCII non-color progress marker.
    #[must_use]
    pub fn format_row(&self) -> String {
        if self.label.is_empty() {
            self.status.marker().to_owned()
        } else {
            format!("{} {}", self.status.marker(), self.label)
        }
    }
}

/// Multi-step workflow progress indicator (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepperWizardModel {
    widget_id: u64,
    label: String,
    steps: Vec<WizardStep>,
    active: usize,
    orientation: WizardOrientation,
    focused: bool,
}

impl StepperWizardModel {
    /// Creates a [`StepperWizardModel`] capped at `MAX_WIZARD_STEPS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut steps: Vec<WizardStep>) -> Self {
        steps.truncate(MAX_WIZARD_STEPS);
        for step in &mut steps {
            step.label = sanitize_scrubbed_bounded(&step.label, MAX_WIZARD_TEXT_BYTES);
            step.detail = sanitize_scrubbed_bounded(&step.detail, MAX_WIZARD_TEXT_BYTES);
        }
        let active = steps
            .iter()
            .position(|s| !s.disabled && s.status == WizardStepStatus::Active)
            .or_else(|| steps.iter().position(|s| !s.disabled))
            .unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_WIZARD_TEXT_BYTES),
            steps,
            active,
            orientation: WizardOrientation::Horizontal,
            focused: false,
        }
    }

    /// Selects horizontal or vertical step layout.
    #[must_use]
    pub const fn with_orientation(mut self, orientation: WizardOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the initial active enabled step index.
    #[must_use]
    pub fn with_active(mut self, idx: usize) -> Self {
        if self.steps.get(idx).is_some_and(|s| !s.disabled) {
            self.active = idx;
        }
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

    /// Borrows the sanitized wizard label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the configured layout orientation.
    #[must_use]
    pub const fn orientation(&self) -> WizardOrientation {
        self.orientation
    }

    /// Borrows retained wizard steps.
    #[must_use]
    pub fn steps(&self) -> &[WizardStep] {
        &self.steps
    }

    /// Returns the active step index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the active step, if any.
    #[must_use]
    pub fn active_step(&self) -> Option<&WizardStep> {
        self.steps.get(self.active)
    }

    /// Reports whether this wizard holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates the status of step `idx`.
    pub fn set_step_status(&mut self, idx: usize, status: WizardStepStatus) {
        if let Some(step) = self.steps.get_mut(idx) {
            step.status = status;
        }
    }

    /// Marks the active step completed and advances to the next enabled step.
    pub fn advance(&mut self) -> bool {
        let len = self.steps.len();
        if len == 0 {
            return false;
        }
        let mut next = self.active.saturating_add(1);
        while next < len {
            if self.steps.get(next).is_some_and(|s| !s.disabled) {
                if let Some(cur) = self.steps.get_mut(self.active) {
                    cur.status = WizardStepStatus::Completed;
                }
                self.active = next;
                if let Some(dst) = self.steps.get_mut(next) {
                    dst.status = WizardStepStatus::Active;
                }
                return true;
            }
            next = next.saturating_add(1);
        }
        false
    }

    /// Moves focus and active step back to the previous enabled step.
    pub fn retreat(&mut self) -> bool {
        let mut prev = self.active;
        while prev > 0 {
            prev -= 1;
            if self.steps.get(prev).is_some_and(|s| !s.disabled) {
                if let Some(cur) = self.steps.get_mut(self.active)
                    && cur.status == WizardStepStatus::Active
                {
                    cur.status = WizardStepStatus::Pending;
                }
                self.active = prev;
                if let Some(dst) = self.steps.get_mut(prev) {
                    dst.status = WizardStepStatus::Active;
                }
                return true;
            }
        }
        false
    }

    fn enabled_indices(&self) -> Vec<usize> {
        self.steps
            .iter()
            .enumerate()
            .filter_map(|(idx, s)| (!s.disabled).then_some(idx))
            .collect()
    }

    /// Moves focus cyclically to the next enabled step without altering statuses.
    pub fn move_next(&mut self) -> bool {
        let enabled = self.enabled_indices();
        let Some(next) = step_cyclic_candidate(&enabled, Some(self.active), 1) else {
            return false;
        };
        if next == self.active {
            return false;
        }
        self.active = next;
        true
    }

    /// Moves focus cyclically to the previous enabled step without altering statuses.
    pub fn move_prev(&mut self) -> bool {
        let enabled = self.enabled_indices();
        let Some(prev) = step_cyclic_candidate(&enabled, Some(self.active), -1) else {
            return false;
        };
        if prev == self.active {
            return false;
        }
        self.active = prev;
        true
    }

    /// Jumps focus to the first enabled step.
    pub fn jump_first(&mut self) -> bool {
        let Some(idx) = self.steps.iter().position(|s| !s.disabled) else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.active = idx;
        true
    }

    /// Jumps focus to the last enabled step.
    pub fn jump_last(&mut self) -> bool {
        let Some(idx) = self.steps.iter().rposition(|s| !s.disabled) else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.active = idx;
        true
    }
}
