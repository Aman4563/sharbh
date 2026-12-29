//! Code-level Prangri M3B Batch 11 composite models (`73/73` catalog parity).
//!
//! Pure Rust, `#![forbid(unsafe_code)]`, `wasm32`-clean, and zero Cargo edge into `./prangri/`.

use std::collections::BTreeSet;

use crate::controls::sanitize_scrubbed_bounded;

/// Hard upper bound on JSON tree nodes retained inside one [`JsonTreeInspectorModel`].
pub const MAX_JSON_NODES: usize = 512;

/// Hard upper bound on nesting depth rendered inside [`JsonTreeInspectorModel`].
pub const MAX_JSON_DEPTH: u8 = 16;

/// Hard upper bound on UTF-8 bytes retained for JSON keys, values, and labels.
pub const MAX_JSON_TEXT_BYTES: usize = 160;

/// Hard upper bound on combined items across both columns of [`TransferListModel`].
pub const MAX_TRANSFER_ITEMS: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for transfer item and widget labels.
pub const MAX_TRANSFER_LABEL_BYTES: usize = 64;

/// Non-color JSON value kind badge for [`JsonTreeNode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum JsonValueKind {
    #[default]
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

impl JsonValueKind {
    /// Returns the non-color ASCII tag for this JSON value kind.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Null => "[NUL]",
            Self::Bool => "[BOL]",
            Self::Number => "[NUM]",
            Self::String => "[STR]",
            Self::Array => "[ARR]",
            Self::Object => "[OBJ]",
        }
    }

    /// Reports whether this kind represents a collapsible container.
    #[must_use]
    pub const fn is_container(self) -> bool {
        matches!(self, Self::Array | Self::Object)
    }
}

/// Single node inside [`JsonTreeInspectorModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonTreeNode {
    pub id: u64,
    pub parent: Option<usize>,
    pub depth: u8,
    pub key: String,
    pub kind: JsonValueKind,
    pub value: String,
    pub expanded: bool,
}

impl JsonTreeNode {
    /// Creates a sanitized leaf JSON node.
    #[must_use]
    pub fn leaf(
        id: u64,
        parent: Option<usize>,
        depth: u8,
        key: impl Into<String>,
        kind: JsonValueKind,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id,
            parent,
            depth: depth.min(MAX_JSON_DEPTH),
            key: sanitize_scrubbed_bounded(&key.into(), MAX_JSON_TEXT_BYTES),
            kind,
            value: sanitize_scrubbed_bounded(&value.into(), MAX_JSON_TEXT_BYTES),
            expanded: false,
        }
    }

    /// Creates a sanitized container (`Array`/`Object`) JSON node.
    #[must_use]
    pub fn container(
        id: u64,
        parent: Option<usize>,
        depth: u8,
        key: impl Into<String>,
        kind: JsonValueKind,
        expanded: bool,
    ) -> Self {
        Self {
            id,
            parent,
            depth: depth.min(MAX_JSON_DEPTH),
            key: sanitize_scrubbed_bounded(&key.into(), MAX_JSON_TEXT_BYTES),
            kind,
            value: String::new(),
            expanded,
        }
    }

    /// Formats this node with depth indent and non-color ASCII kind badge.
    #[must_use]
    pub fn format_row(&self) -> String {
        let indent = "  ".repeat(usize::from(self.depth.min(MAX_JSON_DEPTH)));
        if self.kind.is_container() {
            let marker = if self.expanded { "[v]" } else { "[>]" };
            format!("{indent}{marker} {} {}", self.kind.tag(), self.key)
        } else {
            format!("{indent}{} {}: {}", self.kind.tag(), self.key, self.value)
        }
    }
}

/// Cycle-safe virtualized JSON/TOML tree viewer (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonTreeInspectorModel {
    widget_id: u64,
    label: String,
    nodes: Vec<JsonTreeNode>,
    active: usize,
    scroll_row: usize,
    focused: bool,
}

impl JsonTreeInspectorModel {
    /// Creates a [`JsonTreeInspectorModel`] capped at `MAX_JSON_NODES` with clamped depth.
    #[must_use]
    pub fn new(widget_id: u64, label: impl Into<String>, mut nodes: Vec<JsonTreeNode>) -> Self {
        nodes.truncate(MAX_JSON_NODES);
        for node in &mut nodes {
            node.depth = node.depth.min(MAX_JSON_DEPTH);
            node.key = sanitize_scrubbed_bounded(&node.key, MAX_JSON_TEXT_BYTES);
            node.value = sanitize_scrubbed_bounded(&node.value, MAX_JSON_TEXT_BYTES);
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_JSON_TEXT_BYTES),
            nodes,
            active: 0,
            scroll_row: 0,
            focused: false,
        }
    }

    /// Computes visible node indices while guarding against parent-index cycles.
    #[must_use]
    pub fn visible_indices(&self) -> Vec<usize> {
        let max_hops = usize::from(MAX_JSON_DEPTH) + 1;
        let mut out = Vec::new();
        for idx in 0..self.nodes.len() {
            let mut cursor = self.nodes[idx].parent;
            let mut hops = 0usize;
            let mut visible = true;
            while let Some(parent_idx) = cursor {
                if parent_idx == idx || parent_idx >= self.nodes.len() || hops >= max_hops {
                    visible = false;
                    break;
                }
                let parent = &self.nodes[parent_idx];
                if !parent.kind.is_container() || !parent.expanded {
                    visible = false;
                    break;
                }
                cursor = parent.parent;
                hops += 1;
            }
            if visible {
                out.push(idx);
            }
        }
        out
    }

    /// Toggles expansion of the active visible node if it is a container.
    pub fn toggle_active(&mut self) -> bool {
        let vis = self.visible_indices();
        let Some(&node_idx) = vis.get(self.active) else {
            return false;
        };
        if !self.nodes[node_idx].kind.is_container() {
            return false;
        }
        self.nodes[node_idx].expanded = !self.nodes[node_idx].expanded;
        let next_len = self.visible_indices().len();
        if next_len == 0 {
            self.active = 0;
        } else {
            self.active = self.active.min(next_len - 1);
        }
        true
    }

    /// Moves the active visible row cursor by `delta`.
    pub fn move_active(&mut self, delta: isize) -> bool {
        let vis_len = self.visible_indices().len();
        if vis_len == 0 || delta == 0 {
            return false;
        }
        let max_idx = (vis_len - 1) as isize;
        let next = (self.active as isize)
            .saturating_add(delta)
            .clamp(0, max_idx) as usize;
        if next == self.active {
            return false;
        }
        self.active = next;
        true
    }

    /// Scrolls the visible node window by `delta` rows.
    pub fn scroll_by(&mut self, delta: isize, visible_rows: usize) -> usize {
        let max_scroll = self.visible_indices().len().saturating_sub(visible_rows);
        let next = if delta >= 0 {
            self.scroll_row.saturating_add(delta as usize)
        } else {
            self.scroll_row.saturating_sub(delta.unsigned_abs())
        };
        self.scroll_row = next.min(max_scroll);
        self.scroll_row
    }

    /// Returns the bounded slice of currently visible nodes.
    #[must_use]
    pub fn visible_nodes(&self, visible_rows: usize) -> Vec<&JsonTreeNode> {
        let vis = self.visible_indices();
        let start = self.scroll_row.min(vis.len());
        vis.into_iter()
            .skip(start)
            .take(visible_rows)
            .filter_map(|idx| self.nodes.get(idx))
            .collect()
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

    /// Borrows retained nodes.
    #[must_use]
    pub fn nodes(&self) -> &[JsonTreeNode] {
        &self.nodes
    }

    /// Returns the active visible row index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Returns the current scroll offset in rows.
    #[must_use]
    pub const fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    /// Reports whether the inspector holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}

/// Active column side inside [`TransferListModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransferSide {
    #[default]
    Available,
    Selected,
}

/// Single selectable item inside [`TransferListModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferItem {
    pub id: u64,
    pub label: String,
}

impl TransferItem {
    /// Creates a sanitized [`TransferItem`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TRANSFER_LABEL_BYTES),
        }
    }
}

/// Two-column keyboard-driven item shuttle composite (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferListModel {
    widget_id: u64,
    label: String,
    available: Vec<TransferItem>,
    selected: Vec<TransferItem>,
    active_side: TransferSide,
    active_avail: usize,
    active_sel: usize,
    disabled: bool,
    focused: bool,
}

impl TransferListModel {
    /// Creates a [`TransferListModel`] deduplicating by `id` and capping total items.
    #[must_use]
    pub fn new(
        widget_id: u64,
        label: impl Into<String>,
        available: Vec<TransferItem>,
        selected: Vec<TransferItem>,
    ) -> Self {
        let mut seen = BTreeSet::new();
        let mut clean_avail = Vec::new();
        let mut clean_sel = Vec::new();
        for mut item in available {
            if clean_avail.len() >= MAX_TRANSFER_ITEMS {
                break;
            }
            if seen.insert(item.id) {
                item.label = sanitize_scrubbed_bounded(&item.label, MAX_TRANSFER_LABEL_BYTES);
                clean_avail.push(item);
            }
        }
        for mut item in selected {
            if clean_avail.len() + clean_sel.len() >= MAX_TRANSFER_ITEMS {
                break;
            }
            if seen.insert(item.id) {
                item.label = sanitize_scrubbed_bounded(&item.label, MAX_TRANSFER_LABEL_BYTES);
                clean_sel.push(item);
            }
        }
        Self {
            widget_id,
            label: sanitize_scrubbed_bounded(&label.into(), MAX_TRANSFER_LABEL_BYTES),
            available: clean_avail,
            selected: clean_sel,
            active_side: TransferSide::Available,
            active_avail: 0,
            active_sel: 0,
            disabled: false,
            focused: false,
        }
    }

    /// Disables transfers when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Updates keyboard focus state.
    pub const fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Switches the active column side.
    pub const fn set_active_side(&mut self, side: TransferSide) {
        self.active_side = side;
    }

    /// Moves the active row cursor in the active column.
    pub fn move_active(&mut self, delta: isize) -> bool {
        let (len, cursor) = match self.active_side {
            TransferSide::Available => (self.available.len(), &mut self.active_avail),
            TransferSide::Selected => (self.selected.len(), &mut self.active_sel),
        };
        if len == 0 || delta == 0 {
            return false;
        }
        let max_idx = (len - 1) as isize;
        let next = (*cursor as isize).saturating_add(delta).clamp(0, max_idx) as usize;
        if next == *cursor {
            return false;
        }
        *cursor = next;
        true
    }

    /// Moves the active item to the opposite column unless disabled, returning its `id`.
    pub fn transfer_active(&mut self) -> Option<u64> {
        if self.disabled {
            return None;
        }
        match self.active_side {
            TransferSide::Available => {
                if self.available.is_empty() {
                    return None;
                }
                let idx = self.active_avail.min(self.available.len() - 1);
                let item = self.available.remove(idx);
                let moved_id = item.id;
                self.selected.push(item);
                self.active_avail = if self.available.is_empty() {
                    0
                } else {
                    idx.min(self.available.len() - 1)
                };
                self.active_sel = self.selected.len() - 1;
                Some(moved_id)
            }
            TransferSide::Selected => {
                if self.selected.is_empty() {
                    return None;
                }
                let idx = self.active_sel.min(self.selected.len() - 1);
                let item = self.selected.remove(idx);
                let moved_id = item.id;
                self.available.push(item);
                self.active_sel = if self.selected.is_empty() {
                    0
                } else {
                    idx.min(self.selected.len() - 1)
                };
                self.active_avail = self.available.len() - 1;
                Some(moved_id)
            }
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

    /// Borrows items in the available column.
    #[must_use]
    pub fn available(&self) -> &[TransferItem] {
        &self.available
    }

    /// Borrows items in the selected column.
    #[must_use]
    pub fn selected(&self) -> &[TransferItem] {
        &self.selected
    }

    /// Returns the active column side.
    #[must_use]
    pub const fn active_side(&self) -> TransferSide {
        self.active_side
    }

    /// Returns the active row index inside the active column.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        match self.active_side {
            TransferSide::Available => self.active_avail,
            TransferSide::Selected => self.active_sel,
        }
    }

    /// Reports whether transfers are disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the list holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }
}
