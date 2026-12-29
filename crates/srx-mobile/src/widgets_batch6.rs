//! Serializable companion widget snapshots for M3b Batch 6 `srx-kit` models.

use crate::widgets::MobileSurfaceForm;
use serde::{Deserialize, Serialize};
use srx_kit::{
    EmptyStateCardModel, SearchFilterBarModel, SplitDividerModel, SplitTabOrientation,
    StepperWizardModel, TabPanelContainerModel, ToastSeverity, WizardOrientation,
};

const fn severity_name(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Pass => "pass",
        ToastSeverity::Warn => "warn",
        ToastSeverity::Fail => "fail",
        ToastSeverity::Info => "info",
    }
}

/// Serializable split divider snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileSplitDividerView {
    pub id: String,
    pub label: String,
    pub orientation: String,
    pub ratio_bp: u16,
    pub gap_px: u32,
    pub step_bp: u16,
    pub dragging: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileSplitDividerView {
    /// Projects a [`SplitDividerModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &SplitDividerModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let orientation = match model.orientation() {
            SplitTabOrientation::Row => "row",
            SplitTabOrientation::Column => "column",
        };
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            orientation: orientation.to_owned(),
            ratio_bp: model.effective_ratio_bp(),
            gap_px: model.gap_px(),
            step_bp: model.step_bp(),
            dragging: model.is_dragging(),
            disabled: model.is_disabled() || form.is_read_only(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// Serializable search/filter bar snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileSearchFilterBarView {
    pub id: String,
    pub label: String,
    pub placeholder: String,
    pub query: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub match_index: u32,
    pub match_count: u32,
    pub visible: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileSearchFilterBarView {
    /// Projects a [`SearchFilterBarModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &SearchFilterBarModel,
        form: MobileSurfaceForm,
    ) -> Self {
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            placeholder: model.placeholder().to_owned(),
            query: model.query().to_owned(),
            case_sensitive: model.case_sensitive(),
            whole_word: model.whole_word(),
            match_index: model.match_index(),
            match_count: model.match_count(),
            visible: !model.is_dismissed(),
            disabled: model.is_disabled() || form.is_read_only(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// Serializable empty-state card snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileEmptyStateCardView {
    pub id: String,
    pub severity: String,
    pub title: String,
    pub body: String,
    pub action_label: Option<String>,
    pub action_disabled: bool,
    pub can_activate: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileEmptyStateCardView {
    /// Projects an [`EmptyStateCardModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &EmptyStateCardModel,
        form: MobileSurfaceForm,
    ) -> Self {
        Self {
            id: id.into(),
            severity: severity_name(model.severity()).to_owned(),
            title: model.title().to_owned(),
            body: model.body().to_owned(),
            action_label: model.action_label().map(str::to_owned),
            action_disabled: model.is_action_disabled() || form.is_read_only(),
            can_activate: model.can_activate() && !form.is_read_only(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One tab header inside [`MobileTabPanelContainerView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileTabPanelPageView {
    pub id: u64,
    pub label: String,
    pub marker: String,
    pub selected: bool,
    pub disabled: bool,
    pub min_target_pt: u16,
}

/// Serializable tab panel container snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileTabPanelContainerView {
    pub id: String,
    pub label: String,
    pub active_index: usize,
    pub pages: Vec<MobileTabPanelPageView>,
    pub visible_lines: Vec<String>,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileTabPanelContainerView {
    /// Projects a [`TabPanelContainerModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &TabPanelContainerModel,
        max_rows: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let min_target_pt = form.min_target_pt();
        let active = model.active_index();
        let pages = model
            .pages()
            .iter()
            .enumerate()
            .map(|(idx, page)| {
                let is_sel = idx == active;
                MobileTabPanelPageView {
                    id: page.tab.id,
                    label: page.tab.label.clone(),
                    marker: page.format_marker(is_sel),
                    selected: is_sel,
                    disabled: page.tab.disabled,
                    min_target_pt,
                }
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            active_index: active,
            pages,
            visible_lines: model.visible_lines(max_rows).to_vec(),
            read_only: form.is_read_only(),
            min_target_pt,
        }
    }
}

/// One step inside [`MobileStepperWizardView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileWizardStepView {
    pub id: u64,
    pub label: String,
    pub detail: String,
    pub marker: String,
    pub row_text: String,
    pub active: bool,
    pub disabled: bool,
}

/// Serializable stepper wizard snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileStepperWizardView {
    pub id: String,
    pub label: String,
    pub horizontal: bool,
    pub active_index: usize,
    pub steps: Vec<MobileWizardStepView>,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileStepperWizardView {
    /// Projects a [`StepperWizardModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &StepperWizardModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let active = model.active_index();
        let steps = model
            .steps()
            .iter()
            .enumerate()
            .map(|(idx, step)| MobileWizardStepView {
                id: step.id,
                label: step.label.clone(),
                detail: step.detail.clone(),
                marker: step.status.marker().to_owned(),
                row_text: step.format_row(),
                active: idx == active,
                disabled: step.disabled,
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            horizontal: model.orientation() == WizardOrientation::Horizontal,
            active_index: active,
            steps,
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{TabPanelPage, WizardStep, WizardStepStatus};

    #[test]
    fn batch6_snapshots_serialize_and_enforce_targets_and_dismissal() {
        let phone = MobileSurfaceForm::Phone;
        let tv = MobileSurfaceForm::Tv10ft;

        let divider = SplitDividerModel::new(1, "Split", SplitTabOrientation::Row, 5_000, 4);
        let phone_div = MobileSplitDividerView::from_model("split", &divider, phone);
        let tv_div = MobileSplitDividerView::from_model("split", &divider, tv);
        assert_eq!(phone_div.min_target_pt, 44);
        assert!(!phone_div.read_only);
        assert_eq!(tv_div.min_target_pt, 64);
        assert!(tv_div.disabled);

        let mut search = SearchFilterBarModel::new(2, "Find", "Query")
            .with_query("abc")
            .with_matches(1, 2);
        let visible_search = MobileSearchFilterBarView::from_model("find", &search, phone);
        assert!(visible_search.visible);
        assert!(search.handle_escape());
        assert!(search.handle_escape());
        let hidden_search = MobileSearchFilterBarView::from_model("find", &search, phone);
        assert!(!hidden_search.visible);

        let empty =
            EmptyStateCardModel::new(3, ToastSeverity::Info, "None", "Empty.").with_action("Reset");
        let phone_empty = MobileEmptyStateCardView::from_model("empty", &empty, phone);
        let tv_empty = MobileEmptyStateCardView::from_model("empty", &empty, tv);
        assert!(phone_empty.can_activate);
        assert!(!tv_empty.can_activate);
        assert!(tv_empty.action_disabled);

        let panel = TabPanelContainerModel::new(
            4,
            "Panels",
            vec![TabPanelPage::new(1, "Main", vec!["row1".to_owned()])],
        );
        let panel_view = MobileTabPanelContainerView::from_model("panels", &panel, 4, phone);
        assert_eq!(panel_view.visible_lines, vec!["row1"]);

        let wizard = StepperWizardModel::new(
            5,
            "Steps",
            vec![WizardStep::new(1, "Plan", "Draft").with_status(WizardStepStatus::Active)],
        );
        let wiz_view = MobileStepperWizardView::from_model("wiz", &wizard, tv);
        assert!(wiz_view.horizontal);
        assert!(wiz_view.read_only);

        for res in [
            serde_json::to_string(&phone_div),
            serde_json::to_string(&visible_search),
            serde_json::to_string(&phone_empty),
            serde_json::to_string(&panel_view),
            serde_json::to_string(&wiz_view),
        ] {
            match res {
                Ok(json) => assert!(!json.is_empty()),
                Err(e) => panic!("serialize failed: {e}"),
            }
        }
    }
}
