//! Serializable companion widget snapshots for M3b Batch 12 `srx-kit` models.

use crate::widgets::MobileSurfaceForm;
use serde::{Deserialize, Serialize};
use srx_kit::{
    BentoGridModel, ComparisonMatrixModel, ComparisonMode, GaugeTone, IslandCtaCardModel,
    PipelineFlowDiagramModel, RadialGaugeStripModel,
};

const fn tone_name(tone: GaugeTone) -> &'static str {
    match tone {
        GaugeTone::Ok => "ok",
        GaugeTone::Info => "info",
        GaugeTone::Warn => "warn",
        GaugeTone::Danger => "danger",
        GaugeTone::Accent => "accent",
    }
}

const fn mode_name(mode: ComparisonMode) -> &'static str {
    match mode {
        ComparisonMode::Split => "split",
        ComparisonMode::Baseline => "baseline",
        ComparisonMode::Native => "native",
    }
}

/// One metric inside [`MobileRadialGaugeStripView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileGaugeMetricView {
    pub id: u64,
    pub value: String,
    pub label: String,
    pub status: String,
    pub pct: u8,
    pub tone: String,
    pub tone_tag: String,
}

/// Serializable radial gauge strip snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileRadialGaugeStripView {
    pub id: String,
    pub label: String,
    pub metrics: Vec<MobileGaugeMetricView>,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileRadialGaugeStripView {
    /// Projects a [`RadialGaugeStripModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &RadialGaugeStripModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let metrics = model
            .metrics()
            .iter()
            .map(|m| MobileGaugeMetricView {
                id: m.id,
                value: m.value.clone(),
                label: m.label.clone(),
                status: m.status.clone(),
                pct: m.pct,
                tone: tone_name(m.tone).to_owned(),
                tone_tag: m.tone.tag().to_owned(),
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            metrics,
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One spotlight card inside [`MobileBentoGridView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileBentoCardView {
    pub id: u64,
    pub span: u8,
    pub eyebrow: String,
    pub title: String,
    pub body: String,
    pub foot: Option<String>,
    pub href: Option<String>,
    pub tone: String,
    pub tone_tag: String,
    pub active: bool,
}

/// Serializable bento card grid snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileBentoGridView {
    pub id: String,
    pub label: String,
    pub cards: Vec<MobileBentoCardView>,
    pub active_index: usize,
    pub focused: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileBentoGridView {
    /// Projects a [`BentoGridModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &BentoGridModel,
        max_cards: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let cards = model
            .cards()
            .iter()
            .take(max_cards.max(1))
            .enumerate()
            .map(|(idx, c)| MobileBentoCardView {
                id: c.id,
                span: c.span,
                eyebrow: c.eyebrow.clone(),
                title: c.title.clone(),
                body: c.body.clone(),
                foot: c.foot.clone(),
                href: c.href.clone(),
                tone: tone_name(c.tone).to_owned(),
                tone_tag: c.tone.tag().to_owned(),
                active: idx == model.active_index(),
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            cards,
            active_index: model.active_index(),
            focused: model.is_focused(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One metric row inside [`MobileComparisonMatrixView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileComparisonRowView {
    pub id: u64,
    pub metric: String,
    pub baseline_label: String,
    pub baseline_pct: u8,
    pub native_label: String,
    pub native_pct: u8,
    pub delta: String,
    pub tone: String,
    pub tone_tag: String,
}

/// Serializable comparison matrix snapshot (hides `evidence_body` when closed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileComparisonMatrixView {
    pub id: String,
    pub label: String,
    pub baseline_name: String,
    pub native_name: String,
    pub mode: String,
    pub rows: Vec<MobileComparisonRowView>,
    pub evidence_summary: Option<String>,
    pub evidence_body: Option<String>,
    pub evidence_open: bool,
    pub focused: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileComparisonMatrixView {
    /// Projects a [`ComparisonMatrixModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &ComparisonMatrixModel,
        max_rows: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let rows = model
            .rows()
            .iter()
            .take(max_rows.max(1))
            .map(|r| MobileComparisonRowView {
                id: r.id,
                metric: r.metric.clone(),
                baseline_label: r.baseline_label.clone(),
                baseline_pct: r.baseline_pct,
                native_label: r.native_label.clone(),
                native_pct: r.native_pct,
                delta: r.delta.clone(),
                tone: tone_name(r.tone).to_owned(),
                tone_tag: r.tone.tag().to_owned(),
            })
            .collect();
        let evidence_open = model.is_evidence_open();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            baseline_name: model.baseline_name().to_owned(),
            native_name: model.native_name().to_owned(),
            mode: mode_name(model.mode()).to_owned(),
            rows,
            evidence_summary: model.evidence_summary().map(str::to_owned),
            evidence_body: if evidence_open {
                model.evidence_body().map(str::to_owned)
            } else {
                None
            },
            evidence_open,
            focused: model.is_focused(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One badge inside [`MobileIslandCtaCardView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileCtaBadgeView {
    pub label: String,
    pub tone: String,
    pub tone_tag: String,
}

/// Serializable island CTA card snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileIslandCtaCardView {
    pub id: String,
    pub eyebrow: String,
    pub title: String,
    pub body: String,
    pub primary_label: String,
    pub primary_href: Option<String>,
    pub secondary_label: Option<String>,
    pub secondary_href: Option<String>,
    pub badges: Vec<MobileCtaBadgeView>,
    pub active_action: usize,
    pub focused: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileIslandCtaCardView {
    /// Projects an [`IslandCtaCardModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &IslandCtaCardModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let badges = model
            .badges()
            .iter()
            .map(|b| MobileCtaBadgeView {
                label: b.label.clone(),
                tone: tone_name(b.tone).to_owned(),
                tone_tag: b.tone.tag().to_owned(),
            })
            .collect();
        Self {
            id: id.into(),
            eyebrow: model.eyebrow().to_owned(),
            title: model.title().to_owned(),
            body: model.body().to_owned(),
            primary_label: model.primary_label().to_owned(),
            primary_href: model.primary_href().map(str::to_owned),
            secondary_label: model.secondary_label().map(str::to_owned),
            secondary_href: model.secondary_href().map(str::to_owned),
            badges,
            active_action: model.active_action(),
            focused: model.is_focused(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One stage inside [`MobilePipelineFlowDiagramView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobilePipelineStageView {
    pub id: u64,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub tone: String,
    pub tone_tag: String,
    pub active: bool,
}

/// Serializable pipeline flow diagram snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobilePipelineFlowDiagramView {
    pub id: String,
    pub label: String,
    pub stages: Vec<MobilePipelineStageView>,
    pub active_index: usize,
    pub focused: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobilePipelineFlowDiagramView {
    /// Projects a [`PipelineFlowDiagramModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &PipelineFlowDiagramModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let stages = model
            .stages()
            .iter()
            .enumerate()
            .map(|(idx, s)| MobilePipelineStageView {
                id: s.id,
                eyebrow: s.eyebrow.clone(),
                title: s.title.clone(),
                subtitle: s.subtitle.clone(),
                tone: tone_name(s.tone).to_owned(),
                tone_tag: s.tone.tag().to_owned(),
                active: idx == model.active_index(),
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            stages,
            active_index: model.active_index(),
            focused: model.is_focused(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{BentoCard, ComparisonRow, CtaBadge, GaugeMetric, PipelineStage};

    #[test]
    fn batch12_snapshots_enforce_evidence_privacy_href_validation_and_targets() {
        let phone = MobileSurfaceForm::Phone;
        let tv = MobileSurfaceForm::Tv10ft;

        let strip = RadialGaugeStripModel::new(
            1,
            "Gauges",
            vec![GaugeMetric::new(
                1,
                "4 ms",
                "Frame",
                "OK",
                50,
                GaugeTone::Ok,
            )],
        );
        let strip_view = MobileRadialGaugeStripView::from_model("g", &strip, tv);
        assert!(strip_view.read_only);
        assert_eq!(strip_view.min_target_pt, 64);

        let grid = BentoGridModel::new(
            2,
            "Bento",
            vec![
                BentoCard::new(1, 6, "Core", "Safe", "Body", GaugeTone::Accent)
                    .with_href("javascript:alert(1)"),
            ],
        );
        let grid_view = MobileBentoGridView::from_model("b", &grid, 2, phone);
        assert!(grid_view.cards[0].href.is_none());
        assert_eq!(grid_view.min_target_pt, 44);
        assert!(!grid_view.read_only);

        let mut matrix = ComparisonMatrixModel::new(
            3,
            "Compare",
            "Old",
            "New",
            vec![ComparisonRow::new(
                1,
                "Size",
                "10",
                80,
                "2",
                20,
                "-80%",
                GaugeTone::Ok,
            )],
        )
        .with_evidence("Summary", "SECRET-EVIDENCE");
        let closed_view = MobileComparisonMatrixView::from_model("m", &matrix, 2, phone);
        assert!(closed_view.evidence_body.is_none());
        matrix.toggle_evidence();
        let open_view = MobileComparisonMatrixView::from_model("m", &matrix, 2, tv);
        assert_eq!(open_view.evidence_body.as_deref(), Some("SECRET-EVIDENCE"));

        let cta = IslandCtaCardModel::new(4, "E", "T", "B", "P", "https://docs.sharbh.dev")
            .with_secondary("Bad", "javascript:alert(1)")
            .with_badges(vec![CtaBadge::new("Apache-2.0", GaugeTone::Ok)]);
        let cta_view = MobileIslandCtaCardView::from_model("c", &cta, phone);
        let cta_json = serde_json::to_string(&cta_view).unwrap_or_default();
        assert!(cta_json.contains("\"secondary_href\":null"));
        let roundtrip: MobileIslandCtaCardView =
            serde_json::from_str(&cta_json).unwrap_or_else(|e| panic!("roundtrip failed: {e}"));
        assert_eq!(roundtrip, cta_view);

        let pipe = PipelineFlowDiagramModel::new(
            5,
            "Pipe",
            vec![PipelineStage::new(1, "01", "Plan", "DAG", GaugeTone::Info)],
        );
        let pipe_view = MobilePipelineFlowDiagramView::from_model("p", &pipe, tv);
        assert!(pipe_view.stages[0].active);
        assert!(pipe_view.read_only);
    }
}
