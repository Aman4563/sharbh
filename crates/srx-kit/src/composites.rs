//! Code-level Prangri M3B demand-driven control and composite models (`K-INV-15a`).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, zero `unwrap`/`expect`, and zero Cargo
//! edge into `./prangri/`.

use srx_icons::theme::ThemeId;

use crate::components::fold_text_ascii;
use crate::controls::{ActionItemModel, sanitize_scrubbed_bounded, step_cyclic_candidate};
use crate::density::{CANONICAL_SURFACE_DEFAULTS, ThemePolarityMode};

/// Hard upper bound on options retained inside one [`SelectModel`].
pub const MAX_SELECT_OPTIONS: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for select labels, placeholders, and options.
pub const MAX_SELECT_LABEL_BYTES: usize = 512;

/// Hard upper bound on persistent status segments inside [`StatusToastBarModel`].
pub const MAX_STATUS_SEGMENTS: usize = 12;

/// Hard upper bound on concurrent toasts retained inside [`StatusToastBarModel`].
pub const MAX_TOASTS: usize = 8;

/// Hard upper bound on UTF-8 bytes retained for one status segment label or toast message.
pub const MAX_TOAST_BYTES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for the theme-picker label.
pub const MAX_THEME_PICKER_LABEL_BYTES: usize = 256;

/// Hard upper bound on nodes retained inside one [`TreeViewModel`].
pub const MAX_PRANGRI_TREE_NODES: usize = 4_096;

/// Hard upper bound on nesting depth recorded inside a [`TreeNodeModel`].
pub const MAX_PRANGRI_TREE_DEPTH: u8 = 32;

/// Hard upper bound on UTF-8 bytes retained for tree labels and filters.
pub const MAX_TREE_LABEL_BYTES: usize = 512;

/// Maximum visual indent levels rendered before clamping to preserve readability.
pub const MAX_VISUAL_INDENT: u8 = 6;

fn sanitize_action_item(mut item: ActionItemModel, max_bytes: usize) -> ActionItemModel {
    item.label = sanitize_scrubbed_bounded(&item.label, max_bytes);
    item.detail = sanitize_scrubbed_bounded(&item.detail, max_bytes);
    item
}

/// Accessible single-choice dropdown model with fail-closed safety-modal suppression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectModel {
    widget_id: u64,
    label: String,
    placeholder: String,
    options: Vec<ActionItemModel>,
    selected_index: Option<usize>,
    focused_index: Option<usize>,
    open: bool,
    disabled: bool,
    focused: bool,
}

impl SelectModel {
    /// Creates a [`SelectModel`] capped at [`MAX_SELECT_OPTIONS`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        placeholder: impl Into<String>,
        options: Vec<ActionItemModel>,
    ) -> Self {
        let cleaned: Vec<ActionItemModel> = options
            .into_iter()
            .take(MAX_SELECT_OPTIONS)
            .map(|item| sanitize_action_item(item, MAX_SELECT_LABEL_BYTES))
            .collect();
        let focused_index = cleaned.iter().position(|item| !item.disabled);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_SELECT_LABEL_BYTES),
            placeholder: sanitize_scrubbed_bounded(&placeholder.into(), MAX_SELECT_LABEL_BYTES),
            options: cleaned,
            selected_index: None,
            focused_index,
            open: false,
            disabled: false,
            focused: false,
        }
    }

    /// Pre-selects an option index when in range and enabled.
    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.options.get(index).is_some_and(|i| !i.disabled) {
            self.selected_index = Some(index);
            self.focused_index = Some(index);
        }
        self
    }

    /// Marks this control disabled and closes any open popup.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        if disabled {
            self.open = false;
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
    pub fn placeholder(&self) -> &str {
        &self.placeholder
    }

    #[must_use]
    pub fn options(&self) -> &[ActionItemModel] {
        &self.options
    }

    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    #[must_use]
    pub fn selected_item(&self) -> Option<&ActionItemModel> {
        self.selected_index.and_then(|idx| self.options.get(idx))
    }

    #[must_use]
    pub const fn focused_index(&self) -> Option<usize> {
        self.focused_index
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates keyboard focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Returns the committed option label, or the placeholder if none is selected.
    #[must_use]
    pub fn display_label(&self) -> &str {
        self.selected_item()
            .map_or(self.placeholder.as_str(), |item| item.label.as_str())
    }

    /// Opens the popup, failing closed when disabled or a safety modal is active.
    pub fn open_popup(&mut self, safety_modal_active: bool) -> bool {
        if self.disabled || safety_modal_active || self.options.is_empty() {
            self.open = false;
            return false;
        }
        if self
            .selected_index
            .is_some_and(|idx| self.options.get(idx).is_some_and(|i| !i.disabled))
        {
            self.focused_index = self.selected_index;
        }
        self.open = true;
        true
    }

    /// Closes the dropdown popup.
    pub fn close_popup(&mut self) -> bool {
        let was_open = self.open;
        self.open = false;
        was_open
    }

    /// Advances popup focus to the next enabled option.
    pub fn move_next(&mut self) -> Option<usize> {
        self.step_focus(1)
    }

    /// Moves popup focus to the previous enabled option.
    pub fn move_prev(&mut self) -> Option<usize> {
        self.step_focus(-1)
    }

    fn step_focus(&mut self, delta: isize) -> Option<usize> {
        if self.disabled {
            return None;
        }
        let enabled: Vec<usize> = self
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, item)| (!item.disabled).then_some(i))
            .collect();
        let next = step_cyclic_candidate(&enabled, self.focused_index, delta);
        self.focused_index = next;
        next
    }

    /// Commits the currently focused enabled option and closes the popup.
    pub fn confirm_focused(&mut self) -> Option<usize> {
        if self.disabled {
            return None;
        }
        let idx = self.focused_index?;
        if self.options.get(idx).is_some_and(|item| !item.disabled) {
            self.selected_index = Some(idx);
            self.open = false;
            Some(idx)
        } else {
            None
        }
    }
}

/// Severity classification driving non-color markers and ARIA politeness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastSeverity {
    #[default]
    Info,
    Pass,
    Warn,
    Fail,
}

impl ToastSeverity {
    /// Returns the non-color ASCII severity tag.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Info => "[INFO]",
            Self::Pass => "[OK]",
            Self::Warn => "[WARN]",
            Self::Fail => "[FAIL]",
        }
    }

    /// Reports whether screen readers should announce this severity assertively.
    #[must_use]
    pub const fn is_assertive(self) -> bool {
        matches!(self, Self::Fail)
    }
}

/// Persistent status bar segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusSegment {
    pub id: u64,
    pub label: String,
    pub severity: ToastSeverity,
}

impl StatusSegment {
    /// Creates a sanitized status segment.
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, severity: ToastSeverity) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TOAST_BYTES),
            severity,
        }
    }
}

/// Transient toast notification with caller-driven monotonic expiry (`0 Hz` timers).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToastItem {
    pub id: u64,
    pub message: String,
    pub severity: ToastSeverity,
    pub created_ms: u64,
    pub ttl_ms: u64,
}

impl ToastItem {
    /// Creates a sanitized toast item (`ttl_ms == 0` stays sticky until dismissed).
    #[must_use]
    pub fn new(
        id: u64,
        message: impl Into<String>,
        severity: ToastSeverity,
        created_ms: u64,
        ttl_ms: u64,
    ) -> Self {
        Self {
            id,
            message: sanitize_scrubbed_bounded(&message.into(), MAX_TOAST_BYTES),
            severity,
            created_ms,
            ttl_ms,
        }
    }

    /// Reports whether this toast has expired at monotonic `now_ms`.
    ///
    /// Sticky toasts (`ttl_ms == 0`) never expire. Clock regression (`now_ms < created_ms`)
    /// fails closed so active alerts do not vanish prematurely.
    #[must_use]
    pub const fn is_expired_at(&self, now_ms: u64) -> bool {
        if self.ttl_ms == 0 || now_ms < self.created_ms {
            return false;
        }
        now_ms - self.created_ms >= self.ttl_ms
    }
}

/// Persistent status bar and tickless toast stack (`0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusToastBarModel {
    widget_id: u64,
    label: String,
    segments: Vec<StatusSegment>,
    toasts: Vec<ToastItem>,
    focused: bool,
}

impl StatusToastBarModel {
    /// Creates a [`StatusToastBarModel`] capped at [`MAX_STATUS_SEGMENTS`].
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, segments: Vec<StatusSegment>) -> Self {
        let cleaned = segments
            .into_iter()
            .take(MAX_STATUS_SEGMENTS)
            .map(|seg| StatusSegment::new(seg.id, seg.label, seg.severity))
            .collect();
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TOAST_BYTES),
            segments: cleaned,
            toasts: Vec::new(),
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
    pub fn segments(&self) -> &[StatusSegment] {
        &self.segments
    }

    #[must_use]
    pub fn toasts(&self) -> &[ToastItem] {
        &self.toasts
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates keyboard focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Replaces persistent segments, sanitized and capped at [`MAX_STATUS_SEGMENTS`].
    pub fn set_segments(&mut self, segments: Vec<StatusSegment>) {
        self.segments = segments
            .into_iter()
            .take(MAX_STATUS_SEGMENTS)
            .map(|seg| StatusSegment::new(seg.id, seg.label, seg.severity))
            .collect();
    }

    /// Pushes a toast, evicting the oldest non-sticky toast (or oldest overall) at [`MAX_TOASTS`].
    pub fn push_toast(&mut self, toast: ToastItem) {
        let clean = ToastItem::new(
            toast.id,
            toast.message,
            toast.severity,
            toast.created_ms,
            toast.ttl_ms,
        );
        if self.toasts.len() >= MAX_TOASTS {
            let evict_idx = self.toasts.iter().position(|t| t.ttl_ms > 0).unwrap_or(0);
            self.toasts.remove(evict_idx);
        }
        self.toasts.push(clean);
    }

    /// Dismisses a toast by ID and returns whether it existed.
    pub fn dismiss_toast(&mut self, id: u64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.id != id);
        self.toasts.len() != before
    }

    /// Removes expired toasts using caller-supplied monotonic `now_ms`.
    pub fn sweep_expired(&mut self, now_ms: u64) -> usize {
        let before = self.toasts.len();
        self.toasts.retain(|t| !t.is_expired_at(now_ms));
        before.saturating_sub(self.toasts.len())
    }
}

/// Presets-only theme and CVD-safe selector backed strictly by `ThemeId::ALL`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemePickerModel {
    widget_id: u64,
    label: String,
    selected_index: usize,
    polarity: ThemePolarityMode,
    cvd_safe: bool,
    focused: bool,
}

impl ThemePickerModel {
    /// Creates a [`ThemePickerModel`] initialized to `(initial_theme, cvd_safe)` with `System` polarity.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        initial_theme: ThemeId,
        cvd_safe: bool,
    ) -> Self {
        let idx = ThemeId::ALL
            .iter()
            .position(|&t| t == initial_theme)
            .unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_THEME_PICKER_LABEL_BYTES),
            selected_index: idx,
            polarity: CANONICAL_SURFACE_DEFAULTS.theme_mode,
            cvd_safe,
            focused: false,
        }
    }

    /// Returns the total number of built-in audited theme presets.
    #[must_use]
    pub const fn preset_count() -> usize {
        ThemeId::ALL.len()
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
    pub const fn selected_index(&self) -> usize {
        self.selected_index
    }

    #[must_use]
    pub const fn selected_theme(&self) -> ThemeId {
        ThemeId::ALL[self.selected_index]
    }

    #[must_use]
    pub const fn polarity(&self) -> ThemePolarityMode {
        self.polarity
    }

    pub fn set_polarity(&mut self, polarity: ThemePolarityMode) {
        self.polarity = polarity;
    }

    pub fn cycle_polarity(&mut self) -> ThemePolarityMode {
        self.polarity = self.polarity.cycle();
        self.polarity
    }

    /// Resolves the selected theme pair to light or dark polarity (`System` follows the OS).
    #[must_use]
    pub const fn resolve_theme_for_os_light(&self, os_prefers_light: bool) -> ThemeId {
        let pair_base = self.selected_index & !1;
        if self.polarity.resolve_prefers_light(os_prefers_light) {
            ThemeId::ALL[pair_base + 1]
        } else {
            ThemeId::ALL[pair_base]
        }
    }

    #[must_use]
    pub const fn cvd_safe(&self) -> bool {
        self.cvd_safe
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates keyboard focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Selects a built-in theme preset from `ThemeId::ALL`.
    pub fn set_theme(&mut self, theme: ThemeId) {
        if let Some(idx) = ThemeId::ALL.iter().position(|&t| t == theme) {
            self.selected_index = idx;
        }
    }

    /// Cycles forward to the next built-in theme preset.
    pub fn next_theme(&mut self) -> ThemeId {
        self.selected_index = (self.selected_index + 1) % ThemeId::ALL.len();
        self.selected_theme()
    }

    /// Cycles backward to the previous built-in theme preset.
    pub fn prev_theme(&mut self) -> ThemeId {
        let len = ThemeId::ALL.len();
        self.selected_index = (self.selected_index + len - 1) % len;
        self.selected_theme()
    }

    /// Toggles CVD-safe palette selection and returns the new state.
    pub fn toggle_cvd_safe(&mut self) -> bool {
        self.cvd_safe = !self.cvd_safe;
        self.cvd_safe
    }
}

/// One node entry inside a flat pre-order [`TreeViewModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNodeModel {
    pub id: u64,
    pub parent_index: Option<usize>,
    pub depth: u8,
    pub label: String,
    pub is_branch: bool,
    pub expanded: bool,
    pub disabled: bool,
}

impl TreeNodeModel {
    /// Creates a branch node with sanitized text and clamped depth.
    #[must_use]
    pub fn branch(
        id: u64,
        parent_index: Option<usize>,
        depth: u8,
        label: impl Into<String>,
        expanded: bool,
    ) -> Self {
        Self {
            id,
            parent_index,
            depth: depth.min(MAX_PRANGRI_TREE_DEPTH),
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TREE_LABEL_BYTES),
            is_branch: true,
            expanded,
            disabled: false,
        }
    }

    /// Creates a leaf node with sanitized text and clamped depth.
    #[must_use]
    pub fn leaf(id: u64, parent_index: Option<usize>, depth: u8, label: impl Into<String>) -> Self {
        Self {
            id,
            parent_index,
            depth: depth.min(MAX_PRANGRI_TREE_DEPTH),
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TREE_LABEL_BYTES),
            is_branch: false,
            expanded: false,
            disabled: false,
        }
    }

    /// Marks this node disabled so keyboard navigation skips it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the clamped visual indent depth (`0..=MAX_VISUAL_INDENT`).
    #[must_use]
    pub const fn visual_indent(&self) -> u8 {
        if self.depth < MAX_VISUAL_INDENT {
            self.depth
        } else {
            MAX_VISUAL_INDENT
        }
    }
}

/// Flat tree model with bounded cycle-safe ancestor checks and folded filtering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeViewModel {
    widget_id: u64,
    label: String,
    nodes: Vec<TreeNodeModel>,
    active_node: Option<usize>,
    filter: String,
    focused: bool,
}

impl TreeViewModel {
    /// Creates a [`TreeViewModel`] capped at [`MAX_PRANGRI_TREE_NODES`].
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, nodes: Vec<TreeNodeModel>) -> Self {
        let cleaned: Vec<TreeNodeModel> = nodes
            .into_iter()
            .take(MAX_PRANGRI_TREE_NODES)
            .map(|mut node| {
                node.depth = node.depth.min(MAX_PRANGRI_TREE_DEPTH);
                node.label = sanitize_scrubbed_bounded(&node.label, MAX_TREE_LABEL_BYTES);
                node
            })
            .collect();
        let mut tree = Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TREE_LABEL_BYTES),
            nodes: cleaned,
            active_node: None,
            filter: String::new(),
            focused: false,
        };
        tree.active_node = tree
            .visible_indices()
            .into_iter()
            .find(|&idx| tree.nodes.get(idx).is_some_and(|n| !n.disabled));
        tree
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
    pub fn nodes(&self) -> &[TreeNodeModel] {
        &self.nodes
    }

    #[must_use]
    pub const fn active_node(&self) -> Option<usize> {
        self.active_node
    }

    #[must_use]
    pub fn filter(&self) -> &str {
        &self.filter
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates keyboard focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Reports whether `idx` has all ancestors expanded with fail-closed cycle detection.
    fn ancestors_expanded(&self, idx: usize) -> bool {
        let Some(node) = self.nodes.get(idx) else {
            return false;
        };
        let mut cur_parent = node.parent_index;
        let max_steps = self
            .nodes
            .len()
            .min(usize::from(MAX_PRANGRI_TREE_DEPTH) + 1);
        let mut steps = 0usize;
        while let Some(pidx) = cur_parent {
            if pidx == idx || steps >= max_steps {
                return false;
            }
            let Some(parent) = self.nodes.get(pidx) else {
                return false;
            };
            if !parent.expanded {
                return false;
            }
            cur_parent = parent.parent_index;
            steps += 1;
        }
        true
    }

    /// Returns visible node indices with cycle-safe ancestor checks.
    #[must_use]
    pub fn visible_indices(&self) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&idx| self.ancestors_expanded(idx))
            .collect()
    }

    /// Sets the folded substring filter and focuses the first matching enabled visible node.
    pub fn set_filter(&mut self, query: &str) {
        self.filter = sanitize_scrubbed_bounded(query, MAX_TREE_LABEL_BYTES);
        self.active_node = self
            .filtered_visible_indices()
            .into_iter()
            .find(|&idx| self.nodes.get(idx).is_some_and(|n| !n.disabled));
    }

    /// Returns visible node indices matching the current folded substring filter.
    #[must_use]
    pub fn filtered_visible_indices(&self) -> Vec<usize> {
        let visible = self.visible_indices();
        if self.filter.is_empty() {
            return visible;
        }
        let needle = fold_text_ascii(&self.filter);
        visible
            .into_iter()
            .filter(|&idx| {
                self.nodes
                    .get(idx)
                    .is_some_and(|node| fold_text_ascii(&node.label).contains(&needle))
            })
            .collect()
    }

    /// Moves focus forward to the next enabled visible matching node.
    pub fn move_next(&mut self) -> Option<usize> {
        self.step_active(1)
    }

    /// Moves focus backward to the previous enabled visible matching node.
    pub fn move_prev(&mut self) -> Option<usize> {
        self.step_active(-1)
    }

    fn step_active(&mut self, delta: isize) -> Option<usize> {
        let candidates: Vec<usize> = self
            .filtered_visible_indices()
            .into_iter()
            .filter(|&idx| self.nodes.get(idx).is_some_and(|n| !n.disabled))
            .collect();
        let next = step_cyclic_candidate(&candidates, self.active_node, delta);
        self.active_node = next;
        next
    }

    /// Toggles expansion of the active node when it is an enabled branch.
    pub fn toggle_expand_active(&mut self) -> Option<bool> {
        let idx = self.active_node?;
        let node = self.nodes.get_mut(idx)?;
        if node.disabled || !node.is_branch {
            return None;
        }
        node.expanded = !node.expanded;
        Some(node.expanded)
    }
}
