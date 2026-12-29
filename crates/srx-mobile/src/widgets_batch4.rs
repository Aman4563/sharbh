//! Serializable companion widget snapshots for M3b Batch 4 `srx-kit` models.

use crate::widgets::MobileSurfaceForm;
use serde::{Deserialize, Serialize};
use srx_kit::{
    AlertBannerModel, PaginationBarModel, PropertyInspectorModel, RadioGroupModel,
    RadioOrientation, RangeSliderModel, ToastSeverity,
};

const fn severity_name(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Pass => "pass",
        ToastSeverity::Warn => "warn",
        ToastSeverity::Fail => "fail",
        ToastSeverity::Info => "info",
    }
}

/// Serializable range or single-value slider snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileRangeSliderView {
    pub id: String,
    pub label: String,
    pub display: String,
    pub min: i64,
    pub max: i64,
    pub low: i64,
    pub high: i64,
    pub is_range: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileRangeSliderView {
    /// Projects a [`RangeSliderModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &RangeSliderModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let (min, max) = model.bounds_range();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            display: model.format_display(),
            min,
            max,
            low: model.low(),
            high: model.high(),
            is_range: model.is_range(),
            disabled: model.is_disabled(),
            read_only: model.is_read_only() || form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One option inside [`MobileRadioGroupView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileRadioOptionView {
    pub id: u64,
    pub label: String,
    pub marker: String,
    pub selected: bool,
    pub disabled: bool,
    pub min_target_pt: u16,
}

/// Serializable radio group snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileRadioGroupView {
    pub id: String,
    pub label: String,
    pub horizontal: bool,
    pub options: Vec<MobileRadioOptionView>,
    pub read_only: bool,
}

impl MobileRadioGroupView {
    /// Projects a [`RadioGroupModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &RadioGroupModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let min_target_pt = form.min_target_pt();
        let selected = model.selected_index();
        let options = model
            .options()
            .iter()
            .enumerate()
            .map(|(idx, opt)| {
                let is_sel = selected == Some(idx);
                MobileRadioOptionView {
                    id: opt.id,
                    label: opt.label.clone(),
                    marker: opt.format_marker(is_sel),
                    selected: is_sel,
                    disabled: opt.disabled,
                    min_target_pt,
                }
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            horizontal: model.orientation() == RadioOrientation::Horizontal,
            options,
            read_only: form.is_read_only(),
        }
    }
}

/// Serializable pagination bar snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobilePaginationBarView {
    pub id: String,
    pub label: String,
    pub current_page: u32,
    pub total_pages: u32,
    pub formatted_bar: String,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobilePaginationBarView {
    /// Projects a [`PaginationBarModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &PaginationBarModel,
        max_chars: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            current_page: model.current_page(),
            total_pages: model.total_pages(),
            formatted_bar: model.format_bar(max_chars),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One row inside [`MobilePropertyInspectorView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobilePropertyRowView {
    pub id: u64,
    pub section: String,
    pub key: String,
    pub value: String,
    pub read_only: bool,
}

/// Serializable property inspector snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobilePropertyInspectorView {
    pub id: String,
    pub label: String,
    pub rows: Vec<MobilePropertyRowView>,
    pub read_only: bool,
}

impl MobilePropertyInspectorView {
    /// Projects a [`PropertyInspectorModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &PropertyInspectorModel,
        max_rows: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let rows = model
            .visible_entries(max_rows)
            .into_iter()
            .map(|entry| MobilePropertyRowView {
                id: entry.id,
                section: entry.section.clone(),
                key: entry.key.clone(),
                value: entry.value.clone(),
                read_only: entry.read_only || form.is_read_only(),
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            rows,
            read_only: form.is_read_only(),
        }
    }
}

/// Serializable alert banner snapshot (empty banner when dismissed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileAlertBannerView {
    pub id: String,
    pub visible: bool,
    pub severity: String,
    pub banner: String,
    pub action_label: Option<String>,
    pub dismissible: bool,
    pub read_only: bool,
}

impl MobileAlertBannerView {
    /// Projects an [`AlertBannerModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &AlertBannerModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let visible = !model.is_dismissed();
        Self {
            id: id.into(),
            visible,
            severity: severity_name(model.severity()).to_owned(),
            banner: if visible {
                model.format_banner()
            } else {
                String::new()
            },
            action_label: if visible {
                model.action_label().map(str::to_owned)
            } else {
                None
            },
            dismissible: model.is_dismissible() && !form.is_read_only(),
            read_only: form.is_read_only(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{PropertyEntry, RadioOption};

    #[test]
    fn batch4_snapshots_serialize_and_enforce_targets_and_dismissal() {
        let phone = MobileSurfaceForm::Phone;
        let tv = MobileSurfaceForm::Tv10ft;

        let slider = RangeSliderModel::single(1, "Buffer", 5, 50, 5, 20).with_unit("%");
        let phone_slider = MobileRangeSliderView::from_model("buf", &slider, phone);
        let tv_slider = MobileRangeSliderView::from_model("buf", &slider, tv);
        assert_eq!(phone_slider.min_target_pt, 44);
        assert!(!phone_slider.read_only);
        assert_eq!(tv_slider.min_target_pt, 64);
        assert!(tv_slider.read_only);

        let radio = RadioGroupModel::new(
            2,
            "Diff",
            vec![RadioOption::new(1, "unified"), RadioOption::new(2, "split")],
            RadioOrientation::Horizontal,
        )
        .with_selected(0);
        let radio_view = MobileRadioGroupView::from_model("diff", &radio, phone);
        assert!(radio_view.horizontal);
        assert!(radio_view.options[0].selected);

        let pager = PaginationBarModel::new(3, "Catalog", 1, 3);
        let pager_view = MobilePaginationBarView::from_model("cat", &pager, 24, phone);
        assert_eq!(pager_view.total_pages, 3);

        let inspector = PropertyInspectorModel::new(
            4,
            "IDE",
            vec![PropertyEntry::new(1, "LSP", "status", "ready").with_read_only(true)],
        );
        let insp_view = MobilePropertyInspectorView::from_model("ide", &inspector, 8, tv);
        assert_eq!(insp_view.rows.len(), 1);
        assert!(insp_view.rows[0].read_only);

        let mut alert = AlertBannerModel::new(5, ToastSeverity::Warn, "Airgap", "Local only")
            .with_dismissible(true);
        let active = MobileAlertBannerView::from_model("a", &alert, phone);
        assert!(active.visible);
        assert!(active.dismissible);
        assert!(!MobileAlertBannerView::from_model("a", &alert, tv).dismissible);
        assert!(alert.dismiss());
        let dismissed = MobileAlertBannerView::from_model("a", &alert, phone);
        assert!(!dismissed.visible);
        assert!(dismissed.banner.is_empty());

        for res in [
            serde_json::to_string(&phone_slider),
            serde_json::to_string(&radio_view),
            serde_json::to_string(&pager_view),
            serde_json::to_string(&insp_view),
            serde_json::to_string(&active),
        ] {
            match res {
                Ok(json) => assert!(!json.is_empty()),
                Err(e) => panic!("serialize failed: {e}"),
            }
        }
    }
}
