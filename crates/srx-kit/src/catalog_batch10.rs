//! Code-level Prangri M3B Batch 10 control models (`68/68` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on body lines retained inside one [`CollapsibleSectionModel`].
pub const MAX_COLLAPSIBLE_LINES: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for collapsible summary or body lines.
pub const MAX_COLLAPSIBLE_TEXT_BYTES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for [`MeterGaugeModel`] labels.
pub const MAX_METER_LABEL_BYTES: usize = 128;

/// Hard upper bound on UTF-8 bytes retained for [`MeterGaugeModel`] unit suffixes.
pub const MAX_METER_UNIT_BYTES: usize = 16;

/// Hard upper bound on tags retained inside one [`TagInputModel`].
pub const MAX_TAG_ITEMS: usize = 24;

/// Hard upper bound on UTF-8 bytes retained for one tag or live draft.
pub const MAX_TAG_BYTES: usize = 48;

/// Hard upper bound on UTF-8 bytes retained for [`TagInputModel`] labels.
pub const MAX_TAG_LABEL_BYTES: usize = 128;

const fn clamp_i64(value: i64, lo: i64, hi: i64) -> i64 {
    if value < lo {
        lo
    } else if value > hi {
        hi
    } else {
        value
    }
}

/// Single-section expandable disclosure model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollapsibleSectionModel {
    widget_id: u64,
    summary: String,
    lines: Vec<String>,
    expanded: bool,
    disabled: bool,
    focused: bool,
}

impl CollapsibleSectionModel {
    /// Creates a [`CollapsibleSectionModel`] capped at `MAX_COLLAPSIBLE_LINES`.
    #[must_use]
    pub fn new(
        widget_id: u64,
        summary: impl Into<String>,
        lines: Vec<String>,
        expanded: bool,
    ) -> Self {
        let clean_lines = lines
            .into_iter()
            .take(MAX_COLLAPSIBLE_LINES)
            .map(|l| sanitize_scrubbed_bounded(&l, MAX_COLLAPSIBLE_TEXT_BYTES))
            .collect();
        Self {
            widget_id,
            summary: sanitize_scrubbed_bounded(&summary.into(), MAX_COLLAPSIBLE_TEXT_BYTES),
            lines: clean_lines,
            expanded,
            disabled: false,
            focused: false,
        }
    }

    /// Disables toggling when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Sets expanded state explicitly.
    pub const fn set_expanded(&mut self, expanded: bool) {
        self.expanded = expanded;
    }

    /// Toggles expanded state unless disabled, returning `true` when state changed.
    pub const fn toggle(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.expanded = !self.expanded;
        true
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    /// Borrows the sanitized summary heading.
    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }

    /// Borrows retained body lines.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Reports whether body lines are expanded.
    #[must_use]
    pub const fn is_expanded(&self) -> bool {
        self.expanded
    }

    /// Reports whether toggling is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the section holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// Non-color threshold zone for [`MeterGaugeModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GaugeZone {
    #[default]
    Optimum,
    Suboptimal,
    Critical,
}

impl GaugeZone {
    /// Returns the non-color ASCII tag for this zone.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Optimum => "[OK]",
            Self::Suboptimal => "[WRN]",
            Self::Critical => "[CRIT]",
        }
    }
}

/// Read-only signed integer gauge with HTML `<meter>` threshold semantics (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeterGaugeModel {
    widget_id: u64,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    value: i64,
    low: Option<i64>,
    high: Option<i64>,
    optimum: Option<i64>,
}

impl MeterGaugeModel {
    /// Creates a [`MeterGaugeModel`] normalizing `min <= max` and clamping `value`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, min: i64, max: i64, value: i64) -> Self {
        let lo = min.min(max);
        let hi = min.max(max);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_METER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            value: value.clamp(lo, hi),
            low: None,
            high: None,
            optimum: None,
        }
    }

    /// Attaches a sanitized unit suffix such as `"%"` or `"C"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_scrubbed_bounded(&unit.into(), MAX_METER_UNIT_BYTES);
        self
    }

    /// Configures `low`, `high`, and `optimum` threshold bands clamped into `[min, max]` (`18ea7fb`).
    #[must_use]
    pub const fn with_thresholds(mut self, low: i64, high: i64, optimum: i64) -> Self {
        let clamped_low = clamp_i64(low, self.min, self.max);
        let clamped_high = clamp_i64(high, self.min, self.max);
        self.low = Some(if clamped_low <= clamped_high {
            clamped_low
        } else {
            clamped_high
        });
        self.high = Some(if clamped_low <= clamped_high {
            clamped_high
        } else {
            clamped_low
        });
        self.optimum = Some(clamp_i64(optimum, self.min, self.max));
        self
    }

    /// Updates the current value clamped to `min..=max`.
    pub fn set_value(&mut self, value: i64) {
        self.value = value.clamp(self.min, self.max);
    }

    /// Returns the normalized fill ratio in basis points (`0..=10_000`) without overflow.
    #[must_use]
    pub const fn ratio_bps(&self) -> u16 {
        let span = self.max.abs_diff(self.min);
        if span == 0 {
            return 0;
        }
        let dist = self.value.abs_diff(self.min);
        let bps = (dist as u128 * 10_000) / (span as u128);
        if bps > 10_000 { 10_000 } else { bps as u16 }
    }

    /// Classifies the current value into a [`GaugeZone`].
    #[must_use]
    pub const fn zone(&self) -> GaugeZone {
        match (self.low, self.high, self.optimum) {
            (Some(lo), Some(hi), Some(opt)) => {
                if opt < lo {
                    if self.value <= lo {
                        GaugeZone::Optimum
                    } else if self.value <= hi {
                        GaugeZone::Suboptimal
                    } else {
                        GaugeZone::Critical
                    }
                } else if opt > hi {
                    if self.value >= hi {
                        GaugeZone::Optimum
                    } else if self.value >= lo {
                        GaugeZone::Suboptimal
                    } else {
                        GaugeZone::Critical
                    }
                } else if self.value >= lo && self.value <= hi {
                    GaugeZone::Optimum
                } else {
                    GaugeZone::Suboptimal
                }
            }
            _ => GaugeZone::Optimum,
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

    /// Returns the clamped value.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.value
    }

    /// Returns the clamped low threshold if configured.
    #[must_use]
    pub const fn low(&self) -> Option<i64> {
        self.low
    }

    /// Returns the clamped high threshold if configured.
    #[must_use]
    pub const fn high(&self) -> Option<i64> {
        self.high
    }

    /// Returns the clamped optimum threshold if configured.
    #[must_use]
    pub const fn optimum(&self) -> Option<i64> {
        self.optimum
    }
}

/// Interactive chip/tag token entry model with scrubbed live draft (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagInputModel {
    widget_id: u64,
    label: String,
    tags: Vec<String>,
    draft: String,
    disabled: bool,
    focused: bool,
}

impl TagInputModel {
    /// Creates a [`TagInputModel`] with sanitized, deduplicated initial tags.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, initial_tags: Vec<String>) -> Self {
        let mut input = Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TAG_LABEL_BYTES),
            tags: Vec::new(),
            draft: String::new(),
            disabled: false,
            focused: false,
        };
        for tag in initial_tags {
            let _ = input.try_push_tag(&tag);
        }
        input
    }

    /// Disables edits and tag removal when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Updates the uncommitted draft, scrubbing ANSI/controls/Bidi and bounding length (`18ea7fb`).
    pub fn set_draft(&mut self, raw: &str) {
        if self.disabled {
            return;
        }
        self.draft = sanitize_scrubbed_bounded(raw, MAX_TAG_BYTES);
    }

    /// Commits the current draft via [`Self::try_push_tag`] and clears it.
    pub fn commit_draft(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        let candidate = std::mem::take(&mut self.draft);
        self.try_push_tag(&candidate)
    }

    /// Attempts to sanitize, deduplicate (case-insensitive), and append `raw` as a tag.
    pub fn try_push_tag(&mut self, raw: &str) -> bool {
        if self.tags.len() >= MAX_TAG_ITEMS {
            return false;
        }
        let cleaned = sanitize_scrubbed_bounded(raw, MAX_TAG_BYTES);
        let trimmed = cleaned.trim();
        if trimmed.is_empty() {
            return false;
        }
        let lower = trimmed.to_ascii_lowercase();
        if self
            .tags
            .iter()
            .any(|existing| existing.to_ascii_lowercase() == lower)
        {
            return false;
        }
        self.tags.push(trimmed.to_owned());
        true
    }

    /// Removes the last committed tag unless disabled, returning `true` if one existed.
    pub fn remove_last(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.tags.pop().is_some()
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

    /// Borrows committed tags.
    #[must_use]
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Borrows the scrubbed live draft string.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Reports whether editing is disabled.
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
