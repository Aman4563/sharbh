//! Ratatui presenters for M3b Batch 6 `srx-kit` Prangri widget models.

use crate::widgets::TuiWidgetTheme;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use srx_kit::{
    EmptyStateCardModel, SearchFilterBarModel, SplitDividerModel, SplitTabOrientation,
    StepperWizardModel, TabPanelContainerModel, ToastSeverity, WizardOrientation, WizardStepStatus,
};

/// Renders a [`SplitDividerModel`] as one non-color-safe ASCII line.
#[must_use]
pub fn render_split_divider_line(
    model: &SplitDividerModel,
    theme: &TuiWidgetTheme,
) -> Line<'static> {
    let orient = match model.orientation() {
        SplitTabOrientation::Row => "[H]",
        SplitTabOrientation::Column => "[V]",
    };
    let pct = model.effective_ratio_bp() / 100;
    let mut tags = String::new();
    if model.is_dragging() {
        tags.push_str(" [drag]");
    }
    if model.is_disabled() {
        tags.push_str(" [disabled]");
    }
    let style = if model.is_disabled() {
        theme.muted
    } else if model.is_focused() || model.is_dragging() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    Line::from(vec![
        Span::styled(format!("{}: ", model.label()), theme.muted),
        Span::styled(format!("{orient} {pct}%{tags}"), style),
    ])
}

/// Renders a [`SearchFilterBarModel`], returning `None` when dismissed.
#[must_use]
pub fn render_search_filter_bar_line(
    model: &SearchFilterBarModel,
    theme: &TuiWidgetTheme,
) -> Option<Line<'static>> {
    if model.is_dismissed() {
        return None;
    }
    let mut flags = String::new();
    if model.case_sensitive() {
        flags.push_str(" [Aa]");
    }
    if model.whole_word() {
        flags.push_str(" [W]");
    }
    let query_span = if model.query().is_empty() {
        Span::styled(model.placeholder().to_owned(), theme.muted)
    } else {
        let style = if model.is_disabled() {
            theme.muted
        } else if model.is_focused() {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.fg
        };
        Span::styled(model.query().to_owned(), style)
    };
    let matches = format!(" ({}/{}){flags}", model.match_index(), model.match_count());
    Some(Line::from(vec![
        Span::styled(format!("{}: ", model.label()), theme.muted),
        query_span,
        Span::styled(matches, theme.muted),
    ]))
}

/// Renders an [`EmptyStateCardModel`] as non-color-safe ASCII lines.
#[must_use]
pub fn render_empty_state_card_lines(
    model: &EmptyStateCardModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let title_style = match model.severity() {
        ToastSeverity::Pass => theme.pass,
        ToastSeverity::Warn => theme.warn,
        ToastSeverity::Fail => theme.fail,
        ToastSeverity::Info => theme.accent,
    }
    .add_modifier(Modifier::BOLD);
    let mut lines = vec![
        Line::from(Span::styled(model.title().to_owned(), title_style)),
        Line::from(Span::styled(model.body().to_owned(), theme.muted)),
    ];
    if let Some(action) = model.action_label() {
        let action_style = if model.can_activate() {
            theme.accent
        } else {
            theme.muted
        };
        lines.push(Line::from(Span::styled(
            format!("[{action}]"),
            action_style,
        )));
    }
    lines
}

/// Renders a [`TabPanelContainerModel`] strip and bounded visible body lines.
#[must_use]
pub fn render_tab_panel_container_lines(
    model: &TabPanelContainerModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let active = model.active_index();
    let mut spans = vec![Span::styled(format!("{}: ", model.label()), theme.muted)];
    for (idx, page) in model.pages().iter().enumerate() {
        if idx > 0 {
            spans.push(Span::raw(" "));
        }
        let is_sel = idx == active;
        let style = if page.tab.disabled {
            theme.muted
        } else if is_sel {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.fg
        };
        spans.push(Span::styled(page.format_marker(is_sel), style));
    }
    let mut lines = vec![Line::from(spans)];
    for row in model.visible_lines(max_rows) {
        lines.push(Line::from(Span::styled(row.clone(), theme.fg)));
    }
    lines
}

/// Renders a [`StepperWizardModel`] in horizontal or vertical orientation.
#[must_use]
pub fn render_stepper_wizard_lines(
    model: &StepperWizardModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let active = model.active_index();
    match model.orientation() {
        WizardOrientation::Horizontal => {
            let mut spans = vec![Span::styled(format!("{}: ", model.label()), theme.muted)];
            for (idx, step) in model.steps().iter().enumerate() {
                if idx > 0 {
                    spans.push(Span::styled(" -> ", theme.muted));
                }
                let style = if step.disabled {
                    theme.muted
                } else if step.status == WizardStepStatus::Error {
                    theme.fail
                } else if step.status == WizardStepStatus::Completed {
                    theme.pass
                } else if idx == active || step.status == WizardStepStatus::Active {
                    theme.accent.add_modifier(Modifier::BOLD)
                } else {
                    theme.fg
                };
                spans.push(Span::styled(step.format_row(), style));
            }
            vec![Line::from(spans)]
        }
        WizardOrientation::Vertical => {
            let mut lines = vec![Line::from(Span::styled(
                format!("{}:", model.label()),
                theme.muted,
            ))];
            for (idx, step) in model.steps().iter().enumerate() {
                let style = if step.disabled {
                    theme.muted
                } else if step.status == WizardStepStatus::Error {
                    theme.fail
                } else if step.status == WizardStepStatus::Completed {
                    theme.pass
                } else if idx == active || step.status == WizardStepStatus::Active {
                    theme.accent.add_modifier(Modifier::BOLD)
                } else {
                    theme.fg
                };
                lines.push(Line::from(Span::styled(
                    format!("  {}", step.format_row()),
                    style,
                )));
                if !step.detail.is_empty() {
                    lines.push(Line::from(Span::styled(
                        format!("    {}", step.detail),
                        theme.muted,
                    )));
                }
            }
            lines
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::community::{ThemeRef, palette_for};
    use srx_icons::theme::{OutputCapability, ThemeId};
    use srx_kit::{TabPanelPage, WizardStep};
    use srx_proto::FidelityProfile;

    fn nocolor_theme() -> TuiWidgetTheme {
        let palette = palette_for(ThemeRef::Builtin(ThemeId::SharbhDark), false);
        TuiWidgetTheme::from_palette(&palette, OutputCapability::NoColor, FidelityProfile::Plain)
    }

    #[test]
    fn batch6_presenters_emit_ascii_markers_and_respect_dismissal() {
        let theme = nocolor_theme();

        let divider = SplitDividerModel::new(1, "Split", SplitTabOrientation::Row, 5_000, 4);
        assert_eq!(
            render_split_divider_line(&divider, &theme).to_string(),
            "Split: [H] 50%"
        );

        let col_div = SplitDividerModel::new(2, "Pane", SplitTabOrientation::Column, 3_000, 2)
            .with_disabled(true);
        let col_text = render_split_divider_line(&col_div, &theme).to_string();
        assert!(col_text.contains("[V] 30% [disabled]"));

        let mut search = SearchFilterBarModel::new(3, "Find", "Type query...")
            .with_query("needle")
            .with_case_sensitive(true)
            .with_whole_word(true)
            .with_matches(2, 5);
        let s_text = match render_search_filter_bar_line(&search, &theme) {
            Some(line) => line.to_string(),
            None => panic!("expected visible search bar"),
        };
        assert!(s_text.contains("Find: needle (2/5) [Aa] [W]"));
        assert!(search.handle_escape());
        assert!(search.handle_escape());
        assert!(render_search_filter_bar_line(&search, &theme).is_none());

        let empty = EmptyStateCardModel::new(4, ToastSeverity::Info, "Empty", "Nothing here.")
            .with_action("Create");
        let empty_text = render_empty_state_card_lines(&empty, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(empty_text.contains("[Create]"));

        let disabled_empty = empty.with_action_disabled(true);
        assert!(!disabled_empty.can_activate());
        assert_eq!(
            render_empty_state_card_lines(&disabled_empty, &theme).len(),
            3
        );

        let mut panel = TabPanelContainerModel::new(
            5,
            "Tabs",
            vec![
                TabPanelPage::new(1, "One", vec!["alpha".to_owned(), "beta".to_owned()]),
                TabPanelPage::new(2, "Two", vec!["gamma".to_owned()]),
            ],
        );
        assert!(panel.set_active(1));
        let panel_text = render_tab_panel_container_lines(&panel, 4, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(panel_text.contains("Tabs: One [*Two*]"));
        assert!(panel_text.contains("gamma"));

        let h_wiz = StepperWizardModel::new(
            6,
            "Flow",
            vec![
                WizardStep::new(1, "Plan", "Draft").with_status(WizardStepStatus::Completed),
                WizardStep::new(2, "Apply", "Run").with_status(WizardStepStatus::Active),
            ],
        )
        .with_orientation(WizardOrientation::Horizontal)
        .with_active(1);
        let h_lines = render_stepper_wizard_lines(&h_wiz, &theme);
        assert_eq!(h_lines.len(), 1);
        assert!(h_lines[0].to_string().contains("[v] Plan -> [*] Apply"));

        let v_wiz = h_wiz.with_orientation(WizardOrientation::Vertical);
        let v_lines = render_stepper_wizard_lines(&v_wiz, &theme);
        assert_eq!(v_lines.len(), 5);
        assert!(v_lines[2].to_string().contains("Draft"));
    }
}
