//! Ratatui presenters for M3b Batch 12 `srx-kit` Prangri widget models.

use crate::widgets::TuiWidgetTheme;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use srx_kit::{
    BentoGridModel, ComparisonMatrixModel, ComparisonMode, GaugeTone, IslandCtaCardModel,
    PipelineFlowDiagramModel, RadialGaugeStripModel,
};

const fn tone_style(tone: GaugeTone, theme: &TuiWidgetTheme) -> Style {
    match tone {
        GaugeTone::Ok => theme.pass,
        GaugeTone::Info => theme.fg,
        GaugeTone::Warn => theme.warn,
        GaugeTone::Danger => theme.fail,
        GaugeTone::Accent => theme.accent,
    }
}

fn pct_bar_ascii(pct: u8) -> String {
    const CELLS: usize = 10;
    let filled = (usize::from(pct.min(100)) * CELLS) / 100;
    let mut out = String::with_capacity(CELLS);
    for i in 0..CELLS {
        out.push(if i < filled { '#' } else { '-' });
    }
    out
}

const fn mode_tag(mode: ComparisonMode) -> &'static str {
    match mode {
        ComparisonMode::Split => "[SPLIT]",
        ComparisonMode::Baseline => "[BASE]",
        ComparisonMode::Native => "[NATIVE]",
    }
}

/// Renders a [`RadialGaugeStripModel`] as non-color-safe ASCII percentage bar lines.
#[must_use]
pub fn render_radial_gauge_strip_lines(
    model: &RadialGaugeStripModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(vec![
        Span::styled(
            model.label().to_owned(),
            theme.fg.add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" ({} gauges)", model.metrics().len()), theme.muted),
    ])];
    if model.metrics().is_empty() {
        lines.push(Line::from(Span::styled("  (no gauges)", theme.muted)));
        return lines;
    }
    for metric in model.metrics() {
        let style = tone_style(metric.tone, theme);
        let bar = pct_bar_ascii(metric.pct);
        lines.push(Line::from(vec![
            Span::styled(format!("  {} ", metric.tone.tag()), style),
            Span::styled(format!("{}: ", metric.label), theme.fg),
            Span::styled(format!("[{bar}]"), style),
            Span::styled(
                format!(" {} ({}%) {}", metric.value, metric.pct, metric.status),
                theme.muted,
            ),
        ]));
    }
    lines
}

/// Renders a [`BentoGridModel`] as bounded spotlight card lines.
#[must_use]
pub fn render_bento_grid_lines(
    model: &BentoGridModel,
    max_cards: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(vec![
        Span::styled(
            model.label().to_owned(),
            if model.is_focused() {
                theme.accent.add_modifier(Modifier::BOLD)
            } else {
                theme.fg.add_modifier(Modifier::BOLD)
            },
        ),
        Span::styled(format!(" ({} cards)", model.cards().len()), theme.muted),
    ])];
    if model.cards().is_empty() {
        lines.push(Line::from(Span::styled("  (no cards)", theme.muted)));
        return lines;
    }
    for (idx, card) in model.cards().iter().take(max_cards.max(1)).enumerate() {
        let is_active = idx == model.active_index();
        let marker = if is_active { "> " } else { "  " };
        let style = tone_style(card.tone, theme);
        let title_style = if is_active {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.fg
        };
        let mut spans = vec![
            Span::styled(
                format!("{marker}{} [{}col] ", card.tone.tag(), card.span),
                style,
            ),
            Span::styled(format!("{} | {}", card.eyebrow, card.title), title_style),
            Span::styled(format!(" — {}", card.body), theme.muted),
        ];
        if let Some(foot) = card.foot.as_deref() {
            spans.push(Span::styled(format!(" ({foot})"), theme.muted));
        }
        if let Some(href) = card.href.as_deref() {
            spans.push(Span::styled(format!(" <{href}>"), theme.accent));
        }
        lines.push(Line::from(spans));
    }
    lines
}

/// Renders a [`ComparisonMatrixModel`] honoring mode and closed-evidence privacy.
#[must_use]
pub fn render_comparison_matrix_lines(
    model: &ComparisonMatrixModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(vec![
        Span::styled(
            model.label().to_owned(),
            if model.is_focused() {
                theme.accent.add_modifier(Modifier::BOLD)
            } else {
                theme.fg.add_modifier(Modifier::BOLD)
            },
        ),
        Span::styled(
            format!(
                " {} ({} vs {})",
                mode_tag(model.mode()),
                model.baseline_name(),
                model.native_name()
            ),
            theme.muted,
        ),
    ])];
    for row in model.rows().iter().take(max_rows.max(1)) {
        let style = tone_style(row.tone, theme);
        let detail = match model.mode() {
            ComparisonMode::Split => format!(
                "{} ({}%) vs {} ({}%) [{}]",
                row.baseline_label, row.baseline_pct, row.native_label, row.native_pct, row.delta
            ),
            ComparisonMode::Baseline => {
                format!("{} ({}%)", row.baseline_label, row.baseline_pct)
            }
            ComparisonMode::Native => format!("{} ({}%)", row.native_label, row.native_pct),
        };
        lines.push(Line::from(vec![
            Span::styled(format!("  {} ", row.tone.tag()), style),
            Span::styled(format!("{}: ", row.metric), theme.fg),
            Span::styled(detail, theme.muted),
        ]));
    }
    if let Some(summary) = model.evidence_summary() {
        let fold = if model.is_evidence_open() {
            "[v]"
        } else {
            "[>]"
        };
        lines.push(Line::from(Span::styled(
            format!("  {fold} {summary}"),
            theme.muted,
        )));
        if model.is_evidence_open()
            && let Some(body) = model.evidence_body()
        {
            lines.push(Line::from(Span::styled(format!("      {body}"), theme.fg)));
        }
    }
    lines
}

/// Renders an [`IslandCtaCardModel`] with validated action links and badges.
#[must_use]
pub fn render_island_cta_card_lines(
    model: &IslandCtaCardModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!("[{}] ", model.eyebrow()), theme.accent),
            Span::styled(
                model.title().to_owned(),
                if model.is_focused() {
                    theme.accent.add_modifier(Modifier::BOLD)
                } else {
                    theme.fg.add_modifier(Modifier::BOLD)
                },
            ),
        ]),
        Line::from(Span::styled(format!("  {}", model.body()), theme.muted)),
    ];
    if !model.badges().is_empty() {
        let mut badge_spans = vec![Span::styled("  ", theme.muted)];
        for (idx, badge) in model.badges().iter().enumerate() {
            if idx > 0 {
                badge_spans.push(Span::styled(" ", theme.muted));
            }
            badge_spans.push(Span::styled(
                format!("{} {}", badge.tone.tag(), badge.label),
                tone_style(badge.tone, theme),
            ));
        }
        lines.push(Line::from(badge_spans));
    }
    let mut action_spans = vec![Span::styled("  Actions: ", theme.muted)];
    let primary_mark = if model.active_action() == 0 { "*" } else { "" };
    match model.primary_href() {
        Some(href) => action_spans.push(Span::styled(
            format!("{primary_mark}[{}] ({href})", model.primary_label()),
            theme.accent,
        )),
        None => action_spans.push(Span::styled(
            format!("{primary_mark}[{}] [invalid]", model.primary_label()),
            theme.fail,
        )),
    }
    if let Some(sec_label) = model.secondary_label() {
        let sec_mark = if model.active_action() == 1 { "*" } else { "" };
        action_spans.push(Span::styled(" | ", theme.muted));
        match model.secondary_href() {
            Some(href) => action_spans.push(Span::styled(
                format!("{sec_mark}[{sec_label}] ({href})"),
                theme.accent,
            )),
            None => action_spans.push(Span::styled(
                format!("{sec_mark}[{sec_label}] [invalid]"),
                theme.fail,
            )),
        }
    }
    lines.push(Line::from(action_spans));
    lines
}

/// Renders a [`PipelineFlowDiagramModel`] as numbered stage lines.
#[must_use]
pub fn render_pipeline_flow_lines(
    model: &PipelineFlowDiagramModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let total = model.stages().len();
    let mut lines = vec![Line::from(vec![
        Span::styled(
            model.label().to_owned(),
            if model.is_focused() {
                theme.accent.add_modifier(Modifier::BOLD)
            } else {
                theme.fg.add_modifier(Modifier::BOLD)
            },
        ),
        Span::styled(format!(" ({total} stages)"), theme.muted),
    ])];
    if total == 0 {
        lines.push(Line::from(Span::styled("  (no stages)", theme.muted)));
        return lines;
    }
    for (idx, stage) in model.stages().iter().enumerate() {
        let is_active = idx == model.active_index();
        let marker = if is_active { "> " } else { "  " };
        let style = tone_style(stage.tone, theme);
        let title_style = if is_active {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.fg
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("{marker}[{}/{}] {} ", idx + 1, total, stage.tone.tag()),
                style,
            ),
            Span::styled(format!("{}: {}", stage.eyebrow, stage.title), title_style),
            Span::styled(format!(" — {}", stage.subtitle), theme.muted),
        ]));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::community::{ThemeRef, palette_for};
    use srx_icons::theme::{OutputCapability, ThemeId};
    use srx_kit::{BentoCard, ComparisonRow, CtaBadge, GaugeMetric, PipelineStage};
    use srx_proto::FidelityProfile;

    fn test_theme() -> TuiWidgetTheme {
        let spec = palette_for(ThemeRef::Builtin(ThemeId::SharbhDark), false);
        TuiWidgetTheme::from_palette(&spec, OutputCapability::NoColor, FidelityProfile::Plain)
    }

    #[test]
    fn renders_all_m3b_batch12_presenters() {
        let theme = test_theme();

        let strip = RadialGaugeStripModel::new(
            1,
            "Budgets",
            vec![GaugeMetric::new(
                1,
                "4 ms",
                "Frame",
                "OK",
                50,
                GaugeTone::Ok,
            )],
        );
        let strip_lines = render_radial_gauge_strip_lines(&strip, &theme);
        assert_eq!(strip_lines.len(), 2);
        assert!(
            strip_lines[1]
                .to_string()
                .contains("[#####-----] 4 ms (50%) OK")
        );

        let grid = BentoGridModel::new(
            2,
            "Highlights",
            vec![
                BentoCard::new(1, 6, "Core", "Zero Dep", "Pure Rust", GaugeTone::Accent)
                    .with_foot("Apache-2.0")
                    .with_href("https://docs.sharbh.dev"),
            ],
        );
        let grid_lines = render_bento_grid_lines(&grid, 4, &theme);
        assert!(grid_lines[1].to_string().starts_with("> [ACC] [6col]"));
        assert!(
            grid_lines[1]
                .to_string()
                .contains("<https://docs.sharbh.dev>")
        );

        let mut matrix = ComparisonMatrixModel::new(
            3,
            "Parity",
            "Old",
            "New",
            vec![ComparisonRow::new(
                1,
                "Footprint",
                "12 MB",
                80,
                "2 MB",
                20,
                "-83%",
                GaugeTone::Ok,
            )],
        )
        .with_evidence("Proof notes", "HIDDEN-EVIDENCE-BODY");
        let closed = render_comparison_matrix_lines(&matrix, 4, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<String>();
        assert!(closed.contains("[SPLIT]"));
        assert!(closed.contains("[>] Proof notes"));
        assert!(!closed.contains("HIDDEN-EVIDENCE-BODY"));

        matrix.set_mode(ComparisonMode::Native);
        matrix.toggle_evidence();
        let open = render_comparison_matrix_lines(&matrix, 4, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<String>();
        assert!(open.contains("[NATIVE]"));
        assert!(open.contains("[v] Proof notes"));
        assert!(open.contains("HIDDEN-EVIDENCE-BODY"));
        assert!(!open.contains("12 MB"));

        matrix.set_mode(ComparisonMode::Baseline);
        let base = render_comparison_matrix_lines(&matrix, 4, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<String>();
        assert!(base.contains("[BASE]"));
        assert!(base.contains("12 MB (80%)"));

        let cta = IslandCtaCardModel::new(
            4,
            "Prangri",
            "Native Path",
            "Zero JS console",
            "Read Docs",
            "https://docs.sharbh.dev/toolkit",
        )
        .with_secondary("Bad Link", "javascript:alert(1)")
        .with_badges(vec![CtaBadge::new("Apache-2.0", GaugeTone::Ok)]);
        let cta_text = render_island_cta_card_lines(&cta, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<String>();
        assert!(cta_text.contains("[OK] Apache-2.0"));
        assert!(cta_text.contains("[Read Docs] (https://docs.sharbh.dev/toolkit)"));
        assert!(cta_text.contains("[Bad Link] [invalid]"));
        assert!(!cta_text.contains("javascript:"));

        let pipe = PipelineFlowDiagramModel::new(
            5,
            "Flow",
            vec![
                PipelineStage::new(1, "Step 1", "Plan", "Draft", GaugeTone::Info),
                PipelineStage::new(2, "Step 2", "Verify", "Gate", GaugeTone::Ok),
            ],
        );
        let pipe_lines = render_pipeline_flow_lines(&pipe, &theme);
        assert_eq!(pipe_lines.len(), 3);
        assert!(
            pipe_lines[1]
                .to_string()
                .contains("> [1/2] [INFO] Step 1: Plan")
        );
    }
}
