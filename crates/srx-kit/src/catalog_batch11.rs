//! Code-level Prangri M3B Batch 11 control models (`73/73` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::components::{is_unsafe_ui_char, strip_unsafe_ui_chars};
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on UTF-8 bytes retained for copy-chip labels.
pub const MAX_COPY_LABEL_BYTES: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for copy-chip values.
pub const MAX_COPY_VALUE_BYTES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for dual-slider labels.
pub const MAX_DUAL_SLIDER_LABEL_BYTES: usize = 96;

/// Hard upper bound on UTF-8 bytes retained for dual-slider units.
pub const MAX_DUAL_SLIDER_UNIT_BYTES: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for link labels.
pub const MAX_LINK_LABEL_BYTES: usize = 96;

/// Hard upper bound on UTF-8 bytes retained for link targets.
pub const MAX_LINK_HREF_BYTES: usize = 256;

fn strip_bounded(raw: &str, max_bytes: usize) -> String {
    if max_bytes == 0 {
        return String::new();
    }
    let bounded = crate::controls::truncate_utf8_prefix(raw, max_bytes.saturating_mul(4).max(512));
    let mut cleaned = strip_unsafe_ui_chars(bounded);
    if cleaned.len() > max_bytes {
        let end = crate::controls::truncate_utf8_prefix(&cleaned, max_bytes).len();
        cleaned.truncate(end);
    }
    cleaned
}

/// Validates that `raw` uses only safe allow-listed navigation targets.
#[must_use]
pub fn validate_safe_href(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.len() > MAX_LINK_HREF_BYTES {
        return None;
    }
    if raw
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || is_unsafe_ui_char(c))
    {
        return None;
    }
    if raw.starts_with("//") || raw.starts_with("/\\") {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    let has_safe_http_host = if lower.starts_with("https://") {
        let rest = &raw[8..];
        !rest.is_empty()
            && !rest.starts_with('/')
            && !rest.starts_with('\\')
            && !rest.starts_with('?')
            && !rest.starts_with('#')
    } else if lower.starts_with("http://") {
        let rest = &raw[7..];
        !rest.is_empty()
            && !rest.starts_with('/')
            && !rest.starts_with('\\')
            && !rest.starts_with('?')
            && !rest.starts_with('#')
    } else {
        false
    };
    let allowed = has_safe_http_host || raw.starts_with('/') || raw.starts_with('#');
    if allowed { Some(raw.to_owned()) } else { None }
}

/// Monospace copyable token or command chip with optional masking (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyableCodeChipModel {
    widget_id: u64,
    label: String,
    raw_value: String,
    masked: bool,
    revealed: bool,
    copied: bool,
    disabled: bool,
    focused: bool,
}

impl CopyableCodeChipModel {
    /// Creates a [`CopyableCodeChipModel`] stripping unsafe UI chars without redacting clipboard payload.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_COPY_LABEL_BYTES),
            raw_value: strip_bounded(&value.into(), MAX_COPY_VALUE_BYTES),
            masked: false,
            revealed: false,
            copied: false,
            disabled: false,
            focused: false,
        }
    }

    /// Masks the displayed value when `true`.
    #[must_use]
    pub const fn with_masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Disables copy and reveal actions when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Toggles visual reveal state when masking is enabled and not disabled.
    pub fn toggle_reveal(&mut self) {
        if self.masked && !self.disabled {
            self.revealed = !self.revealed;
        }
    }

    /// Marks the chip copied unless disabled, returning `true` when accepted.
    pub const fn mark_copied(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.copied = true;
        true
    }

    /// Clears the `[COPIED]` confirmation state.
    pub const fn reset_copied(&mut self) {
        self.copied = false;
    }

    /// Returns the visual string shown inside the chip.
    #[must_use]
    pub fn display_value(&self) -> String {
        if self.masked && !self.revealed {
            "********".to_owned()
        } else {
            self.raw_value.clone()
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the raw value for host clipboard dispatch.
    #[must_use]
    pub fn raw_value(&self) -> &str {
        &self.raw_value
    }

    /// Reports whether masking is enabled.
    #[must_use]
    pub const fn is_masked(&self) -> bool {
        self.masked
    }

    /// Reports whether a masked value is currently revealed.
    #[must_use]
    pub const fn is_revealed(&self) -> bool {
        self.revealed
    }

    /// Reports whether the chip holds the `[COPIED]` confirmation flag.
    #[must_use]
    pub const fn is_copied(&self) -> bool {
        self.copied
    }

    /// Reports whether actions are disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the chip holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// Active endpoint thumb inside [`DualRangeSliderModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RangeThumb {
    #[default]
    Low,
    High,
}

/// Keyboard-driven dual-thumb signed integer interval slider (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualRangeSliderModel {
    widget_id: u64,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    low: i64,
    high: i64,
    step: u64,
    active_thumb: RangeThumb,
    disabled: bool,
    focused: bool,
}

impl DualRangeSliderModel {
    /// Creates a [`DualRangeSliderModel`] normalizing `min <= max` and `low <= high`.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        min: i64,
        max: i64,
        low: i64,
        high: i64,
        step: u64,
    ) -> Self {
        let lo_bound = min.min(max);
        let hi_bound = min.max(max);
        let clamped_low = low.clamp(lo_bound, hi_bound);
        let clamped_high = high.clamp(lo_bound, hi_bound);
        let (norm_low, norm_high) = if clamped_low <= clamped_high {
            (clamped_low, clamped_high)
        } else {
            (clamped_high, clamped_low)
        };
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_DUAL_SLIDER_LABEL_BYTES),
            unit: String::new(),
            min: lo_bound,
            max: hi_bound,
            low: norm_low,
            high: norm_high,
            step: step.max(1),
            active_thumb: RangeThumb::Low,
            disabled: false,
            focused: false,
        }
    }

    /// Attaches a sanitized unit suffix such as `"ms"` or `"Lc"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_scrubbed_bounded(&unit.into(), MAX_DUAL_SLIDER_UNIT_BYTES);
        self
    }

    /// Disables keyboard interaction when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Selects the active thumb.
    pub const fn set_active_thumb(&mut self, thumb: RangeThumb) {
        self.active_thumb = thumb;
    }

    /// Replaces the selected interval clamped and normalized to `min..=max`.
    pub fn set_range(&mut self, low: i64, high: i64) {
        let clamped_low = low.clamp(self.min, self.max);
        let clamped_high = high.clamp(self.min, self.max);
        if clamped_low <= clamped_high {
            self.low = clamped_low;
            self.high = clamped_high;
        } else {
            self.low = clamped_high;
            self.high = clamped_low;
        }
    }

    /// Steps the active thumb by `step` without crossing the opposite thumb.
    pub fn step_active(&mut self, forward: bool) -> bool {
        if self.disabled {
            return false;
        }
        match self.active_thumb {
            RangeThumb::Low => {
                let next = if forward {
                    self.low.saturating_add_unsigned(self.step)
                } else {
                    self.low.saturating_sub_unsigned(self.step)
                }
                .clamp(self.min, self.high);
                let changed = next != self.low;
                self.low = next;
                changed
            }
            RangeThumb::High => {
                let next = if forward {
                    self.high.saturating_add_unsigned(self.step)
                } else {
                    self.high.saturating_sub_unsigned(self.step)
                }
                .clamp(self.low, self.max);
                let changed = next != self.high;
                self.high = next;
                changed
            }
        }
    }

    const fn ratio_bps_for(&self, val: i64) -> u16 {
        let span = self.max.abs_diff(self.min);
        if span == 0 {
            return 0;
        }
        let dist = val.abs_diff(self.min);
        let bps = (dist as u128 * 10_000) / (span as u128);
        if bps > 10_000 { 10_000 } else { bps as u16 }
    }

    /// Returns the normalized lower thumb position in basis points (`0..=10_000`).
    #[must_use]
    pub const fn low_ratio_bps(&self) -> u16 {
        self.ratio_bps_for(self.low)
    }

    /// Returns the normalized upper thumb position in basis points (`0..=10_000`).
    #[must_use]
    pub const fn high_ratio_bps(&self) -> u16 {
        self.ratio_bps_for(self.high)
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the sanitized unit suffix.
    #[must_use]
    pub fn unit(&self) -> &str {
        &self.unit
    }

    /// Returns the minimum bound.
    #[must_use]
    pub const fn min(&self) -> i64 {
        self.min
    }

    /// Returns the maximum bound.
    #[must_use]
    pub const fn max(&self) -> i64 {
        self.max
    }

    /// Returns the lower selected bound.
    #[must_use]
    pub const fn low(&self) -> i64 {
        self.low
    }

    /// Returns the upper selected bound.
    #[must_use]
    pub const fn high(&self) -> i64 {
        self.high
    }

    /// Returns the active thumb.
    #[must_use]
    pub const fn active_thumb(&self) -> RangeThumb {
        self.active_thumb
    }

    /// Reports whether edits are disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the control holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// Non-color link target classification for [`LinkButtonModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinkTargetKind {
    #[default]
    Internal,
    External,
    Docs,
}

impl LinkTargetKind {
    /// Returns the non-color ASCII tag for this link target kind.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Internal => "[#]",
            Self::External => "[->]",
            Self::Docs => "[DOC]",
        }
    }
}

/// Underlined link model that rejects unsafe URL schemes fail-closed (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkButtonModel {
    widget_id: u64,
    label: String,
    href: Option<String>,
    kind: LinkTargetKind,
    visited: bool,
    disabled: bool,
    focused: bool,
}

impl LinkButtonModel {
    /// Creates a [`LinkButtonModel`]; invalid `href` values are discarded and disable activation.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        href: impl AsRef<str>,
        kind: LinkTargetKind,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_LINK_LABEL_BYTES),
            href: validate_safe_href(href.as_ref()),
            kind,
            visited: false,
            disabled: false,
            focused: false,
        }
    }

    /// Disables activation when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Activates the link when enabled and valid, returning its validated `href`.
    pub fn activate(&mut self) -> Option<&str> {
        if self.is_disabled() {
            return None;
        }
        self.visited = true;
        self.href.as_deref()
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the validated `href`, or `None` when rejected.
    #[must_use]
    pub fn href(&self) -> Option<&str> {
        self.href.as_deref()
    }

    /// Returns the target kind.
    #[must_use]
    pub const fn kind(&self) -> LinkTargetKind {
        self.kind
    }

    /// Reports whether the target passed [`validate_safe_href`].
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.href.is_some()
    }

    /// Reports whether this link has been activated.
    #[must_use]
    pub const fn is_visited(&self) -> bool {
        self.visited
    }

    /// Reports whether activation is blocked (explicitly disabled or invalid href).
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled || self.href.is_none()
    }

    /// Reports whether the link holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}
