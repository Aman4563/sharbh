//! Code-level Prangri M3B Batch 2 models completing 28/28 catalog parity (`K-INV-15a`).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, zero `unwrap`/`expect`, and zero Cargo
//! edge into `./prangri/`.

use core::cmp::Ordering;

use crate::components::fold_text_ascii;
use crate::controls::{
    ActionItemModel, ActionListOrientation, ButtonBarModel, SPLIT_COLLAPSE_WIDTH_PX,
    sanitize_scrubbed_bounded, step_cyclic_candidate,
};

/// Hard upper bound on UTF-8 bytes retained for progress labels and static status tags.
pub const MAX_PROGRESS_LABEL_BYTES: usize = 256;

/// Hard upper bound on sparkline samples retained inside one [`ProgressMeterModel`].
pub const MAX_SPARKLINE_SAMPLES: usize = 32;

/// Maximum basis-point progress value (`100.00%`).
pub const MAX_PROGRESS_BPS: u16 = 10_000;

/// Hard upper bound on segments retained inside one [`CrumbTrailModel`].
pub const MAX_CRUMB_SEGMENTS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for one breadcrumb segment label.
pub const MAX_CRUMB_LABEL_BYTES: usize = 128;

/// Hard upper bound on sections retained inside one [`AccordionGroupModel`].
pub const MAX_ACCORDION_SECTIONS: usize = 32;

/// Hard upper bound on UTF-8 bytes retained for accordion titles and bodies.
pub const MAX_ACCORDION_TEXT_BYTES: usize = 512;

/// Hard upper bound on columns retained inside one [`DataTableModel`].
pub const MAX_TABLE_COLUMNS: usize = 16;

/// Hard upper bound on rows retained inside one [`DataTableModel`].
pub const MAX_TABLE_ROWS: usize = 4_096;

/// Hard upper bound on UTF-8 bytes retained for one table cell or header title.
pub const MAX_TABLE_CELL_BYTES: usize = 128;

/// Hard upper bound on UTF-8 bytes retained for dialog title and body text.
pub const MAX_DIALOG_TEXT_BYTES: usize = 1_024;

/// Tickless determinate progress meter with optional FIFO sparkline samples (`0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressMeterModel {
    widget_id: u64,
    label: String,
    value_bps: u16,
    samples: Vec<u16>,
    status_tag: Option<String>,
}

impl ProgressMeterModel {
    /// Creates a determinate [`ProgressMeterModel`] clamped to `0..=MAX_PROGRESS_BPS`.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, value_bps: u16) -> Self {
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_PROGRESS_LABEL_BYTES),
            value_bps: value_bps.min(MAX_PROGRESS_BPS),
            samples: Vec::new(),
            status_tag: None,
        }
    }

    /// Attaches a static non-animated status tag (zero internal timers).
    #[must_use]
    pub fn with_status_tag(mut self, tag: impl Into<String>) -> Self {
        self.status_tag = Some(sanitize_scrubbed_bounded(
            &tag.into(),
            MAX_PROGRESS_LABEL_BYTES,
        ));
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
    pub const fn value_bps(&self) -> u16 {
        self.value_bps
    }

    /// Returns integer progress percentage (`0..=100`).
    #[must_use]
    pub const fn percent(&self) -> u8 {
        (self.value_bps / 100) as u8
    }

    /// Sets progress value, clamped to `0..=MAX_PROGRESS_BPS`.
    pub fn set_value_bps(&mut self, value_bps: u16) {
        self.value_bps = value_bps.min(MAX_PROGRESS_BPS);
    }

    #[must_use]
    pub fn status_tag(&self) -> Option<&str> {
        self.status_tag.as_deref()
    }

    #[must_use]
    pub fn samples(&self) -> &[u16] {
        &self.samples
    }

    /// Appends one clamped sparkline sample, dropping the oldest when full.
    pub fn push_sample(&mut self, sample_bps: u16) {
        if self.samples.len() >= MAX_SPARKLINE_SAMPLES {
            let _ = self.samples.remove(0);
        }
        self.samples.push(sample_bps.min(MAX_PROGRESS_BPS));
    }

    /// Formats the non-color 8-slot ASCII bar and percentage or static status tag.
    #[must_use]
    pub fn format_ascii_bar(&self) -> String {
        const SLOTS: usize = 8;
        let filled = (usize::from(self.value_bps) * SLOTS) / usize::from(MAX_PROGRESS_BPS);
        let mut bar = String::with_capacity(SLOTS + 8);
        bar.push('[');
        for i in 0..SLOTS {
            bar.push(if i < filled { '#' } else { '.' });
        }
        bar.push(']');
        if let Some(tag) = &self.status_tag {
            format!("{bar} {tag}")
        } else {
            format!("{bar} {}%", self.percent())
        }
    }
}

/// One navigable segment inside a [`CrumbTrailModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrumbSegment {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
}

impl CrumbSegment {
    /// Creates a sanitized enabled [`CrumbSegment`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CRUMB_LABEL_BYTES),
            disabled: false,
        }
    }

    /// Marks this segment disabled so roving focus and activation skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Keyboard-navigable path trail with compact middle folding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrumbTrailModel {
    widget_id: u64,
    label: String,
    segments: Vec<CrumbSegment>,
    active_idx: Option<usize>,
    focused: bool,
}

impl CrumbTrailModel {
    /// Creates a [`CrumbTrailModel`] capped at [`MAX_CRUMB_SEGMENTS`].
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, segments: Vec<CrumbSegment>) -> Self {
        let cleaned: Vec<CrumbSegment> = segments
            .into_iter()
            .take(MAX_CRUMB_SEGMENTS)
            .map(|mut seg| {
                seg.label = sanitize_scrubbed_bounded(&seg.label, MAX_CRUMB_LABEL_BYTES);
                seg
            })
            .collect();
        let active_idx = cleaned.iter().position(|s| !s.disabled);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_CRUMB_LABEL_BYTES),
            segments: cleaned,
            active_idx,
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
    pub fn segments(&self) -> &[CrumbSegment] {
        &self.segments
    }

    #[must_use]
    pub const fn active_index(&self) -> Option<usize> {
        self.active_idx
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    fn step_active(&mut self, delta: isize) -> Option<usize> {
        let enabled: Vec<usize> = self
            .segments
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (!s.disabled).then_some(i))
            .collect();
        let next = step_cyclic_candidate(&enabled, self.active_idx, delta);
        self.active_idx = next;
        next
    }

    pub fn move_next(&mut self) -> Option<usize> {
        self.step_active(1)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        self.step_active(-1)
    }

    /// Returns the ID of the active enabled segment.
    pub fn activate_focused(&self) -> Option<u64> {
        let idx = self.active_idx?;
        self.segments.get(idx).filter(|s| !s.disabled).map(|s| s.id)
    }

    /// Formats full path when within `max_chars`, else folds middle to `first / ... / last`.
    #[must_use]
    pub fn format_folded(&self, max_chars: usize) -> String {
        if self.segments.is_empty() {
            return String::new();
        }
        let full = self
            .segments
            .iter()
            .map(|s| s.label.as_str())
            .collect::<Vec<_>>()
            .join(" / ");
        if full.chars().count() <= max_chars || self.segments.len() <= 2 {
            return full;
        }
        let first = self.segments[0].label.as_str();
        let last = self.segments[self.segments.len() - 1].label.as_str();
        format!("{first} / ... / {last}")
    }
}

/// One collapsible section inside an [`AccordionGroupModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionSection {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub expanded: bool,
    pub disabled: bool,
}

impl AccordionSection {
    /// Creates a sanitized enabled [`AccordionSection`].
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, body: impl Into<String>, expanded: bool) -> Self {
        Self {
            id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_ACCORDION_TEXT_BYTES),
            body: sanitize_scrubbed_bounded(&body.into(), MAX_ACCORDION_TEXT_BYTES),
            expanded,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Keyboard-roving collapsible section group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionGroupModel {
    widget_id: u64,
    label: String,
    sections: Vec<AccordionSection>,
    allow_multiple: bool,
    active_idx: Option<usize>,
    focused: bool,
}

impl AccordionGroupModel {
    /// Creates an [`AccordionGroupModel`] capped at [`MAX_ACCORDION_SECTIONS`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        sections: Vec<AccordionSection>,
        allow_multiple: bool,
    ) -> Self {
        let cleaned: Vec<AccordionSection> = sections
            .into_iter()
            .take(MAX_ACCORDION_SECTIONS)
            .map(|mut sec| {
                sec.title = sanitize_scrubbed_bounded(&sec.title, MAX_ACCORDION_TEXT_BYTES);
                sec.body = sanitize_scrubbed_bounded(&sec.body, MAX_ACCORDION_TEXT_BYTES);
                sec
            })
            .collect();
        let active_idx = cleaned.iter().position(|s| !s.disabled);
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_ACCORDION_TEXT_BYTES),
            sections: cleaned,
            allow_multiple,
            active_idx,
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
    pub fn sections(&self) -> &[AccordionSection] {
        &self.sections
    }

    #[must_use]
    pub const fn allows_multiple(&self) -> bool {
        self.allow_multiple
    }

    #[must_use]
    pub const fn active_index(&self) -> Option<usize> {
        self.active_idx
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    fn step_active(&mut self, delta: isize) -> Option<usize> {
        let enabled: Vec<usize> = self
            .sections
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (!s.disabled).then_some(i))
            .collect();
        let next = step_cyclic_candidate(&enabled, self.active_idx, delta);
        self.active_idx = next;
        next
    }

    pub fn move_next(&mut self) -> Option<usize> {
        self.step_active(1)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        self.step_active(-1)
    }

    /// Toggles expansion for `index`, enforcing single-open mode when `!allow_multiple`.
    pub fn toggle_section(&mut self, index: usize) -> Option<bool> {
        let will_expand = {
            let target = self.sections.get(index)?;
            if target.disabled {
                return None;
            }
            !target.expanded
        };
        if will_expand && !self.allow_multiple {
            for (i, sec) in self.sections.iter_mut().enumerate() {
                if i != index {
                    sec.expanded = false;
                }
            }
        }
        let sec = self.sections.get_mut(index)?;
        sec.expanded = will_expand;
        Some(will_expand)
    }

    /// Toggles expansion of the currently focused enabled section.
    pub fn toggle_active(&mut self) -> Option<bool> {
        let idx = self.active_idx?;
        self.toggle_section(idx)
    }
}

/// Column sort direction for [`DataTableModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortOrder {
    #[default]
    None,
    Ascending,
    Descending,
}

impl SortOrder {
    /// Returns the non-color ASCII sort indicator.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Ascending => " [^]",
            Self::Descending => " [v]",
        }
    }
}

/// Header column definition for [`DataTableModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    pub id: u64,
    pub title: String,
    pub width_chars: u16,
}

impl TableColumn {
    /// Creates a sanitized [`TableColumn`].
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, width_chars: u16) -> Self {
        Self {
            id,
            title: sanitize_scrubbed_bounded(&title.into(), MAX_TABLE_CELL_BYTES),
            width_chars: width_chars.max(4),
        }
    }
}

/// One row record inside [`DataTableModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRow {
    pub id: u64,
    pub cells: Vec<String>,
    pub disabled: bool,
}

impl TableRow {
    /// Creates a sanitized enabled [`TableRow`] capped at [`MAX_TABLE_COLUMNS`].
    #[must_use]
    pub fn new(id: u64, cells: Vec<String>) -> Self {
        Self {
            id,
            cells: cells
                .into_iter()
                .take(MAX_TABLE_COLUMNS)
                .map(|c| sanitize_scrubbed_bounded(&c, MAX_TABLE_CELL_BYTES))
                .collect(),
            disabled: false,
        }
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Flat table model with deterministic folded sort permutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTableModel {
    widget_id: u64,
    label: String,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    sort_column: Option<usize>,
    sort_order: SortOrder,
    display_order: Vec<usize>,
    active_display_row: Option<usize>,
    focused: bool,
}

impl DataTableModel {
    /// Creates a [`DataTableModel`] capped at [`MAX_TABLE_COLUMNS`] and [`MAX_TABLE_ROWS`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        columns: Vec<TableColumn>,
        rows: Vec<TableRow>,
    ) -> Self {
        let cleaned_cols: Vec<TableColumn> = columns
            .into_iter()
            .take(MAX_TABLE_COLUMNS)
            .map(|mut col| {
                col.title = sanitize_scrubbed_bounded(&col.title, MAX_TABLE_CELL_BYTES);
                col.width_chars = col.width_chars.max(4);
                col
            })
            .collect();
        let cleaned_rows: Vec<TableRow> = rows
            .into_iter()
            .take(MAX_TABLE_ROWS)
            .map(|mut row| {
                row.cells = row
                    .cells
                    .into_iter()
                    .take(MAX_TABLE_COLUMNS)
                    .map(|c| sanitize_scrubbed_bounded(&c, MAX_TABLE_CELL_BYTES))
                    .collect();
                row
            })
            .collect();
        let display_order: Vec<usize> = (0..cleaned_rows.len()).collect();
        let active_display_row = display_order
            .iter()
            .position(|&ri| cleaned_rows.get(ri).is_some_and(|r| !r.disabled));
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TABLE_CELL_BYTES),
            columns: cleaned_cols,
            rows: cleaned_rows,
            sort_column: None,
            sort_order: SortOrder::None,
            display_order,
            active_display_row,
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
    pub fn columns(&self) -> &[TableColumn] {
        &self.columns
    }

    #[must_use]
    pub fn rows(&self) -> &[TableRow] {
        &self.rows
    }

    #[must_use]
    pub fn display_order(&self) -> &[usize] {
        &self.display_order
    }

    #[must_use]
    pub const fn sort_state(&self) -> (Option<usize>, SortOrder) {
        (self.sort_column, self.sort_order)
    }

    #[must_use]
    pub const fn active_display_row(&self) -> Option<usize> {
        self.active_display_row
    }

    #[must_use]
    pub fn active_raw_row_index(&self) -> Option<usize> {
        let disp = self.active_display_row?;
        self.display_order.get(disp).copied()
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Deterministically sorts `display_order` by folded cell text with row-index tie-breaker.
    pub fn sort_by_column(&mut self, col_idx: usize, order: SortOrder) {
        if col_idx >= self.columns.len() || order == SortOrder::None {
            self.sort_column = None;
            self.sort_order = SortOrder::None;
            self.display_order = (0..self.rows.len()).collect();
        } else {
            self.sort_column = Some(col_idx);
            self.sort_order = order;
            let keys: Vec<String> = self
                .rows
                .iter()
                .map(|r| fold_text_ascii(r.cells.get(col_idx).map_or("", String::as_str)))
                .collect();
            self.display_order.sort_by(|&a, &b| {
                let ka = keys.get(a).map_or("", String::as_str);
                let kb = keys.get(b).map_or("", String::as_str);
                let cmp = ka.cmp(kb);
                let ordered = match order {
                    SortOrder::Ascending => cmp,
                    SortOrder::Descending => cmp.reverse(),
                    SortOrder::None => Ordering::Equal,
                };
                ordered.then_with(|| a.cmp(&b))
            });
        }
        self.active_display_row = self
            .display_order
            .iter()
            .position(|&ri| self.rows.get(ri).is_some_and(|r| !r.disabled));
    }

    fn step_display(&mut self, delta: isize) -> Option<usize> {
        let enabled: Vec<usize> = self
            .display_order
            .iter()
            .enumerate()
            .filter_map(|(disp, &ri)| {
                self.rows
                    .get(ri)
                    .is_some_and(|r| !r.disabled)
                    .then_some(disp)
            })
            .collect();
        let next = step_cyclic_candidate(&enabled, self.active_display_row, delta);
        self.active_display_row = next;
        next
    }

    pub fn move_next(&mut self) -> Option<usize> {
        self.step_display(1)
    }

    pub fn move_prev(&mut self) -> Option<usize> {
        self.step_display(-1)
    }

    /// Returns raw row indices whose cells contain `query` under ASCII/Latin folding.
    #[must_use]
    pub fn matching_row_indices(&self, query: &str) -> Vec<usize> {
        if query.is_empty() {
            return (0..self.rows.len()).collect();
        }
        let needle = fold_text_ascii(query);
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(idx, row)| {
                row.cells
                    .iter()
                    .any(|cell| fold_text_ascii(cell).contains(&needle))
                    .then_some(idx)
            })
            .collect()
    }
}

/// Non-safety confirmation dialog / mobile bottom sheet (suppressed when safety-sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogSheetModel {
    widget_id: u64,
    title: String,
    body: String,
    actions: ButtonBarModel,
    open: bool,
    focused: bool,
}

impl DialogSheetModel {
    /// Creates a [`DialogSheetModel`] wrapping a horizontal [`ButtonBarModel`].
    #[must_use]
    pub fn new(
        widget_id: u64,
        title: impl Into<String>,
        body: impl Into<String>,
        actions: Vec<ActionItemModel>,
        open: bool,
    ) -> Self {
        let clean_title = sanitize_scrubbed_bounded(&title.into(), MAX_DIALOG_TEXT_BYTES);
        let bar_id = widget_id.saturating_add(0x30_0000);
        Self {
            widget_id,
            body: sanitize_scrubbed_bounded(&body.into(), MAX_DIALOG_TEXT_BYTES),
            actions: ButtonBarModel::new(
                bar_id,
                clean_title.clone(),
                actions,
                ActionListOrientation::Horizontal,
            ),
            title: clean_title,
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
    pub const fn actions(&self) -> &ButtonBarModel {
        &self.actions
    }

    pub fn actions_mut(&mut self) -> &mut ButtonBarModel {
        &mut self.actions
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Reports whether this dialog should render (`open && !safety_sealed`).
    #[must_use]
    pub const fn is_visible(&self, safety_sealed: bool) -> bool {
        self.open && !safety_sealed
    }

    /// Opens the dialog, failing closed when a safety modal is active.
    pub fn open_sheet(&mut self, safety_modal_active: bool) -> bool {
        if safety_modal_active {
            self.open = false;
            return false;
        }
        self.open = true;
        true
    }

    /// Closes the dialog and returns whether it was open.
    pub fn close_sheet(&mut self) -> bool {
        let was_open = self.open;
        self.open = false;
        was_open
    }

    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Reports whether the dialog adapts to a bottom sheet below `SPLIT_COLLAPSE_WIDTH_PX`.
    #[must_use]
    pub const fn is_bottom_sheet(&self, viewport_w: u32) -> bool {
        viewport_w < SPLIT_COLLAPSE_WIDTH_PX
    }
}
