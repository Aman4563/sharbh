//! Code-level Prangri M3B Batch 3 widget models (`33/43` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::controls::{sanitize_scrubbed_bounded, step_cyclic_candidate};

/// Hard upper bound on UTF-8 bytes retained for stepper labels.
pub const MAX_STEPPER_LABEL_BYTES: usize = 256;
/// Hard upper bound on UTF-8 bytes retained for stepper unit suffixes.
pub const MAX_STEPPER_UNIT_BYTES: usize = 32;
/// Hard upper bound on chips retained inside one [`ChipGroupModel`].
pub const MAX_CHIPS: usize = 64;
/// Hard upper bound on UTF-8 bytes retained for one chip label.
pub const MAX_CHIP_LABEL_BYTES: usize = 128;
/// Hard upper bound on items retained inside one [`ContextMenuModel`].
pub const MAX_MENU_ITEMS: usize = 64;
/// Hard upper bound on UTF-8 bytes retained for menu labels and shortcuts.
pub const MAX_MENU_TEXT_BYTES: usize = 128;

/// Fail-closed bounded integer stepper model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumericStepperModel {
    widget_id: u64,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    step: i64,
    page_step: i64,
    value: i64,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl NumericStepperModel {
    /// Creates a [`NumericStepperModel`]; normalizes inverted `min > max` fail-closed.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        min: i64,
        max: i64,
        step: i64,
        value: i64,
    ) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let clean_step = step.max(1);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_STEPPER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            step: clean_step,
            page_step: clean_step.saturating_mul(10),
            value: value.clamp(lo, hi),
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    /// Sets the page step magnitude (clamped `>= step`).
    #[must_use]
    pub fn with_page_step(mut self, page_step: i64) -> Self {
        self.page_step = page_step.max(self.step);
        self
    }

    /// Sets a scrubbed unit suffix such as `"px"` or `"ms"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_scrubbed_bounded(&unit.into(), MAX_STEPPER_UNIT_BYTES);
        self
    }

    /// Marks this stepper disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks this stepper read-only.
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
    pub fn unit(&self) -> &str {
        &self.unit
    }

    #[must_use]
    pub const fn bounds_range(&self) -> (i64, i64) {
        (self.min, self.max)
    }

    #[must_use]
    pub const fn value(&self) -> i64 {
        self.value
    }

    #[must_use]
    pub const fn step(&self) -> i64 {
        self.step
    }

    #[must_use]
    pub const fn page_step(&self) -> i64 {
        self.page_step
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

    /// Sets the value clamped to `min..=max`.
    pub fn set_value(&mut self, value: i64) {
        self.value = value.clamp(self.min, self.max);
    }

    /// Adjusts `value` by saturating `delta` clamped to `min..=max`.
    pub fn step_by(&mut self, delta: i64) -> bool {
        if self.disabled || self.read_only {
            return false;
        }
        let next = self.value.saturating_add(delta).clamp(self.min, self.max);
        if next == self.value {
            return false;
        }
        self.value = next;
        true
    }

    pub fn step_up(&mut self) -> bool {
        self.step_by(self.step)
    }

    pub fn step_down(&mut self) -> bool {
        self.step_by(self.step.saturating_neg())
    }

    pub fn page_up(&mut self) -> bool {
        self.step_by(self.page_step)
    }

    pub fn page_down(&mut self) -> bool {
        self.step_by(self.page_step.saturating_neg())
    }

    pub fn set_min(&mut self) -> bool {
        if self.disabled || self.read_only || self.value == self.min {
            return false;
        }
        self.value = self.min;
        true
    }

    pub fn set_max(&mut self) -> bool {
        if self.disabled || self.read_only || self.value == self.max {
            return false;
        }
        self.value = self.max;
        true
    }

    /// Formats the current value with its unit suffix when non-empty.
    #[must_use]
    pub fn format_display(&self) -> String {
        if self.unit.is_empty() {
            self.value.to_string()
        } else {
            format!("{} {}", self.value, self.unit)
        }
    }
}

/// One toggleable or removable chip inside a [`ChipGroupModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipItem {
    pub id: u64,
    pub label: String,
    pub selected: bool,
    pub removable: bool,
    pub disabled: bool,
}

impl ChipItem {
    /// Creates a scrubbed enabled [`ChipItem`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CHIP_LABEL_BYTES),
            selected: false,
            removable: false,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    #[must_use]
    pub const fn with_removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Formats a non-color ASCII chip marker matching Prangri's `ChipItem::format_marker`.
    #[must_use]
    pub fn format_marker(&self) -> String {
        let prefix = if self.disabled {
            "[-"
        } else if self.selected {
            "[*"
        } else {
            "[ "
        };
        if self.label.is_empty() {
            if self.removable && !self.disabled {
                format!("{prefix} x]")
            } else {
                format!("{prefix}]")
            }
        } else if self.removable && !self.disabled {
            format!("{prefix} {} x]", self.label)
        } else {
            format!("{prefix} {}]", self.label)
        }
    }
}

/// Keyboard-roving horizontal chip group model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipGroupModel {
    widget_id: u64,
    label: String,
    chips: Vec<ChipItem>,
    multi_select: bool,
    focus_idx: usize,
    focused: bool,
}

impl ChipGroupModel {
    /// Creates a [`ChipGroupModel`] capped at [`MAX_CHIPS`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        mut chips: Vec<ChipItem>,
        multi_select: bool,
    ) -> Self {
        chips.truncate(MAX_CHIPS);
        for chip in &mut chips {
            chip.label = sanitize_scrubbed_bounded(&chip.label, MAX_CHIP_LABEL_BYTES);
        }
        let focus_idx = chips.iter().position(|c| !c.disabled).unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CHIP_LABEL_BYTES),
            chips,
            multi_select,
            focus_idx,
            focused: false,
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
    pub fn chips(&self) -> &[ChipItem] {
        &self.chips
    }

    #[must_use]
    pub const fn is_multi_select(&self) -> bool {
        self.multi_select
    }

    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        self.chips
            .get(self.focus_idx)
            .filter(|c| !c.disabled)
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
            .chips
            .iter()
            .enumerate()
            .filter_map(|(i, c)| (!c.disabled).then_some(i))
            .collect();
        let next = step_cyclic_candidate(&candidates, Some(self.focus_idx), 1)?;
        self.focus_idx = next;
        Some(next)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        let candidates: Vec<usize> = self
            .chips
            .iter()
            .enumerate()
            .filter_map(|(i, c)| (!c.disabled).then_some(i))
            .collect();
        let prev = step_cyclic_candidate(&candidates, Some(self.focus_idx), -1)?;
        self.focus_idx = prev;
        Some(prev)
    }

    /// Toggles selection of `index` when enabled; clears peers in single-select mode.
    pub fn toggle_at(&mut self, index: usize) -> bool {
        let Some(chip) = self.chips.get(index) else {
            return false;
        };
        if chip.disabled {
            return false;
        }
        let next_selected = !chip.selected;
        if !self.multi_select && next_selected {
            for item in &mut self.chips {
                item.selected = false;
            }
        }
        if let Some(target) = self.chips.get_mut(index) {
            target.selected = next_selected;
            self.focus_idx = index;
            true
        } else {
            false
        }
    }

    pub fn toggle_active(&mut self) -> Option<usize> {
        let idx = self.active_index()?;
        self.toggle_at(idx).then_some(idx)
    }

    /// Removes the active chip when removable and enabled, refocusing the nearest enabled chip.
    pub fn remove_active(&mut self) -> Option<ChipItem> {
        let idx = self.active_index()?;
        if !self.chips.get(idx).is_some_and(|c| c.removable) {
            return None;
        }
        let removed = self.chips.remove(idx);
        let len = self.chips.len();
        if len == 0 {
            self.focus_idx = 0;
        } else {
            let start = idx.min(len - 1);
            self.focus_idx = if self.chips.get(start).is_some_and(|c| !c.disabled) {
                start
            } else {
                self.chips.iter().position(|c| !c.disabled).unwrap_or(0)
            };
        }
        Some(removed)
    }
}

/// Discriminator for flat [`ContextMenuModel`] entries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuItemKind {
    #[default]
    Action,
    Separator,
}

/// One flat action or separator inside a [`ContextMenuModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub id: u64,
    pub kind: MenuItemKind,
    pub label: String,
    pub shortcut: Option<String>,
    pub disabled: bool,
}

impl MenuItem {
    /// Creates an enabled action entry.
    #[must_use]
    pub fn action(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            kind: MenuItemKind::Action,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_MENU_TEXT_BYTES),
            shortcut: None,
            disabled: false,
        }
    }

    /// Creates a non-interactive separator rule.
    #[must_use]
    pub const fn separator(id: u64) -> Self {
        Self {
            id,
            kind: MenuItemKind::Separator,
            label: String::new(),
            shortcut: None,
            disabled: true,
        }
    }

    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        let cleaned = sanitize_scrubbed_bounded(&shortcut.into(), MAX_MENU_TEXT_BYTES);
        self.shortcut = (!cleaned.is_empty()).then_some(cleaned);
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn is_interactive(&self) -> bool {
        matches!(self.kind, MenuItemKind::Action) && !self.disabled
    }
}

/// Flat non-cascading Band-1 popup menu model (`0` Band 2 ops; suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMenuModel {
    widget_id: u64,
    label: String,
    items: Vec<MenuItem>,
    anchor_x: i32,
    anchor_y: i32,
    focus_idx: usize,
    open: bool,
    focused: bool,
}

impl ContextMenuModel {
    /// Creates a [`ContextMenuModel`] capped at [`MAX_MENU_ITEMS`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        mut items: Vec<MenuItem>,
        anchor_x: i32,
        anchor_y: i32,
        open: bool,
    ) -> Self {
        items.truncate(MAX_MENU_ITEMS);
        for item in &mut items {
            item.label = sanitize_scrubbed_bounded(&item.label, MAX_MENU_TEXT_BYTES);
            item.shortcut = item.shortcut.take().and_then(|s| {
                let cleaned = sanitize_scrubbed_bounded(&s, MAX_MENU_TEXT_BYTES);
                (!cleaned.is_empty()).then_some(cleaned)
            });
        }
        let focus_idx = items.iter().position(MenuItem::is_interactive).unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_MENU_TEXT_BYTES),
            items,
            anchor_x,
            anchor_y,
            focus_idx,
            open,
            focused: false,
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
    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }

    #[must_use]
    pub const fn anchor(&self) -> (i32, i32) {
        (self.anchor_x, self.anchor_y)
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    pub fn open_at(&mut self, x: i32, y: i32) {
        self.anchor_x = x;
        self.anchor_y = y;
        self.open = true;
        self.focus_idx = self
            .items
            .iter()
            .position(MenuItem::is_interactive)
            .unwrap_or(0);
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        self.items
            .get(self.focus_idx)
            .filter(|item| item.is_interactive())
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
            .filter_map(|(i, item)| item.is_interactive().then_some(i))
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
            .filter_map(|(i, item)| item.is_interactive().then_some(i))
            .collect();
        let prev = step_cyclic_candidate(&candidates, Some(self.focus_idx), -1)?;
        self.focus_idx = prev;
        Some(prev)
    }

    /// Activates the focused interactive item, closes the menu, and returns its ID.
    pub fn activate_active(&mut self) -> Option<u64> {
        if !self.open {
            return None;
        }
        let idx = self.active_index()?;
        let id = self.items.get(idx)?.id;
        self.open = false;
        Some(id)
    }

    /// Clamps the popup origin strictly inside `[0..=bounds_w - menu_w] x [0..=bounds_h - menu_h]`.
    #[must_use]
    pub fn clamped_origin(
        &self,
        bounds_w: u32,
        bounds_h: u32,
        menu_w: u32,
        menu_h: u32,
    ) -> (i32, i32) {
        let max_x = i32::try_from(bounds_w.saturating_sub(menu_w)).unwrap_or(i32::MAX);
        let max_y = i32::try_from(bounds_h.saturating_sub(menu_h)).unwrap_or(i32::MAX);
        (self.anchor_x.clamp(0, max_x), self.anchor_y.clamp(0, max_y))
    }
}
