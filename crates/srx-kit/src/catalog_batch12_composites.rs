//! Code-level Prangri M3B Batch 12 composite models (`78/78` full catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::catalog_batch11::validate_safe_href;
use crate::catalog_batch12::GaugeTone;
use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on rows retained inside one [`ComparisonMatrixModel`].
pub const MAX_COMPARE_ROWS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for comparison text fields.
pub const MAX_COMPARE_TEXT_BYTES: usize = 96;

/// Hard upper bound on badges retained inside one [`IslandCtaCardModel`].
pub const MAX_CTA_BADGES: usize = 6;

/// Hard upper bound on UTF-8 bytes retained for CTA text fields.
pub const MAX_CTA_TEXT_BYTES: usize = 200;

/// Hard upper bound on stages retained inside one [`PipelineFlowDiagramModel`].
pub const MAX_PIPELINE_STAGES: usize = 6;

/// Hard upper bound on UTF-8 bytes retained for stage text fields.
pub const MAX_STAGE_TEXT_BYTES: usize = 64;

/// Active view mode inside [`ComparisonMatrixModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComparisonMode {
    #[default]
    Split,
    Baseline,
    Native,
}

/// Single comparison metric row inside [`ComparisonMatrixModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonRow {
    pub id: u64,
    pub metric: String,
    pub baseline_label: String,
    pub baseline_pct: u8,
    pub native_label: String,
    pub native_pct: u8,
    pub delta: String,
    pub tone: GaugeTone,
}

impl ComparisonRow {
    /// Creates a sanitized [`ComparisonRow`] clamping percentages to `0..=100`.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: u64,
        metric: impl Into<String>,
        baseline_label: impl Into<String>,
        baseline_pct: u8,
        native_label: impl Into<String>,
        native_pct: u8,
        delta: impl Into<String>,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            metric: sanitize_scrubbed_bounded(&metric.into(), MAX_COMPARE_TEXT_BYTES),
            baseline_label: sanitize_scrubbed_bounded(
                &baseline_label.into(),
                MAX_COMPARE_TEXT_BYTES,
            ),
            baseline_pct: baseline_pct.min(100),
            native_label: sanitize_scrubbed_bounded(&native_label.into(), MAX_COMPARE_TEXT_BYTES),
            native_pct: native_pct.min(100),
            delta: sanitize_scrubbed_bounded(&delta.into(), MAX_COMPARE_TEXT_BYTES),
            tone,
        }
    }
}

/// Interactive three-way comparison matrix (`Split` / `Baseline` / `Native`, `0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonMatrixModel {
    widget_id: u64,
    label: String,
    baseline_name: String,
    native_name: String,
    rows: Vec<ComparisonRow>,
    mode: ComparisonMode,
    evidence_summary: Option<String>,
    evidence_body: Option<String>,
    evidence_open: bool,
    focused: bool,
}

impl ComparisonMatrixModel {
    /// Creates a [`ComparisonMatrixModel`] capped at `MAX_COMPARE_ROWS`.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        baseline_name: impl Into<String>,
        native_name: impl Into<String>,
        mut rows: Vec<ComparisonRow>,
    ) -> Self {
        rows.truncate(MAX_COMPARE_ROWS);
        for row in &mut rows {
            row.metric = sanitize_scrubbed_bounded(&row.metric, MAX_COMPARE_TEXT_BYTES);
            row.baseline_label =
                sanitize_scrubbed_bounded(&row.baseline_label, MAX_COMPARE_TEXT_BYTES);
            row.baseline_pct = row.baseline_pct.min(100);
            row.native_label = sanitize_scrubbed_bounded(&row.native_label, MAX_COMPARE_TEXT_BYTES);
            row.native_pct = row.native_pct.min(100);
            row.delta = sanitize_scrubbed_bounded(&row.delta, MAX_COMPARE_TEXT_BYTES);
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_COMPARE_TEXT_BYTES),
            baseline_name: sanitize_scrubbed_bounded(&baseline_name.into(), MAX_COMPARE_TEXT_BYTES),
            native_name: sanitize_scrubbed_bounded(&native_name.into(), MAX_COMPARE_TEXT_BYTES),
            rows,
            mode: ComparisonMode::Split,
            evidence_summary: None,
            evidence_body: None,
            evidence_open: false,
            focused: false,
        }
    }

    /// Attaches optional expandable evidence copy.
    #[must_use]
    pub fn with_evidence(mut self, summary: impl Into<String>, body: impl Into<String>) -> Self {
        self.evidence_summary = Some(sanitize_scrubbed_bounded(
            &summary.into(),
            MAX_COMPARE_TEXT_BYTES,
        ));
        self.evidence_body = Some(sanitize_scrubbed_bounded(
            &body.into(),
            MAX_COMPARE_TEXT_BYTES,
        ));
        self
    }

    /// Updates the active view mode.
    pub const fn set_mode(&mut self, mode: ComparisonMode) {
        self.mode = mode;
    }

    /// Toggles the optional evidence disclosure panel.
    pub const fn toggle_evidence(&mut self) -> bool {
        if self.evidence_summary.is_none() {
            return false;
        }
        self.evidence_open = !self.evidence_open;
        true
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

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the baseline column heading.
    #[must_use]
    pub fn baseline_name(&self) -> &str {
        &self.baseline_name
    }

    /// Borrows the native column heading.
    #[must_use]
    pub fn native_name(&self) -> &str {
        &self.native_name
    }

    /// Borrows retained comparison rows.
    #[must_use]
    pub fn rows(&self) -> &[ComparisonRow] {
        &self.rows
    }

    /// Returns the active comparison mode.
    #[must_use]
    pub const fn mode(&self) -> ComparisonMode {
        self.mode
    }

    /// Borrows the optional evidence summary.
    #[must_use]
    pub fn evidence_summary(&self) -> Option<&str> {
        self.evidence_summary.as_deref()
    }

    /// Borrows the optional evidence body.
    #[must_use]
    pub fn evidence_body(&self) -> Option<&str> {
        self.evidence_body.as_deref()
    }

    /// Reports whether evidence copy is expanded.
    #[must_use]
    pub const fn is_evidence_open(&self) -> bool {
        self.evidence_open
    }

    /// Reports whether the matrix holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// Compact pill badge displayed inside [`IslandCtaCardModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaBadge {
    pub label: String,
    pub tone: GaugeTone,
}

impl CtaBadge {
    /// Creates a sanitized [`CtaBadge`].
    #[must_use]
    pub fn new(label: impl Into<String>, tone: GaugeTone) -> Self {
        Self {
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CTA_TEXT_BYTES),
            tone,
        }
    }
}

/// Framed call-to-action card with scheme-validated launch targets (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IslandCtaCardModel {
    widget_id: u64,
    eyebrow: String,
    title: String,
    body: String,
    primary_label: String,
    primary_href: Option<String>,
    secondary_label: Option<String>,
    secondary_href: Option<String>,
    badges: Vec<CtaBadge>,
    active_action: usize,
    focused: bool,
}

impl IslandCtaCardModel {
    /// Creates an [`IslandCtaCardModel`] validating `primary_href` via [`validate_safe_href`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        eyebrow: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
        primary_label: impl Into<String>,
        primary_href: impl AsRef<str>,
    ) -> Self {
        Self {
            widget_id,
            eyebrow: sanitize_scrubbed_bounded(&eyebrow.into(), MAX_CTA_TEXT_BYTES),
            title: sanitize_scrubbed_bounded(&title.into(), MAX_CTA_TEXT_BYTES),
            body: sanitize_scrubbed_bounded(&body.into(), MAX_CTA_TEXT_BYTES),
            primary_label: sanitize_scrubbed_bounded(&primary_label.into(), MAX_CTA_TEXT_BYTES),
            primary_href: validate_safe_href(primary_href.as_ref()),
            secondary_label: None,
            secondary_href: None,
            badges: Vec::new(),
            active_action: 0,
            focused: false,
        }
    }

    /// Attaches an optional secondary action validated via [`validate_safe_href`].
    #[must_use]
    pub fn with_secondary(mut self, label: impl Into<String>, href: impl AsRef<str>) -> Self {
        self.secondary_label = Some(sanitize_scrubbed_bounded(&label.into(), MAX_CTA_TEXT_BYTES));
        self.secondary_href = validate_safe_href(href.as_ref());
        if self.primary_href.is_none() && self.secondary_href.is_some() {
            self.active_action = 1;
        }
        self
    }

    /// Attaches up to `MAX_CTA_BADGES` sanitized pill badges.
    #[must_use]
    pub fn with_badges(mut self, mut badges: Vec<CtaBadge>) -> Self {
        badges.truncate(MAX_CTA_BADGES);
        for b in &mut badges {
            b.label = sanitize_scrubbed_bounded(&b.label, MAX_CTA_TEXT_BYTES);
        }
        self.badges = badges;
        self
    }

    /// Sets the active action slot (`0` = primary, `1` = secondary), restricted to valid targets.
    pub const fn set_active_action(&mut self, slot: usize) {
        let has_primary = self.primary_href.is_some();
        let has_secondary = self.secondary_label.is_some() && self.secondary_href.is_some();
        self.active_action = if has_primary && has_secondary {
            if slot > 0 { 1 } else { 0 }
        } else if has_primary {
            0
        } else if has_secondary {
            1
        } else {
            0
        };
    }

    /// Borrows the validated `href` for the currently active action slot.
    #[must_use]
    pub fn active_href(&self) -> Option<&str> {
        if self.active_action == 0 {
            self.primary_href.as_deref()
        } else {
            self.secondary_href.as_deref()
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

    /// Borrows the sanitized eyebrow text.
    #[must_use]
    pub fn eyebrow(&self) -> &str {
        &self.eyebrow
    }

    /// Borrows the sanitized title text.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Borrows the sanitized body copy.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Borrows the primary action label.
    #[must_use]
    pub fn primary_label(&self) -> &str {
        &self.primary_label
    }

    /// Borrows the validated primary href, if safe.
    #[must_use]
    pub fn primary_href(&self) -> Option<&str> {
        self.primary_href.as_deref()
    }

    /// Borrows the optional secondary action label.
    #[must_use]
    pub fn secondary_label(&self) -> Option<&str> {
        self.secondary_label.as_deref()
    }

    /// Borrows the validated secondary href, if safe.
    #[must_use]
    pub fn secondary_href(&self) -> Option<&str> {
        self.secondary_href.as_deref()
    }

    /// Borrows attached badges.
    #[must_use]
    pub fn badges(&self) -> &[CtaBadge] {
        &self.badges
    }

    /// Returns the active action slot (`0` or `1`).
    #[must_use]
    pub const fn active_action(&self) -> usize {
        self.active_action
    }

    /// Reports whether the card holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// One stage node inside [`PipelineFlowDiagramModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineStage {
    pub id: u64,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub tone: GaugeTone,
}

impl PipelineStage {
    /// Creates a sanitized [`PipelineStage`].
    #[must_use]
    pub fn new(
        id: u64,
        eyebrow: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            eyebrow: sanitize_scrubbed_bounded(&eyebrow.into(), MAX_STAGE_TEXT_BYTES),
            title: sanitize_scrubbed_bounded(&title.into(), MAX_STAGE_TEXT_BYTES),
            subtitle: sanitize_scrubbed_bounded(&subtitle.into(), MAX_STAGE_TEXT_BYTES),
            tone,
        }
    }
}

/// Horizontal multi-stage pipeline diagram (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineFlowDiagramModel {
    widget_id: u64,
    label: String,
    stages: Vec<PipelineStage>,
    active: usize,
    focused: bool,
}

impl PipelineFlowDiagramModel {
    /// Creates a [`PipelineFlowDiagramModel`] capped at `MAX_PIPELINE_STAGES`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut stages: Vec<PipelineStage>) -> Self {
        stages.truncate(MAX_PIPELINE_STAGES);
        for s in &mut stages {
            s.eyebrow = sanitize_scrubbed_bounded(&s.eyebrow, MAX_STAGE_TEXT_BYTES);
            s.title = sanitize_scrubbed_bounded(&s.title, MAX_STAGE_TEXT_BYTES);
            s.subtitle = sanitize_scrubbed_bounded(&s.subtitle, MAX_STAGE_TEXT_BYTES);
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_STAGE_TEXT_BYTES),
            stages,
            active: 0,
            focused: false,
        }
    }

    /// Moves the active stage cursor by `delta`, clamped to retained stages.
    pub fn move_active(&mut self, delta: isize) -> bool {
        if self.stages.is_empty() || delta == 0 {
            return false;
        }
        let max_idx = (self.stages.len() - 1) as isize;
        let next = (self.active as isize)
            .saturating_add(delta)
            .clamp(0, max_idx) as usize;
        if next == self.active {
            return false;
        }
        self.active = next;
        true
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

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows retained stages.
    #[must_use]
    pub fn stages(&self) -> &[PipelineStage] {
        &self.stages
    }

    /// Returns the active stage index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Reports whether the diagram holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}
