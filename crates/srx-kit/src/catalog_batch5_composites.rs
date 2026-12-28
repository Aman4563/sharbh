//! Code-level Prangri M3B Batch 5 composite models (`43`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use std::collections::VecDeque;

use crate::composites::ToastSeverity;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on UTF-8 bytes retained for tooltip title/body text.
pub const MAX_TOOLTIP_BYTES: usize = 512;
/// Hard upper bound on UTF-8 bytes retained for KPI text fields.
pub const MAX_STAT_TEXT_BYTES: usize = 128;
/// Hard upper bound on sparkline samples retained inside one [`KpiStatCardModel`].
pub const MAX_STAT_SAMPLES: usize = 24;

/// Anchored non-blocking Band-1 tooltip popover model (`0` Band 2 ops; suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooltipPopoverModel {
    widget_id: u64,
    title: String,
    body: String,
    anchor_x: i32,
    anchor_y: i32,
    open: bool,
    focused: bool,
}

impl TooltipPopoverModel {
    #[must_use]
    pub fn new(
        widget_id: u64,
        title: impl Into<String>,
        body: impl Into<String>,
        anchor_x: i32,
        anchor_y: i32,
        open: bool,
    ) -> Self {
        Self {
            widget_id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_TOOLTIP_BYTES),
            body: sanitize_scrubbed_bounded(&body.into(), MAX_TOOLTIP_BYTES),
            anchor_x,
            anchor_y,
            open,
            focused: false,
        }
    }

    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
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

    pub fn set_anchor(&mut self, x: i32, y: i32) {
        self.anchor_x = x;
        self.anchor_y = y;
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Clamps popover origin strictly inside `[0..=bounds_w - pop_w] x [0..=bounds_h - pop_h]`.
    #[must_use]
    pub fn clamped_origin(
        &self,
        bounds_w: u32,
        bounds_h: u32,
        pop_w: u32,
        pop_h: u32,
    ) -> (i32, i32) {
        let max_x = i32::try_from(bounds_w.saturating_sub(pop_w)).unwrap_or(i32::MAX);
        let max_y = i32::try_from(bounds_h.saturating_sub(pop_h)).unwrap_or(i32::MAX);
        (self.anchor_x.clamp(0, max_x), self.anchor_y.clamp(0, max_y))
    }
}

/// Compact KPI stat card model with signed trend delta and ring-bounded sparkline (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KpiStatCardModel {
    widget_id: u64,
    title: String,
    value: String,
    unit: String,
    severity: ToastSeverity,
    delta_bps: i32,
    samples: VecDeque<u16>,
    focused: bool,
}

impl KpiStatCardModel {
    #[must_use]
    pub fn new(
        widget_id: u64,
        title: impl Into<String>,
        value: impl Into<String>,
        severity: ToastSeverity,
    ) -> Self {
        Self {
            widget_id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_STAT_TEXT_BYTES),
            value: sanitize_scrubbed_bounded(&value.into(), MAX_STAT_TEXT_BYTES),
            unit: String::new(),
            severity,
            delta_bps: 0,
            samples: VecDeque::new(),
            focused: false,
        }
    }

    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_scrubbed_bounded(&unit.into(), MAX_STAT_TEXT_BYTES);
        self
    }

    /// Sets trend delta in basis points (`100` bps = `1.0%`), clamped to `-100_000..=100_000`.
    #[must_use]
    pub fn with_delta_bps(mut self, delta_bps: i32) -> Self {
        self.delta_bps = delta_bps.clamp(-100_000, 100_000);
        self
    }

    /// Appends a clamped sparkline sample (`0..=10_000`), evicting oldest when full.
    pub fn push_sample(&mut self, sample_bps: u16) {
        if self.samples.len() >= MAX_STAT_SAMPLES {
            let _ = self.samples.pop_front();
        }
        self.samples.push_back(sample_bps.min(10_000));
    }

    #[must_use]
    pub const fn widget_id(&self) -> u64 {
        self.widget_id
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    #[must_use]
    pub fn unit(&self) -> &str {
        &self.unit
    }

    #[must_use]
    pub const fn severity(&self) -> ToastSeverity {
        self.severity
    }

    #[must_use]
    pub const fn delta_bps(&self) -> i32 {
        self.delta_bps
    }

    #[must_use]
    pub fn samples(&self) -> &VecDeque<u16> {
        &self.samples
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Formats the signed trend delta matching Prangri's `KpiStatCard::format_delta`.
    #[must_use]
    pub fn format_delta(&self) -> String {
        let abs = self.delta_bps.unsigned_abs();
        let whole = abs / 100;
        let frac = (abs % 100) / 10;
        if self.delta_bps > 0 {
            format!("[+{whole}.{frac}%]")
        } else if self.delta_bps < 0 {
            format!("[-{whole}.{frac}%]")
        } else {
            "[ 0.0%]".to_owned()
        }
    }

    /// Formats a single-line summary string matching Prangri's `KpiStatCard::format_summary`.
    #[must_use]
    pub fn format_summary(&self) -> String {
        format!(
            "{}: {}{} {}",
            self.title,
            self.value,
            self.unit,
            self.format_delta()
        )
    }
}
