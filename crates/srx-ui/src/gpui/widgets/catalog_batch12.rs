//! GPUI presenters for code-level Prangri M3B Batch 12 models (`78/78` full catalog parity).

use gpui::{AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use srx_kit::{
    BentoGridModel, ComparisonMatrixModel, ComparisonMode, IslandCtaCardModel,
    PipelineFlowDiagramModel, RadialGaugeStripModel, should_show_focus_ring,
};

use super::controls::ControlStyle;

fn show_ring(style: &ControlStyle) -> bool {
    should_show_focus_ring(
        style.focus_modality,
        style.high_contrast,
        style.tv_10ft,
        false,
    )
}

/// Renders a horizontal [`RadialGaugeStripModel`] with percentage bars and tone tags.
pub fn render_radial_gauge_strip_div(
    id: impl Into<String>,
    model: &RadialGaugeStripModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("radial-gauge-strip:{id}");
    let mut row = div().flex().flex_row().flex_wrap().gap(px(6.0)).min_w_0();

    for m in model.metrics() {
        let fill_pct = f32::from(m.pct) / 100.0;
        let fill_w = (fill_pct * 96.0).max(0.0);
        row = row.child(
            div()
                .flex()
                .flex_col()
                .min_w(px(108.0))
                .p(px(6.0))
                .gap(px(3.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(style.border)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .gap(px(4.0))
                        .child(div().text_color(style.fg).child(m.value.clone()))
                        .child(div().text_color(style.muted).child(m.tone.tag())),
                )
                .child(div().text_color(style.muted).child(m.label.clone()))
                .child(
                    div()
                        .w(px(96.0))
                        .max_w_full()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .bg(style.border)
                        .overflow_hidden()
                        .child(
                            div()
                                .w(px(fill_w))
                                .h(px(4.0))
                                .rounded(px(2.0))
                                .bg(style.accent),
                        ),
                ),
        );
    }

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(4.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(style.border)
        .text_xs()
        .child(div().text_color(style.fg).child(model.label().to_owned()))
        .child(row)
}

/// Renders a [`RadialGaugeStripModel`] element.
pub fn render_radial_gauge_strip(
    id: &'static str,
    model: &RadialGaugeStripModel,
    style: &ControlStyle,
) -> AnyElement {
    render_radial_gauge_strip_div(id, model, style).into_any_element()
}

/// Renders a 12-column [`BentoGridModel`] card grid with tone tags and safe links.
pub fn render_bento_grid_div(
    id: impl Into<String>,
    model: &BentoGridModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("bento-grid:{id}");
    let ring = model.is_focused() && show_ring(style);
    let mut grid = div().flex().flex_row().flex_wrap().gap(px(6.0)).min_w_0();

    for (idx, card) in model.cards().iter().enumerate() {
        let active = model.is_focused() && idx == model.active_index();
        let mut cell = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(140.0))
            .p(px(6.0))
            .gap(px(2.0))
            .rounded(px(3.0))
            .border_1()
            .border_color(if active { style.accent } else { style.border })
            .child(div().text_color(style.muted).child(format!(
                "{} {} ({}c)",
                card.tone.tag(),
                card.eyebrow,
                card.span
            )))
            .child(div().text_color(style.fg).child(card.title.clone()))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(style.muted)
                    .child(card.body.clone()),
            );
        if let Some(foot) = &card.foot {
            cell = cell.child(div().text_color(style.muted).child(foot.clone()));
        }
        grid = grid.child(cell);
    }

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(4.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(div().text_color(style.fg).child(model.label().to_owned()))
        .child(grid)
}

/// Renders a [`BentoGridModel`] element.
pub fn render_bento_grid(
    id: &'static str,
    model: &BentoGridModel,
    style: &ControlStyle,
) -> AnyElement {
    render_bento_grid_div(id, model, style).into_any_element()
}

/// Renders a three-mode [`ComparisonMatrixModel`] with optional evidence readout.
pub fn render_comparison_matrix_div(
    id: impl Into<String>,
    model: &ComparisonMatrixModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("comparison-matrix:{id}");
    let ring = model.is_focused() && show_ring(style);
    let mode_tag = match model.mode() {
        ComparisonMode::Split => "[Split]",
        ComparisonMode::Baseline => "[Baseline]",
        ComparisonMode::Native => "[Native]",
    };

    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(3.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .gap(px(6.0))
                .child(div().text_color(style.fg).child(model.label().to_owned()))
                .child(div().text_color(style.muted).child(mode_tag)),
        );

    for row in model.rows() {
        let summary = match model.mode() {
            ComparisonMode::Split => format!(
                "{} {} ({}) vs {} ({}) {}",
                row.tone.tag(),
                model.baseline_name(),
                row.baseline_label,
                model.native_name(),
                row.native_label,
                row.delta
            ),
            ComparisonMode::Baseline => format!("{} {}", row.tone.tag(), row.baseline_label),
            ComparisonMode::Native => format!("{} {}", row.tone.tag(), row.native_label),
        };
        root = root.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .justify_between()
                .gap(px(6.0))
                .child(div().text_color(style.fg).child(row.metric.clone()))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(style.muted)
                        .child(summary),
                ),
        );
    }

    if model.is_evidence_open()
        && let Some(body) = model.evidence_body()
    {
        root = root.child(div().text_color(style.muted).child(body.to_owned()));
    }
    root
}

/// Renders a [`ComparisonMatrixModel`] element.
pub fn render_comparison_matrix(
    id: &'static str,
    model: &ComparisonMatrixModel,
    style: &ControlStyle,
) -> AnyElement {
    render_comparison_matrix_div(id, model, style).into_any_element()
}

/// Renders a framed [`IslandCtaCardModel`] with badges and safe action readouts.
pub fn render_island_cta_card_div(
    id: impl Into<String>,
    model: &IslandCtaCardModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("island-cta-card:{id}");
    let ring = model.is_focused() && show_ring(style);

    let mut actions = div().flex().flex_row().flex_wrap().gap(px(6.0)).child(
        div()
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(3.0))
            .border_1()
            .border_color(
                if model.primary_href().is_some() && model.active_action() == 0 {
                    style.accent
                } else {
                    style.border
                },
            )
            .text_color(if model.primary_href().is_some() {
                style.fg
            } else {
                style.muted
            })
            .child(if model.primary_href().is_some() {
                format!("[{}]", model.primary_label())
            } else {
                format!("[{}] [BLOCKED]", model.primary_label())
            }),
    );

    if let Some(sec) = model.secondary_label() {
        let sec_valid = model.secondary_href().is_some();
        actions = actions.child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if sec_valid && model.active_action() == 1 {
                    style.accent
                } else {
                    style.border
                })
                .text_color(style.muted)
                .child(if sec_valid {
                    format!("[{sec}]")
                } else {
                    format!("[{sec}] [BLOCKED]")
                }),
        );
    }

    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(4.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(
            div()
                .text_color(style.muted)
                .child(model.eyebrow().to_owned()),
        )
        .child(div().text_color(style.fg).child(model.title().to_owned()))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(style.muted)
                .child(model.body().to_owned()),
        );

    if !model.badges().is_empty() {
        let mut badge_row = div().flex().flex_row().flex_wrap().gap(px(4.0));
        for b in model.badges() {
            badge_row = badge_row.child(
                div()
                    .px(px(4.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .border_1()
                    .border_color(style.border)
                    .text_color(style.muted)
                    .child(format!("{} {}", b.tone.tag(), b.label)),
            );
        }
        root = root.child(badge_row);
    }
    root.child(actions)
}

/// Renders an [`IslandCtaCardModel`] element.
pub fn render_island_cta_card(
    id: &'static str,
    model: &IslandCtaCardModel,
    style: &ControlStyle,
) -> AnyElement {
    render_island_cta_card_div(id, model, style).into_any_element()
}

/// Renders a horizontal [`PipelineFlowDiagramModel`] with stage arrows.
pub fn render_pipeline_flow_diagram_div(
    id: impl Into<String>,
    model: &PipelineFlowDiagramModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("pipeline-flow-diagram:{id}");
    let ring = model.is_focused() && show_ring(style);
    let mut row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.0))
        .min_w_0();

    for (idx, stage) in model.stages().iter().enumerate() {
        if idx > 0 {
            row = row.child(div().text_color(style.muted).child("->"));
        }
        let active = model.is_focused() && idx == model.active_index();
        row = row.child(
            div()
                .flex()
                .flex_col()
                .p(px(5.0))
                .gap(px(1.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if active { style.accent } else { style.border })
                .child(div().text_color(style.muted).child(format!(
                    "{} {}",
                    stage.tone.tag(),
                    stage.eyebrow
                )))
                .child(div().text_color(style.fg).child(stage.title.clone()))
                .child(div().text_color(style.muted).child(stage.subtitle.clone())),
        );
    }

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(4.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(div().text_color(style.fg).child(model.label().to_owned()))
        .child(row)
}

/// Renders a [`PipelineFlowDiagramModel`] element.
pub fn render_pipeline_flow_diagram(
    id: &'static str,
    model: &PipelineFlowDiagramModel,
    style: &ControlStyle,
) -> AnyElement {
    render_pipeline_flow_diagram_div(id, model, style).into_any_element()
}
