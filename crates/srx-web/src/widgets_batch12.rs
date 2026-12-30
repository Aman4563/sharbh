//! Zero-JS, zero-inline-style HTML presenters for M3b Batch 12 `srx-kit` widget models.

use crate::widgets::escape_html;
use srx_kit::{
    BentoGridModel, ComparisonMatrixModel, ComparisonMode, GaugeTone, IslandCtaCardModel,
    PipelineFlowDiagramModel, RadialGaugeStripModel,
};

const fn tone_class(tone: GaugeTone) -> &'static str {
    match tone {
        GaugeTone::Ok => "srx-widget-pass",
        GaugeTone::Info => "srx-widget-info",
        GaugeTone::Warn => "srx-widget-warn",
        GaugeTone::Danger => "srx-widget-fail",
        GaugeTone::Accent => "srx-widget-accent",
    }
}

const fn mode_name(mode: ComparisonMode) -> &'static str {
    match mode {
        ComparisonMode::Split => "split",
        ComparisonMode::Baseline => "baseline",
        ComparisonMode::Native => "native",
    }
}

/// Renders a [`RadialGaugeStripModel`] as zero-JS semantic HTML with `<meter>` bars.
#[must_use]
pub fn render_radial_gauge_strip_html(id: &str, model: &RadialGaugeStripModel) -> String {
    let mut out = format!(
        "<section class=\"srx-widget srx-widget-gauges\" data-widget-id=\"{id}\" aria-label=\"{label}\">\
<div class=\"srx-widget-muted\">{label} ({count} gauges)</div>",
        id = escape_html(id),
        label = escape_html(model.label()),
        count = model.metrics().len(),
    );
    for metric in model.metrics() {
        let cls = tone_class(metric.tone);
        out.push_str(&format!(
            "<div class=\"srx-gauge {cls}\" data-pct=\"{pct}\">\
<span class=\"badge {cls}\">{tag}</span> <span>{label}</span> \
<meter min=\"0\" max=\"100\" value=\"{pct}\" aria-label=\"{label}\">{pct}%</meter> \
<strong>{value}</strong> <span class=\"srx-widget-muted\">{status}</span></div>",
            pct = metric.pct,
            tag = escape_html(metric.tone.tag()),
            label = escape_html(&metric.label),
            value = escape_html(&metric.value),
            status = escape_html(&metric.status),
        ));
    }
    out.push_str("</section>");
    out
}

/// Renders a [`BentoGridModel`] as zero-JS semantic HTML cards with safe links only.
#[must_use]
pub fn render_bento_grid_html(id: &str, model: &BentoGridModel, max_cards: usize) -> String {
    let mut out = format!(
        "<section class=\"srx-widget srx-widget-bento\" data-widget-id=\"{id}\" aria-label=\"{label}\">\
<div class=\"srx-widget-muted\">{label} ({count} cards)</div>",
        id = escape_html(id),
        label = escape_html(model.label()),
        count = model.cards().len(),
    );
    for (idx, card) in model.cards().iter().take(max_cards.max(1)).enumerate() {
        let cls = tone_class(card.tone);
        let active_attr = if idx == model.active_index() {
            " data-active=\"true\""
        } else {
            ""
        };
        let foot_html = card
            .foot
            .as_deref()
            .map(|f| {
                format!(
                    " <span class=\"srx-widget-muted\">{}</span>",
                    escape_html(f)
                )
            })
            .unwrap_or_default();
        let link_html = card
            .href
            .as_deref()
            .map(|href| {
                format!(
                    " <a class=\"srx-widget-link\" href=\"{}\" rel=\"noopener noreferrer\">Open</a>",
                    escape_html(href)
                )
            })
            .unwrap_or_default();
        out.push_str(&format!(
            "<article class=\"srx-bento-card {cls}\" data-span=\"{span}\"{active_attr}>\
<span class=\"badge {cls}\">{tag} {eyebrow}</span> <strong>{title}</strong> \
<p>{body}</p>{foot_html}{link_html}</article>",
            span = card.span,
            tag = escape_html(card.tone.tag()),
            eyebrow = escape_html(&card.eyebrow),
            title = escape_html(&card.title),
            body = escape_html(&card.body),
        ));
    }
    out.push_str("</section>");
    out
}

/// Renders a [`ComparisonMatrixModel`] honoring mode and hiding closed evidence body.
#[must_use]
pub fn render_comparison_matrix_html(
    id: &str,
    model: &ComparisonMatrixModel,
    max_rows: usize,
) -> String {
    let mut out = format!(
        "<section class=\"srx-widget srx-widget-comparison\" data-widget-id=\"{id}\" \
data-mode=\"{mode}\" aria-label=\"{label}\">\
<div class=\"srx-widget-muted\">{label} ({base} vs {native})</div><table><tbody>",
        id = escape_html(id),
        mode = mode_name(model.mode()),
        label = escape_html(model.label()),
        base = escape_html(model.baseline_name()),
        native = escape_html(model.native_name()),
    );
    for row in model.rows().iter().take(max_rows.max(1)) {
        let cls = tone_class(row.tone);
        let cells = match model.mode() {
            ComparisonMode::Split => format!(
                "<td>{} ({}%)</td><td>{} ({}%)</td><td>{}</td>",
                escape_html(&row.baseline_label),
                row.baseline_pct,
                escape_html(&row.native_label),
                row.native_pct,
                escape_html(&row.delta),
            ),
            ComparisonMode::Baseline => format!(
                "<td>{} ({}%)</td>",
                escape_html(&row.baseline_label),
                row.baseline_pct
            ),
            ComparisonMode::Native => format!(
                "<td>{} ({}%)</td>",
                escape_html(&row.native_label),
                row.native_pct
            ),
        };
        out.push_str(&format!(
            "<tr class=\"{cls}\"><th>{tag} {metric}</th>{cells}</tr>",
            tag = escape_html(row.tone.tag()),
            metric = escape_html(&row.metric),
        ));
    }
    out.push_str("</tbody></table>");
    if let Some(summary) = model.evidence_summary() {
        let open_attr = if model.is_evidence_open() {
            " open"
        } else {
            ""
        };
        let body_html = if model.is_evidence_open() {
            model
                .evidence_body()
                .map(|b| format!("<p>{}</p>", escape_html(b)))
                .unwrap_or_default()
        } else {
            String::new()
        };
        out.push_str(&format!(
            "<details{open_attr}><summary>{}</summary>{body_html}</details>",
            escape_html(summary)
        ));
    }
    out.push_str("</section>");
    out
}

/// Renders an [`IslandCtaCardModel`] with scheme-validated anchors only (no `<button>`).
#[must_use]
pub fn render_island_cta_card_html(id: &str, model: &IslandCtaCardModel) -> String {
    let mut badges_html = String::new();
    for badge in model.badges() {
        badges_html.push_str(&format!(
            "<span class=\"badge {cls}\">{tag} {label}</span> ",
            cls = tone_class(badge.tone),
            tag = escape_html(badge.tone.tag()),
            label = escape_html(&badge.label),
        ));
    }
    let render_action = |label: &str, href: Option<&str>| -> String {
        if let Some(safe_href) = href {
            format!(
                "<a class=\"srx-widget-link\" href=\"{}\" rel=\"noopener noreferrer\">{}</a>",
                escape_html(safe_href),
                escape_html(label)
            )
        } else {
            format!(
                "<span class=\"srx-widget-link srx-widget-muted\">{} [invalid]</span>",
                escape_html(label)
            )
        }
    };
    let primary_html = render_action(model.primary_label(), model.primary_href());
    let secondary_html = model
        .secondary_label()
        .map(|lbl| format!(" {}", render_action(lbl, model.secondary_href())))
        .unwrap_or_default();
    format!(
        "<section class=\"srx-widget srx-widget-island-cta\" data-widget-id=\"{id}\" aria-label=\"{title}\">\
<div class=\"srx-widget-muted\">{eyebrow}</div><h4>{title}</h4><p>{body}</p>\
<div>{badges_html}</div><div>{primary_html}{secondary_html}</div></section>",
        id = escape_html(id),
        eyebrow = escape_html(model.eyebrow()),
        title = escape_html(model.title()),
        body = escape_html(model.body()),
    )
}

/// Renders a [`PipelineFlowDiagramModel`] as semantic ordered stage HTML.
#[must_use]
pub fn render_pipeline_flow_html(id: &str, model: &PipelineFlowDiagramModel) -> String {
    let mut out = format!(
        "<section class=\"srx-widget srx-widget-pipeline\" data-widget-id=\"{id}\" aria-label=\"{label}\">\
<div class=\"srx-widget-muted\">{label} ({count} stages)</div><ol>",
        id = escape_html(id),
        label = escape_html(model.label()),
        count = model.stages().len(),
    );
    for (idx, stage) in model.stages().iter().enumerate() {
        let cls = tone_class(stage.tone);
        let active_attr = if idx == model.active_index() {
            " data-active=\"true\""
        } else {
            ""
        };
        out.push_str(&format!(
            "<li class=\"{cls}\"{active_attr}><span class=\"badge {cls}\">{tag} {eyebrow}</span> \
<strong>{title}</strong> <span class=\"srx-widget-muted\">{subtitle}</span></li>",
            tag = escape_html(stage.tone.tag()),
            eyebrow = escape_html(&stage.eyebrow),
            title = escape_html(&stage.title),
            subtitle = escape_html(&stage.subtitle),
        ));
    }
    out.push_str("</ol></section>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{BentoCard, ComparisonRow, CtaBadge, GaugeMetric, PipelineStage};

    #[test]
    fn batch12_html_presenters_escape_xss_validate_hrefs_and_emit_zero_js() {
        let xss = "<script>alert(1)</script>\" onclick=\"x";
        let strip = RadialGaugeStripModel::new(
            1,
            xss,
            vec![GaugeMetric::new(1, xss, xss, xss, 75, GaugeTone::Ok)],
        );
        let strip_html = render_radial_gauge_strip_html(xss, &strip);

        let grid = BentoGridModel::new(
            2,
            xss,
            vec![
                BentoCard::new(1, 6, xss, xss, xss, GaugeTone::Accent)
                    .with_foot(xss)
                    .with_href("https://docs.sharbh.dev/guide"),
            ],
        );
        let grid_html = render_bento_grid_html(xss, &grid, 4);
        assert!(grid_html.contains("rel=\"noopener noreferrer\""));
        assert!(grid_html.contains("data-active=\"true\""));

        let mut matrix = ComparisonMatrixModel::new(
            3,
            xss,
            xss,
            xss,
            vec![ComparisonRow::new(
                1,
                xss,
                xss,
                80,
                xss,
                20,
                xss,
                GaugeTone::Ok,
            )],
        )
        .with_evidence(xss, "HIDDEN-EVIDENCE-BODY");
        let closed_html = render_comparison_matrix_html(xss, &matrix, 4);
        assert!(!closed_html.contains("HIDDEN-EVIDENCE-BODY"));
        assert!(closed_html.contains("data-mode=\"split\""));
        matrix.set_mode(ComparisonMode::Native);
        matrix.toggle_evidence();
        let open_html = render_comparison_matrix_html(xss, &matrix, 4);
        assert!(open_html.contains("HIDDEN-EVIDENCE-BODY"));
        assert!(open_html.contains("data-mode=\"native\""));

        let cta =
            IslandCtaCardModel::new(4, xss, xss, xss, "Docs", "https://docs.sharbh.dev/toolkit")
                .with_secondary("Bad", "javascript:alert(1)")
                .with_badges(vec![CtaBadge::new(xss, GaugeTone::Info)]);
        let cta_html = render_island_cta_card_html(xss, &cta);
        assert!(cta_html.contains("rel=\"noopener noreferrer\""));
        assert!(cta_html.contains("[invalid]"));
        assert!(!cta_html.contains("javascript:"));

        let pipe = PipelineFlowDiagramModel::new(
            5,
            xss,
            vec![PipelineStage::new(1, xss, xss, xss, GaugeTone::Ok)],
        );
        let pipe_html = render_pipeline_flow_html(xss, &pipe);

        for html in [
            strip_html,
            grid_html,
            closed_html,
            open_html,
            cta_html,
            pipe_html,
        ] {
            assert!(!html.contains("<script"));
            assert!(!html.contains("style="));
            assert!(!html.contains("<button"));
            assert!(!html.contains("onclick=\"x\""));
        }
    }
}
