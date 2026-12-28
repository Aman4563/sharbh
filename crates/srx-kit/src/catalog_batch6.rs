//! Code-level Prangri M3B Batch 6 control models (`48`-widget catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use crate::composites::ToastSeverity;
use crate::controls::{
    MAX_SPLIT_RATIO_BP, MIN_SPLIT_RATIO_BP, SplitTabOrientation, sanitize_scrubbed_bounded,
};

/// Hard upper bound on UTF-8 bytes retained for splitter labels.
pub const MAX_SPLITTER_LABEL_BYTES: usize = 128;

/// Default keyboard ratio step in basis points (`5%`).
pub const DEFAULT_SPLITTER_STEP_BP: u16 = 500;

/// Minimum allowed keyboard ratio step in basis points (`0.5%`).
pub const MIN_SPLITTER_STEP_BP: u16 = 50;

/// Maximum allowed keyboard ratio step in basis points (`25%`).
pub const MAX_SPLITTER_STEP_BP: u16 = 2_500;

/// Hard upper bound on UTF-8 bytes retained for a search query.
pub const MAX_SEARCH_QUERY_BYTES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for search labels and placeholders.
pub const MAX_SEARCH_PLACEHOLDER_BYTES: usize = 128;

/// Hard upper bound on UTF-8 bytes retained for empty-state title, body, and CTA labels.
pub const MAX_EMPTY_STATE_TEXT_BYTES: usize = 256;

/// Interactive split-pane divider model (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitDividerModel {
    widget_id: u64,
    label: String,
    orientation: SplitTabOrientation,
    gap_px: u32,
    step_bp: u16,
    committed_ratio_bp: u16,
    preview_ratio_bp: Option<u16>,
    disabled: bool,
    focused: bool,
    dragging: bool,
}

impl SplitDividerModel {
    /// Creates a [`SplitDividerModel`] clamped to `MIN_SPLIT_RATIO_BP..=MAX_SPLIT_RATIO_BP`.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        orientation: SplitTabOrientation,
        ratio_bp: u16,
        gap_px: u32,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SPLITTER_LABEL_BYTES),
            orientation,
            gap_px,
            step_bp: DEFAULT_SPLITTER_STEP_BP,
            committed_ratio_bp: ratio_bp.clamp(MIN_SPLIT_RATIO_BP, MAX_SPLIT_RATIO_BP),
            preview_ratio_bp: None,
            disabled: false,
            focused: false,
            dragging: false,
        }
    }

    /// Configures keyboard step size clamped to `MIN_SPLITTER_STEP_BP..=MAX_SPLITTER_STEP_BP`.
    #[must_use]
    pub const fn with_step_bp(mut self, step_bp: u16) -> Self {
        self.step_bp = if step_bp < MIN_SPLITTER_STEP_BP {
            MIN_SPLITTER_STEP_BP
        } else if step_bp > MAX_SPLITTER_STEP_BP {
            MAX_SPLITTER_STEP_BP
        } else {
            step_bp
        };
        self
    }

    /// Disables keyboard and pointer adjustment when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// Borrows the sanitized divider label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the split axis.
    #[must_use]
    pub const fn orientation(&self) -> SplitTabOrientation {
        self.orientation
    }

    /// Returns the committed split ratio in basis points.
    #[must_use]
    pub const fn ratio_bp(&self) -> u16 {
        self.committed_ratio_bp
    }

    /// Returns the effective ratio (preview while dragging, committed otherwise).
    #[must_use]
    pub const fn effective_ratio_bp(&self) -> u16 {
        match self.preview_ratio_bp {
            Some(preview) => preview,
            None => self.committed_ratio_bp,
        }
    }

    /// Returns the divider gap in pixels.
    #[must_use]
    pub const fn gap_px(&self) -> u32 {
        self.gap_px
    }

    /// Returns the configured keyboard step size in basis points.
    #[must_use]
    pub const fn step_bp(&self) -> u16 {
        self.step_bp
    }

    /// Reports whether a pointer drag is active.
    #[must_use]
    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Reports whether adjustment is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this divider holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates and commits the ratio, clamped to `MIN_SPLIT_RATIO_BP..=MAX_SPLIT_RATIO_BP`.
    pub fn set_ratio_bp(&mut self, ratio_bp: u16) -> bool {
        if self.disabled {
            return false;
        }
        let next = ratio_bp.clamp(MIN_SPLIT_RATIO_BP, MAX_SPLIT_RATIO_BP);
        let changed = next != self.committed_ratio_bp || self.preview_ratio_bp.is_some();
        self.committed_ratio_bp = next;
        self.preview_ratio_bp = None;
        self.dragging = false;
        changed
    }

    /// Nudges the committed ratio by one `step_bp` increment using saturating `i32` math.
    pub fn nudge_step(&mut self, forward: bool) -> bool {
        if self.disabled {
            return false;
        }
        let delta = if forward {
            i32::from(self.step_bp)
        } else {
            -i32::from(self.step_bp)
        };
        let next = i32::from(self.committed_ratio_bp)
            .saturating_add(delta)
            .clamp(i32::from(MIN_SPLIT_RATIO_BP), i32::from(MAX_SPLIT_RATIO_BP))
            as u16;
        if next == self.committed_ratio_bp {
            return false;
        }
        self.committed_ratio_bp = next;
        self.preview_ratio_bp = None;
        self.dragging = false;
        true
    }

    /// Jumps the committed ratio to `MIN_SPLIT_RATIO_BP`.
    pub fn jump_min(&mut self) -> bool {
        if self.disabled || self.committed_ratio_bp == MIN_SPLIT_RATIO_BP {
            return false;
        }
        self.committed_ratio_bp = MIN_SPLIT_RATIO_BP;
        self.preview_ratio_bp = None;
        self.dragging = false;
        true
    }

    /// Jumps the committed ratio to `MAX_SPLIT_RATIO_BP`.
    pub fn jump_max(&mut self) -> bool {
        if self.disabled || self.committed_ratio_bp == MAX_SPLIT_RATIO_BP {
            return false;
        }
        self.committed_ratio_bp = MAX_SPLIT_RATIO_BP;
        self.preview_ratio_bp = None;
        self.dragging = false;
        true
    }

    /// Begins an interactive pointer drag preview at the committed ratio.
    pub fn begin_drag(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.dragging = true;
        self.preview_ratio_bp = Some(self.committed_ratio_bp);
        true
    }

    /// Updates the clamped drag preview ratio without mutating the committed ratio.
    pub fn preview_ratio_bp(&mut self, ratio_bp: u16) -> Option<u16> {
        if self.disabled || !self.dragging {
            return None;
        }
        let clamped = ratio_bp.clamp(MIN_SPLIT_RATIO_BP, MAX_SPLIT_RATIO_BP);
        self.preview_ratio_bp = Some(clamped);
        Some(clamped)
    }

    /// Commits the active drag preview ratio as the new committed ratio.
    pub fn commit_drag(&mut self) -> bool {
        if self.disabled || !self.dragging {
            return false;
        }
        if let Some(preview) = self.preview_ratio_bp.take() {
            self.committed_ratio_bp = preview;
        }
        self.dragging = false;
        true
    }

    /// Cancels any uncommitted drag preview and restores the committed ratio.
    pub fn revert_drag(&mut self) -> bool {
        let was_active = self.dragging || self.preview_ratio_bp.is_some();
        self.preview_ratio_bp = None;
        self.dragging = false;
        was_active
    }

    /// Computes `(first_px, second_px)` pane extents inside `total_px` excluding `gap_px`.
    #[must_use]
    pub const fn split_extents(&self, total_px: u32) -> (u32, u32) {
        let usable = total_px.saturating_sub(self.gap_px);
        let first =
            ((usable as u64).saturating_mul(self.effective_ratio_bp() as u64) / 10_000) as u32;
        (first, usable.saturating_sub(first))
    }
}

/// Search query bar model with case/word toggles and match stepping (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchFilterBarModel {
    widget_id: u64,
    label: String,
    placeholder: String,
    query: String,
    case_sensitive: bool,
    whole_word: bool,
    match_index: u32,
    match_count: u32,
    disabled: bool,
    focused: bool,
    dismissed: bool,
}

impl SearchFilterBarModel {
    /// Creates an empty [`SearchFilterBarModel`].
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, placeholder: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SEARCH_PLACEHOLDER_BYTES),
            placeholder: sanitize_scrubbed_bounded(
                &placeholder.into(),
                MAX_SEARCH_PLACEHOLDER_BYTES,
            ),
            query: String::new(),
            case_sensitive: false,
            whole_word: false,
            match_index: 0,
            match_count: 0,
            disabled: false,
            focused: false,
            dismissed: false,
        }
    }

    /// Pre-populates a sanitized initial query.
    #[must_use]
    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = sanitize_scrubbed_bounded(&query.into(), MAX_SEARCH_QUERY_BYTES);
        self
    }

    /// Sets initial case-sensitivity toggle state.
    #[must_use]
    pub const fn with_case_sensitive(mut self, case_sensitive: bool) -> Self {
        self.case_sensitive = case_sensitive;
        self
    }

    /// Sets initial whole-word toggle state.
    #[must_use]
    pub const fn with_whole_word(mut self, whole_word: bool) -> Self {
        self.whole_word = whole_word;
        self
    }

    /// Sets initial match index (`1..=count` when `count > 0`) and count.
    #[must_use]
    pub const fn with_matches(mut self, index: u32, count: u32) -> Self {
        self.match_count = count;
        self.match_index = if count == 0 {
            0
        } else if index == 0 {
            1
        } else if index > count {
            count
        } else {
            index
        };
        self
    }

    /// Disables editing, toggles, and match stepping when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the sanitized placeholder text.
    #[must_use]
    pub fn placeholder(&self) -> &str {
        &self.placeholder
    }

    /// Borrows the current sanitized search query.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Reports whether case-sensitive matching is enabled.
    #[must_use]
    pub const fn case_sensitive(&self) -> bool {
        self.case_sensitive
    }

    /// Reports whether whole-word matching is enabled.
    #[must_use]
    pub const fn whole_word(&self) -> bool {
        self.whole_word
    }

    /// Returns the current 1-based match index (`0` when `match_count == 0`).
    #[must_use]
    pub const fn match_index(&self) -> u32 {
        self.match_index
    }

    /// Returns the total reported match count.
    #[must_use]
    pub const fn match_count(&self) -> u32 {
        self.match_count
    }

    /// Reports whether Escape dismissed the bar when empty.
    #[must_use]
    pub const fn is_dismissed(&self) -> bool {
        self.dismissed
    }

    /// Reports whether the bar is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the bar holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Replaces the sanitized query and clears any prior dismissed flag.
    pub fn set_query(&mut self, query: &str) -> bool {
        if self.disabled {
            return false;
        }
        let cleaned = sanitize_scrubbed_bounded(query, MAX_SEARCH_QUERY_BYTES);
        let changed = cleaned != self.query || self.dismissed;
        self.query = cleaned;
        self.dismissed = false;
        changed
    }

    /// Updates match index and count, clamping index to `1..=count` when `count > 0`.
    pub const fn set_matches(&mut self, index: u32, count: u32) {
        self.match_count = count;
        self.match_index = if count == 0 {
            0
        } else if index == 0 {
            1
        } else if index > count {
            count
        } else {
            index
        };
    }

    /// Advances to the next match, wrapping `count -> 1`. Returns `0` when empty or disabled.
    pub const fn next_match(&mut self) -> u32 {
        if self.disabled || self.match_count == 0 {
            return 0;
        }
        self.match_index = if self.match_index >= self.match_count {
            1
        } else {
            self.match_index.saturating_add(1)
        };
        self.match_index
    }

    /// Moves to the previous match, wrapping `1 -> count`. Returns `0` when empty or disabled.
    pub const fn prev_match(&mut self) -> u32 {
        if self.disabled || self.match_count == 0 {
            return 0;
        }
        self.match_index = if self.match_index <= 1 {
            self.match_count
        } else {
            self.match_index.saturating_sub(1)
        };
        self.match_index
    }

    /// Toggles case-sensitive matching.
    pub const fn toggle_case_sensitive(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.case_sensitive = !self.case_sensitive;
        true
    }

    /// Toggles whole-word matching.
    pub const fn toggle_whole_word(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.whole_word = !self.whole_word;
        true
    }

    /// Clears the query and resets match counters.
    pub fn clear(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        let changed = !self.query.is_empty() || self.match_count != 0 || self.match_index != 0;
        self.query.clear();
        self.match_index = 0;
        self.match_count = 0;
        changed
    }

    /// Clears a non-empty query on first Escape; dismisses the bar when already empty.
    pub fn handle_escape(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        if !self.query.is_empty() {
            self.query.clear();
            self.match_index = 0;
            self.match_count = 0;
            true
        } else {
            self.dismissed = true;
            true
        }
    }
}

/// Sanitized empty-state card with severity marker and optional CTA (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyStateCardModel {
    widget_id: u64,
    severity: ToastSeverity,
    title: String,
    body: String,
    action_label: Option<String>,
    action_disabled: bool,
    focused: bool,
}

impl EmptyStateCardModel {
    /// Creates a sanitized [`EmptyStateCardModel`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        severity: ToastSeverity,
        title: impl Into<String>,
        body: impl Into<String>,
    ) -> Self {
        Self {
            widget_id,
            severity,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_EMPTY_STATE_TEXT_BYTES),
            body: sanitize_scrubbed_bounded(&body.into(), MAX_EMPTY_STATE_TEXT_BYTES),
            action_label: None,
            action_disabled: false,
            focused: false,
        }
    }

    /// Attaches a sanitized primary CTA label; empty or whitespace-only labels are dropped.
    #[must_use]
    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        let cleaned = sanitize_scrubbed_bounded(&label.into(), MAX_EMPTY_STATE_TEXT_BYTES);
        let trimmed = cleaned.trim();
        self.action_label = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        };
        self
    }

    /// Disables CTA activation when `true`.
    #[must_use]
    pub const fn with_action_disabled(mut self, disabled: bool) -> Self {
        self.action_disabled = disabled;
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

    /// Returns the severity tier.
    #[must_use]
    pub const fn severity(&self) -> ToastSeverity {
        self.severity
    }

    /// Borrows the sanitized title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Borrows the sanitized body text.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Borrows the optional sanitized CTA label.
    #[must_use]
    pub fn action_label(&self) -> Option<&str> {
        self.action_label.as_deref()
    }

    /// Reports whether CTA activation is disabled.
    #[must_use]
    pub const fn is_action_disabled(&self) -> bool {
        self.action_disabled
    }

    /// Reports whether this card holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Reports whether the CTA button can currently be activated.
    #[must_use]
    pub const fn can_activate(&self) -> bool {
        self.action_label.is_some() && !self.action_disabled
    }
}
