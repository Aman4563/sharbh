//! Code-level Prangri M3B Batch 12 control models (`78/78` full catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::catalog_batch11::validate_safe_href;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on metric cards retained inside one [`RadialGaugeStripModel`].
pub const MAX_GAUGE_METRICS: usize = 8;

/// Hard upper bound on UTF-8 bytes retained for gauge text fields.
pub const MAX_GAUGE_TEXT_BYTES: usize = 64;

/// Hard upper bound on cards retained inside one [`BentoGridModel`].
pub const MAX_BENTO_CARDS: usize = 12;

/// Hard upper bound on UTF-8 bytes retained for bento text fields.
pub const MAX_BENTO_TEXT_BYTES: usize = 160;

const fn normalize_span(span: u8) -> u8 {
    match span {
        4 => 4,
        8 => 8,
        12 => 12,
        _ => 6,
    }
}

/// Shared non-color semantic tone for website component widgets (`M3B` Batch 12).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GaugeTone {
    #[default]
    Ok,
    Info,
    Warn,
    Danger,
    Accent,
}

impl GaugeTone {
    /// Returns the non-color ASCII tag for this semantic tone.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Ok => "[OK]",
            Self::Info => "[INFO]",
            Self::Warn => "[WRN]",
            Self::Danger => "[CRIT]",
            Self::Accent => "[ACC]",
        }
    }
}

/// Single metric card inside [`RadialGaugeStripModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaugeMetric {
    pub id: u64,
    pub value: String,
    pub label: String,
    pub status: String,
    pub pct: u8,
    pub tone: GaugeTone,
}

impl GaugeMetric {
    /// Creates a sanitized [`GaugeMetric`] clamping `pct` to `0..=100`.
    #[must_use]
    pub fn new(
        id: u64,
        value: impl Into<String>,
        label: impl Into<String>,
        status: impl Into<String>,
        pct: u8,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            value: sanitize_scrubbed_bounded(&value.into(), MAX_GAUGE_TEXT_BYTES),
            label: sanitize_scrubbed_bounded(&label.into(), MAX_GAUGE_TEXT_BYTES),
            status: sanitize_scrubbed_bounded(&status.into(), MAX_GAUGE_TEXT_BYTES),
            pct: pct.min(100),
            tone,
        }
    }
}

/// Horizontal strip of percentage-bar metric gauges (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadialGaugeStripModel {
    widget_id: u64,
    label: String,
    metrics: Vec<GaugeMetric>,
}

impl RadialGaugeStripModel {
    /// Creates a [`RadialGaugeStripModel`] capped at `MAX_GAUGE_METRICS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut metrics: Vec<GaugeMetric>) -> Self {
        metrics.truncate(MAX_GAUGE_METRICS);
        for m in &mut metrics {
            m.value = sanitize_scrubbed_bounded(&m.value, MAX_GAUGE_TEXT_BYTES);
            m.label = sanitize_scrubbed_bounded(&m.label, MAX_GAUGE_TEXT_BYTES);
            m.status = sanitize_scrubbed_bounded(&m.status, MAX_GAUGE_TEXT_BYTES);
            m.pct = m.pct.min(100);
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_GAUGE_TEXT_BYTES),
            metrics,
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

    /// Borrows retained metrics.
    #[must_use]
    pub fn metrics(&self) -> &[GaugeMetric] {
        &self.metrics
    }
}

/// Single card inside [`BentoGridModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BentoCard {
    pub id: u64,
    pub span: u8,
    pub eyebrow: String,
    pub title: String,
    pub body: String,
    pub foot: Option<String>,
    pub href: Option<String>,
    pub tone: GaugeTone,
}

impl BentoCard {
    /// Creates a sanitized [`BentoCard`] with normalized 12-column span.
    #[must_use]
    pub fn new(
        id: u64,
        span: u8,
        eyebrow: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            span: normalize_span(span),
            eyebrow: sanitize_scrubbed_bounded(&eyebrow.into(), MAX_BENTO_TEXT_BYTES),
            title: sanitize_scrubbed_bounded(&title.into(), MAX_BENTO_TEXT_BYTES),
            body: sanitize_scrubbed_bounded(&body.into(), MAX_BENTO_TEXT_BYTES),
            foot: None,
            href: None,
            tone,
        }
    }

    /// Attaches a sanitized footer line.
    #[must_use]
    pub fn with_foot(mut self, foot: impl Into<String>) -> Self {
        self.foot = Some(sanitize_scrubbed_bounded(
            &foot.into(),
            MAX_BENTO_TEXT_BYTES,
        ));
        self
    }

    /// Attaches a scheme-validated navigation target.
    #[must_use]
    pub fn with_href(mut self, href: impl AsRef<str>) -> Self {
        self.href = validate_safe_href(href.as_ref());
        self
    }
}

/// Keyboard-navigable 12-column spotlight card grid (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BentoGridModel {
    widget_id: u64,
    label: String,
    cards: Vec<BentoCard>,
    active: usize,
    focused: bool,
}

impl BentoGridModel {
    /// Creates a [`BentoGridModel`] capped at `MAX_BENTO_CARDS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut cards: Vec<BentoCard>) -> Self {
        cards.truncate(MAX_BENTO_CARDS);
        for c in &mut cards {
            c.span = normalize_span(c.span);
            c.eyebrow = sanitize_scrubbed_bounded(&c.eyebrow, MAX_BENTO_TEXT_BYTES);
            c.title = sanitize_scrubbed_bounded(&c.title, MAX_BENTO_TEXT_BYTES);
            c.body = sanitize_scrubbed_bounded(&c.body, MAX_BENTO_TEXT_BYTES);
            c.foot = c
                .foot
                .as_deref()
                .map(|f| sanitize_scrubbed_bounded(f, MAX_BENTO_TEXT_BYTES));
            c.href = c.href.as_deref().and_then(validate_safe_href);
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_BENTO_TEXT_BYTES),
            cards,
            active: 0,
            focused: false,
        }
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Moves the active card cursor by `delta`, clamped to retained cards.
    pub fn move_active(&mut self, delta: isize) -> bool {
        if self.cards.is_empty() || delta == 0 {
            return false;
        }
        let max_idx = (self.cards.len() - 1) as isize;
        let next = (self.active as isize)
            .saturating_add(delta)
            .clamp(0, max_idx) as usize;
        if next == self.active {
            return false;
        }
        self.active = next;
        true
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

    /// Borrows retained cards.
    #[must_use]
    pub fn cards(&self) -> &[BentoCard] {
        &self.cards
    }

    /// Returns the active card index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Reports whether the grid holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}
