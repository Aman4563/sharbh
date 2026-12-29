//! Serializable companion widget snapshots for M3b Batch 5 `srx-kit` models.

use crate::widgets::MobileSurfaceForm;
use serde::{Deserialize, Serialize};
use srx_kit::{
    ComboboxModel, KpiStatCardModel, SegmentedControlModel, TextAreaModel, ToastSeverity,
    TooltipPopoverModel,
};

const fn severity_name(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Pass => "pass",
        ToastSeverity::Warn => "warn",
        ToastSeverity::Fail => "fail",
        ToastSeverity::Info => "info",
    }
}

/// Serializable multi-line text area snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileTextAreaView {
    pub id: String,
    pub label: String,
    pub placeholder: String,
    pub lines: Vec<String>,
    pub line_count: usize,
    pub total_bytes: usize,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub disabled: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileTextAreaView {
    /// Projects a [`TextAreaModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &TextAreaModel,
        max_rows: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let (cursor_line, cursor_col) = model.cursor();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            placeholder: model.placeholder().to_owned(),
            lines: model.lines().iter().take(max_rows).cloned().collect(),
            line_count: model.line_count(),
            total_bytes: model.total_bytes(),
            cursor_line,
            cursor_col,
            disabled: model.is_disabled(),
            read_only: model.is_read_only() || form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One option inside [`MobileComboboxView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileComboboxOptionView {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
    pub selected: bool,
    pub active: bool,
    pub min_target_pt: u16,
}

/// Serializable filterable combobox snapshot; suppresses dropdown options when `safety_sealed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileComboboxView {
    pub id: String,
    pub label: String,
    pub placeholder: String,
    pub query: String,
    pub open: bool,
    pub selected_index: Option<usize>,
    pub options: Vec<MobileComboboxOptionView>,
    pub safety_sealed: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileComboboxView {
    /// Projects a [`ComboboxModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &ComboboxModel,
        max_rows: usize,
        safety_sealed: bool,
        form: MobileSurfaceForm,
    ) -> Self {
        let min_target_pt = form.min_target_pt();
        let open = model.is_open() && !safety_sealed;
        let options = if safety_sealed {
            Vec::new()
        } else {
            let active = model.active_filtered_index();
            model
                .filtered_indices()
                .iter()
                .take(max_rows)
                .enumerate()
                .filter_map(|(f_idx, &raw_idx)| {
                    model
                        .options()
                        .get(raw_idx)
                        .map(|opt| MobileComboboxOptionView {
                            id: opt.id,
                            label: opt.label.clone(),
                            disabled: opt.disabled,
                            selected: model.selected_index() == Some(raw_idx),
                            active: active == Some(f_idx),
                            min_target_pt,
                        })
                })
                .collect()
        };
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            placeholder: model.placeholder().to_owned(),
            query: model.query().to_owned(),
            open,
            selected_index: model.selected_index(),
            options,
            safety_sealed,
            read_only: form.is_read_only(),
            min_target_pt,
        }
    }
}

/// One segment inside [`MobileSegmentedControlView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileSegmentItemView {
    pub id: u64,
    pub label: String,
    pub marker: String,
    pub selected: bool,
    pub disabled: bool,
    pub min_target_pt: u16,
}

/// Serializable segmented control snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileSegmentedControlView {
    pub id: String,
    pub label: String,
    pub items: Vec<MobileSegmentItemView>,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileSegmentedControlView {
    /// Projects a [`SegmentedControlModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &SegmentedControlModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let min_target_pt = form.min_target_pt();
        let selected = model.selected_index();
        let items = model
            .items()
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                let is_sel = selected == Some(idx);
                MobileSegmentItemView {
                    id: item.id,
                    label: item.label.clone(),
                    marker: item.format_marker(is_sel),
                    selected: is_sel,
                    disabled: item.disabled,
                    min_target_pt,
                }
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            items,
            read_only: form.is_read_only(),
            min_target_pt,
        }
    }
}

/// Serializable Band-1 tooltip popover snapshot; collapses when closed or `safety_sealed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileTooltipPopoverView {
    pub id: String,
    pub visible: bool,
    pub title: String,
    pub body: String,
    pub anchor_x: i32,
    pub anchor_y: i32,
    pub safety_sealed: bool,
    pub read_only: bool,
}

impl MobileTooltipPopoverView {
    /// Projects a [`TooltipPopoverModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &TooltipPopoverModel,
        safety_sealed: bool,
        form: MobileSurfaceForm,
    ) -> Self {
        let visible = model.is_open() && !safety_sealed;
        let (anchor_x, anchor_y) = model.anchor();
        Self {
            id: id.into(),
            visible,
            title: if visible {
                model.title().to_owned()
            } else {
                String::new()
            },
            body: if visible {
                model.body().to_owned()
            } else {
                String::new()
            },
            anchor_x,
            anchor_y,
            safety_sealed,
            read_only: form.is_read_only(),
        }
    }
}

/// Serializable KPI stat card snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileKpiStatCardView {
    pub id: String,
    pub title: String,
    pub value: String,
    pub unit: String,
    pub severity: String,
    pub delta_bps: i32,
    pub delta_label: String,
    pub summary: String,
    pub samples: Vec<u16>,
    pub read_only: bool,
}

impl MobileKpiStatCardView {
    /// Projects a [`KpiStatCardModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &KpiStatCardModel,
        form: MobileSurfaceForm,
    ) -> Self {
        Self {
            id: id.into(),
            title: model.title().to_owned(),
            value: model.value().to_owned(),
            unit: model.unit().to_owned(),
            severity: severity_name(model.severity()).to_owned(),
            delta_bps: model.delta_bps(),
            delta_label: model.format_delta(),
            summary: model.format_summary(),
            samples: model.samples().iter().copied().collect(),
            read_only: form.is_read_only(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{ActionItemModel, SegmentItem};

    #[test]
    fn batch5_snapshots_serialize_and_enforce_targets_and_safety_seal() {
        let phone = MobileSurfaceForm::Phone;
        let tv = MobileSurfaceForm::Tv10ft;

        let area = TextAreaModel::new(1, "Draft", "Body").with_text("line1\nline2");
        let phone_area = MobileTextAreaView::from_model("draft", &area, 8, phone);
        let tv_area = MobileTextAreaView::from_model("draft", &area, 8, tv);
        assert_eq!(phone_area.min_target_pt, 44);
        assert!(!phone_area.read_only);
        assert_eq!(tv_area.min_target_pt, 64);
        assert!(tv_area.read_only);

        let mut combo = ComboboxModel::new(
            2,
            "Model",
            "Select",
            vec![ActionItemModel::new(1, "sonnet", "")],
        )
        .with_selected(0);
        combo.open();
        let open_combo = MobileComboboxView::from_model("model", &combo, 8, false, phone);
        let sealed_combo = MobileComboboxView::from_model("model", &combo, 8, true, phone);
        assert!(open_combo.open);
        assert_eq!(open_combo.options.len(), 1);
        assert!(!sealed_combo.open);
        assert!(sealed_combo.options.is_empty());

        let seg = SegmentedControlModel::new(
            3,
            "Env",
            vec![
                SegmentItem::new(1, "worktree"),
                SegmentItem::new(2, "local"),
            ],
        )
        .with_selected(0);
        let seg_view = MobileSegmentedControlView::from_model("env", &seg, phone);
        assert_eq!(seg_view.min_target_pt, 44);
        assert!(seg_view.items[0].selected);

        let tip = TooltipPopoverModel::new(4, "Hint", "Detail", 4, 8, true);
        let open_tip = MobileTooltipPopoverView::from_model("tip", &tip, false, phone);
        let sealed_tip = MobileTooltipPopoverView::from_model("tip", &tip, true, phone);
        assert!(open_tip.visible);
        assert!(!sealed_tip.visible);
        assert!(sealed_tip.title.is_empty());

        let mut kpi = KpiStatCardModel::new(5, "Spend", "12", ToastSeverity::Pass).with_unit("c");
        kpi.push_sample(2_500);
        let kpi_view = MobileKpiStatCardView::from_model("spend", &kpi, tv);
        assert!(kpi_view.read_only);
        assert_eq!(kpi_view.samples, vec![2_500]);

        for res in [
            serde_json::to_string(&phone_area),
            serde_json::to_string(&open_combo),
            serde_json::to_string(&seg_view),
            serde_json::to_string(&open_tip),
            serde_json::to_string(&kpi_view),
        ] {
            match res {
                Ok(json) => assert!(!json.is_empty()),
                Err(e) => panic!("serialize failed: {e}"),
            }
        }
    }
}
