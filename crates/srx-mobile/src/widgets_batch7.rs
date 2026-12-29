//! Serializable companion widget snapshots for M3b Batch 7 `srx-kit` models.

use crate::widgets::MobileSurfaceForm;
use serde::{Deserialize, Serialize};
use srx_kit::{
    CalendarGridModel, ColorSwatchPickerModel, DrawerEdge, DrawerSheetModel, KanbanBoardModel,
    TerminalLineKind, TerminalPaneModel, days_in_month, weekday_sun0,
};

const fn drawer_edge_name(edge: DrawerEdge) -> &'static str {
    match edge {
        DrawerEdge::Left => "left",
        DrawerEdge::Right => "right",
        DrawerEdge::Bottom => "bottom",
    }
}

const fn line_kind_name(kind: TerminalLineKind) -> &'static str {
    match kind {
        TerminalLineKind::Output => "output",
        TerminalLineKind::Command => "command",
        TerminalLineKind::Error => "error",
    }
}

/// One swatch entry inside [`MobileColorSwatchPickerView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileColorSwatchView {
    pub id: u64,
    pub label: String,
    pub hex_rgb: String,
    pub marker: String,
    pub selected: bool,
    pub disabled: bool,
    pub min_target_pt: u16,
}

/// Serializable color swatch picker snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileColorSwatchPickerView {
    pub id: String,
    pub label: String,
    pub columns: usize,
    pub swatches: Vec<MobileColorSwatchView>,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileColorSwatchPickerView {
    /// Projects a [`ColorSwatchPickerModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &ColorSwatchPickerModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let min_target_pt = form.min_target_pt();
        let selected = model.selected_index();
        let swatches = model
            .swatches()
            .iter()
            .enumerate()
            .map(|(idx, sw)| {
                let is_sel = selected == Some(idx);
                MobileColorSwatchView {
                    id: sw.id,
                    label: sw.label.clone(),
                    hex_rgb: sw.hex_rgb(),
                    marker: sw.format_marker(is_sel),
                    selected: is_sel,
                    disabled: sw.disabled,
                    min_target_pt,
                }
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            columns: model.columns(),
            swatches,
            read_only: form.is_read_only(),
            min_target_pt,
        }
    }
}

/// Serializable month calendar snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileCalendarGridView {
    pub id: String,
    pub label: String,
    pub selected_iso: String,
    pub focused_iso: String,
    pub view_year: u16,
    pub view_month: u8,
    pub days_in_month: u8,
    pub first_weekday_sun0: u8,
    pub disabled: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileCalendarGridView {
    /// Projects a [`CalendarGridModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &CalendarGridModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let view_year = model.view_year();
        let view_month = model.view_month();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            selected_iso: model.selected().format_iso(),
            focused_iso: model.focused_date().format_iso(),
            view_year,
            view_month,
            days_in_month: days_in_month(view_year, view_month),
            first_weekday_sun0: weekday_sun0(view_year, view_month, 1),
            disabled: model.is_disabled() || form.is_read_only(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// Serializable non-modal drawer sheet snapshot; collapses when closed or `safety_sealed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileDrawerSheetView {
    pub id: String,
    pub edge: String,
    pub visible: bool,
    pub title: String,
    pub lines: Vec<String>,
    pub action_label: Option<String>,
    pub dismissible: bool,
    pub safety_sealed: bool,
    pub read_only: bool,
}

impl MobileDrawerSheetView {
    /// Projects a [`DrawerSheetModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &DrawerSheetModel,
        max_rows: usize,
        safety_sealed: bool,
        form: MobileSurfaceForm,
    ) -> Self {
        let visible = model.is_open() && !safety_sealed;
        Self {
            id: id.into(),
            edge: drawer_edge_name(model.edge()).to_owned(),
            visible,
            title: if visible {
                model.title().to_owned()
            } else {
                String::new()
            },
            lines: if visible {
                model.visible_lines(max_rows).to_vec()
            } else {
                Vec::new()
            },
            action_label: if visible {
                model.action_label().map(str::to_owned)
            } else {
                None
            },
            dismissible: model.is_dismissible() && !form.is_read_only(),
            safety_sealed,
            read_only: form.is_read_only(),
        }
    }
}

/// One card inside [`MobileKanbanColumnView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileKanbanCardView {
    pub id: u64,
    pub title: String,
    pub priority_tag: String,
    pub row_text: String,
    pub active: bool,
    pub disabled: bool,
    pub min_target_pt: u16,
}

/// One column inside [`MobileKanbanBoardView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileKanbanColumnView {
    pub id: u64,
    pub title: String,
    pub cards: Vec<MobileKanbanCardView>,
}

/// Serializable Kanban board snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileKanbanBoardView {
    pub id: String,
    pub label: String,
    pub active_column: usize,
    pub active_card: usize,
    pub columns: Vec<MobileKanbanColumnView>,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileKanbanBoardView {
    /// Projects a [`KanbanBoardModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &KanbanBoardModel,
        max_cards_per_col: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let min_target_pt = form.min_target_pt();
        let active_column = model.active_column();
        let active_card = model.active_card();
        let columns = model
            .columns()
            .iter()
            .enumerate()
            .map(|(c_idx, col)| MobileKanbanColumnView {
                id: col.id,
                title: col.title.clone(),
                cards: col
                    .cards
                    .iter()
                    .take(max_cards_per_col)
                    .enumerate()
                    .map(|(card_idx, card)| {
                        let active = c_idx == active_column && card_idx == active_card;
                        MobileKanbanCardView {
                            id: card.id,
                            title: card.title.clone(),
                            priority_tag: card.priority.tag().to_owned(),
                            row_text: card.format_row(active),
                            active,
                            disabled: card.disabled,
                            min_target_pt,
                        }
                    })
                    .collect(),
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            active_column,
            active_card,
            columns,
            read_only: form.is_read_only(),
            min_target_pt,
        }
    }
}

/// One row inside [`MobileTerminalPaneView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileTerminalLineView {
    pub id: u64,
    pub kind: String,
    pub row_text: String,
}

/// Serializable terminal scrollback pane snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileTerminalPaneView {
    pub id: String,
    pub label: String,
    pub follow_tail: bool,
    pub scroll_row: usize,
    pub lines: Vec<MobileTerminalLineView>,
    pub read_only: bool,
}

impl MobileTerminalPaneView {
    /// Projects a [`TerminalPaneModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &TerminalPaneModel,
        max_rows: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let lines = model
            .visible_lines(max_rows)
            .into_iter()
            .map(|entry| MobileTerminalLineView {
                id: entry.id,
                kind: line_kind_name(entry.kind).to_owned(),
                row_text: entry.format_row(),
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            follow_tail: model.follow_tail(),
            scroll_row: model.scroll_row(),
            lines,
            read_only: form.is_read_only(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{
        CalendarDate, ColorSwatch, KanbanCard, KanbanColumn, KanbanPriority, TerminalLine,
    };

    #[test]
    fn batch7_snapshots_serialize_and_enforce_targets_and_safety_seal() {
        let phone = MobileSurfaceForm::Phone;
        let tv = MobileSurfaceForm::Tv10ft;

        let picker = ColorSwatchPickerModel::new(
            1,
            "Swatches",
            vec![ColorSwatch::new(1, "Rust", 0xFFD9_532F)],
            2,
        )
        .with_selected(0);
        let sw_phone = MobileColorSwatchPickerView::from_model("sw", &picker, phone);
        assert_eq!(sw_phone.min_target_pt, 44);
        assert_eq!(sw_phone.swatches[0].hex_rgb, "#D9532F");

        let cal = CalendarGridModel::new(2, "Cal", CalendarDate::new(2026, 12, 29));
        let cal_tv = MobileCalendarGridView::from_model("cal", &cal, tv);
        assert_eq!(cal_tv.selected_iso, "2026-12-29");
        assert!(cal_tv.disabled);
        assert_eq!(cal_tv.min_target_pt, 64);

        let drawer = DrawerSheetModel::new(
            3,
            DrawerEdge::Right,
            "Drawer",
            vec!["row".to_owned()],
            300,
            true,
        )
        .with_action("Close");
        let open_d = MobileDrawerSheetView::from_model("d", &drawer, 4, false, phone);
        let sealed_d = MobileDrawerSheetView::from_model("d", &drawer, 4, true, phone);
        assert!(open_d.visible);
        assert!(open_d.dismissible);
        assert!(!sealed_d.visible);
        assert!(sealed_d.lines.is_empty());
        assert!(!MobileDrawerSheetView::from_model("d", &drawer, 4, false, tv).dismissible);

        let board = KanbanBoardModel::new(
            4,
            "Board",
            vec![KanbanColumn::new(
                1,
                "TODO",
                vec![KanbanCard::new(1, "Fix", KanbanPriority::P0)],
            )],
        );
        let board_view = MobileKanbanBoardView::from_model("b", &board, 4, phone);
        assert_eq!(board_view.columns[0].cards[0].priority_tag, "[P0]");

        let mut term = TerminalPaneModel::new(5, "Term");
        term.push_line(TerminalLine::new(1, TerminalLineKind::Command, "ls"));
        let term_view = MobileTerminalPaneView::from_model("t", &term, 4, tv);
        assert!(term_view.read_only);
        assert_eq!(term_view.lines[0].kind, "command");

        for res in [
            serde_json::to_string(&sw_phone),
            serde_json::to_string(&cal_tv),
            serde_json::to_string(&open_d),
            serde_json::to_string(&board_view),
            serde_json::to_string(&term_view),
        ] {
            match res {
                Ok(json) => assert!(!json.is_empty()),
                Err(e) => panic!("serialize failed: {e}"),
            }
        }
    }
}
