//! Code-level Prangri M3B Batch 4 control models (`38/43` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::controls::{sanitize_scrubbed_bounded, step_cyclic_candidate};

/// Hard upper bound on UTF-8 bytes retained for slider labels.
pub const MAX_SLIDER_LABEL_BYTES: usize = 256;
/// Hard upper bound on UTF-8 bytes retained for slider unit suffixes.
pub const MAX_SLIDER_UNIT_BYTES: usize = 32;
/// Hard upper bound on options retained inside one [`RadioGroupModel`].
pub const MAX_RADIO_OPTIONS: usize = 32;
/// Hard upper bound on UTF-8 bytes retained for radio labels.
pub const MAX_RADIO_LABEL_BYTES: usize = 256;
/// Hard upper bound on UTF-8 bytes retained for pagination labels.
pub const MAX_PAGINATION_LABEL_BYTES: usize = 128;
/// Hard upper bound on total page count inside [`PaginationBarModel`].
pub const MAX_PAGINATION_PAGES: u32 = 1_000_000;

/// Active thumb selector for dual-thumb [`RangeSliderModel`] control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderThumb {
    Low,
    #[default]
    High,
}

/// Bounded single- or dual-thumb integer slider (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeSliderModel {
    widget_id: u64,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    step: i64,
    page_step: i64,
    low: i64,
    high: i64,
    is_range: bool,
    active_thumb: SliderThumb,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl RangeSliderModel {
    /// Creates a single-thumb [`RangeSliderModel`]; normalizes inverted `min > max`.
    #[must_use]
    pub fn single(
        widget_id: u64,
        label: impl Into<String>,
        min: i64,
        max: i64,
        step: i64,
        value: i64,
    ) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let clean_step = step.max(1);
        let clamped = value.clamp(lo, hi);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SLIDER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            step: clean_step,
            page_step: clean_step.saturating_mul(10),
            low: clamped,
            high: clamped,
            is_range: false,
            active_thumb: SliderThumb::High,
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    /// Creates a dual-thumb [`RangeSliderModel`]; normalizes inverted `min > max` and `low > high`.
    #[must_use]
    pub fn range(
        widget_id: u64,
        label: impl Into<String>,
        min: i64,
        max: i64,
        step: i64,
        low: i64,
        high: i64,
    ) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let clean_step = step.max(1);
        let clamped_low = low.clamp(lo, hi);
        let clamped_high = high.clamp(lo, hi);
        let (thumb_lo, thumb_hi) = if clamped_low <= clamped_high {
            (clamped_low, clamped_high)
        } else {
            (clamped_high, clamped_low)
        };
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SLIDER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            step: clean_step,
            page_step: clean_step.saturating_mul(10),
            low: thumb_lo,
            high: thumb_hi,
            is_range: true,
            active_thumb: SliderThumb::Low,
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    #[must_use]
    pub fn with_page_step(mut self, page_step: i64) -> Self {
        self.page_step = page_step.max(self.step);
        self
    }

    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_scrubbed_bounded(&unit.into(), MAX_SLIDER_UNIT_BYTES);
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
    pub fn unit(&self) -> &str {
        &self.unit
    }

    #[must_use]
    pub const fn bounds_range(&self) -> (i64, i64) {
        (self.min, self.max)
    }

    #[must_use]
    pub const fn low(&self) -> i64 {
        self.low
    }

    #[must_use]
    pub const fn high(&self) -> i64 {
        self.high
    }

    #[must_use]
    pub const fn value(&self) -> i64 {
        self.high
    }

    #[must_use]
    pub const fn is_range(&self) -> bool {
        self.is_range
    }

    #[must_use]
    pub const fn active_thumb(&self) -> SliderThumb {
        self.active_thumb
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

    pub fn set_active_thumb(&mut self, thumb: SliderThumb) {
        if self.is_range {
            self.active_thumb = thumb;
        }
    }

    pub fn toggle_active_thumb(&mut self) {
        if self.is_range {
            self.active_thumb = match self.active_thumb {
                SliderThumb::Low => SliderThumb::High,
                SliderThumb::High => SliderThumb::Low,
            };
        }
    }

    pub fn set_value(&mut self, value: i64) {
        if self.is_range {
            self.high = value.clamp(self.low, self.max);
        } else {
            let clamped = value.clamp(self.min, self.max);
            self.low = clamped;
            self.high = clamped;
        }
    }

    pub fn set_range(&mut self, low: i64, high: i64) {
        let lo = low.clamp(self.min, self.max);
        let hi = high.clamp(self.min, self.max);
        if self.is_range {
            if lo <= hi {
                self.low = lo;
                self.high = hi;
            } else {
                self.low = hi;
                self.high = lo;
            }
        } else {
            self.low = hi;
            self.high = hi;
        }
    }

    pub fn step_active(&mut self, delta: i64) -> bool {
        if self.disabled || self.read_only {
            return false;
        }
        if !self.is_range {
            let next = self.high.saturating_add(delta).clamp(self.min, self.max);
            if next == self.high {
                return false;
            }
            self.low = next;
            self.high = next;
            return true;
        }
        match self.active_thumb {
            SliderThumb::Low => {
                let next = self.low.saturating_add(delta).clamp(self.min, self.high);
                if next == self.low {
                    false
                } else {
                    self.low = next;
                    true
                }
            }
            SliderThumb::High => {
                let next = self.high.saturating_add(delta).clamp(self.low, self.max);
                if next == self.high {
                    false
                } else {
                    self.high = next;
                    true
                }
            }
        }
    }

    pub fn step_up(&mut self) -> bool {
        self.step_active(self.step)
    }

    pub fn step_down(&mut self) -> bool {
        self.step_active(self.step.saturating_neg())
    }

    pub fn page_up(&mut self) -> bool {
        self.step_active(self.page_step)
    }

    pub fn page_down(&mut self) -> bool {
        self.step_active(self.page_step.saturating_neg())
    }

    /// Computes normalized thumb position in basis points (`0..=10_000`) safely across `i64` spans.
    #[must_use]
    pub fn thumb_ratio_bps(&self, value: i64) -> u16 {
        let span = i128::from(self.max) - i128::from(self.min);
        if span <= 0 {
            return 0;
        }
        let clamped = value.clamp(self.min, self.max);
        let offset = i128::from(clamped) - i128::from(self.min);
        let bps = (offset * 10_000) / span;
        u16::try_from(bps.clamp(0, 10_000)).unwrap_or(10_000)
    }

    /// Formats the current slider readout with optional unit suffix.
    #[must_use]
    pub fn format_display(&self) -> String {
        if self.is_range {
            if self.unit.is_empty() {
                format!("{}..{}", self.low, self.high)
            } else {
                format!("{}..{} {}", self.low, self.high, self.unit)
            }
        } else if self.unit.is_empty() {
            self.high.to_string()
        } else {
            format!("{} {}", self.high, self.unit)
        }
    }
}

/// Layout orientation for a [`RadioGroupModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// One mutually exclusive choice inside a [`RadioGroupModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioOption {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
}

impl RadioOption {
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_RADIO_LABEL_BYTES),
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Formats a non-color ASCII radio marker matching Prangri's `RadioOption::format_marker`.
    #[must_use]
    pub fn format_marker(&self, selected: bool) -> String {
        let mark = if self.disabled {
            "(-)"
        } else if selected {
            "(o)"
        } else {
            "( )"
        };
        if self.label.is_empty() {
            mark.to_owned()
        } else {
            format!("{mark} {}", self.label)
        }
    }
}

/// Keyboard-roving mutually exclusive radio group model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroupModel {
    widget_id: u64,
    label: String,
    options: Vec<RadioOption>,
    orientation: RadioOrientation,
    selected_index: Option<usize>,
    focus_idx: usize,
    focused: bool,
}

impl RadioGroupModel {
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        mut options: Vec<RadioOption>,
        orientation: RadioOrientation,
    ) -> Self {
        options.truncate(MAX_RADIO_OPTIONS);
        for opt in &mut options {
            opt.label = sanitize_scrubbed_bounded(&opt.label, MAX_RADIO_LABEL_BYTES);
        }
        let focus_idx = options.iter().position(|o| !o.disabled).unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_RADIO_LABEL_BYTES),
            options,
            orientation,
            selected_index: None,
            focus_idx,
            focused: false,
        }
    }

    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.options.get(index).is_some_and(|o| !o.disabled) {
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
    pub fn options(&self) -> &[RadioOption] {
        &self.options
    }

    #[must_use]
    pub const fn orientation(&self) -> RadioOrientation {
        self.orientation
    }

    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        self.options
            .get(self.focus_idx)
            .filter(|o| !o.disabled)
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
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| (!o.disabled).then_some(i))
            .collect();
        let next = step_cyclic_candidate(&candidates, Some(self.focus_idx), 1)?;
        self.focus_idx = next;
        Some(next)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        let candidates: Vec<usize> = self
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| (!o.disabled).then_some(i))
            .collect();
        let prev = step_cyclic_candidate(&candidates, Some(self.focus_idx), -1)?;
        self.focus_idx = prev;
        Some(prev)
    }

    pub fn select_index(&mut self, index: usize) -> bool {
        if self.options.get(index).is_some_and(|o| !o.disabled) {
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

/// Deterministic keyboard-navigable pagination bar model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaginationBarModel {
    widget_id: u64,
    label: String,
    current_page: u32,
    total_pages: u32,
    focused: bool,
}

impl PaginationBarModel {
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        current_page: u32,
        total_pages: u32,
    ) -> Self {
        let total = total_pages.clamp(1, MAX_PAGINATION_PAGES);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_PAGINATION_LABEL_BYTES),
            current_page: current_page.clamp(1, total),
            total_pages: total,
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
    pub const fn current_page(&self) -> u32 {
        self.current_page
    }

    #[must_use]
    pub const fn total_pages(&self) -> u32 {
        self.total_pages
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn set_page(&mut self, page: u32) {
        self.current_page = page.clamp(1, self.total_pages);
    }

    pub fn set_total_pages(&mut self, total_pages: u32) {
        self.total_pages = total_pages.clamp(1, MAX_PAGINATION_PAGES);
        self.current_page = self.current_page.clamp(1, self.total_pages);
    }

    pub fn prev_page(&mut self) -> bool {
        if self.current_page <= 1 {
            return false;
        }
        self.current_page -= 1;
        true
    }

    pub fn next_page(&mut self) -> bool {
        if self.current_page >= self.total_pages {
            return false;
        }
        self.current_page += 1;
        true
    }

    pub fn first_page(&mut self) -> bool {
        if self.current_page == 1 {
            return false;
        }
        self.current_page = 1;
        true
    }

    pub fn last_page(&mut self) -> bool {
        if self.current_page == self.total_pages {
            return false;
        }
        self.current_page = self.total_pages;
        true
    }

    /// Formats a responsive pagination string matching Prangri's `PaginationBar::format_bar`.
    #[must_use]
    pub fn format_bar(&self, max_chars: usize) -> String {
        if max_chars < 28 {
            return format!("[<] {}/{} [>]", self.current_page, self.total_pages);
        }
        let mut parts = Vec::with_capacity(7);
        parts.push("[Prev]".to_owned());
        let start = self.current_page.saturating_sub(1).max(1);
        let end = self.current_page.saturating_add(1).min(self.total_pages);
        if start > 1 {
            parts.push("1".to_owned());
            if start > 2 {
                parts.push("...".to_owned());
            }
        }
        for page in start..=end {
            if page == self.current_page {
                parts.push(format!("[{page}]"));
            } else {
                parts.push(page.to_string());
            }
        }
        if end < self.total_pages {
            if end.saturating_add(1) < self.total_pages {
                parts.push("...".to_owned());
            }
            parts.push(self.total_pages.to_string());
        }
        parts.push("[Next]".to_owned());
        parts.join(" ")
    }
}
