//! Ratatui presenters for M3b Batch 4 `srx-kit` Prangri widget models.

use crate::widgets::TuiWidgetTheme;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use srx_kit::{
    AlertBannerModel, PaginationBarModel, PropertyInspectorModel, RadioGroupModel,
    RadioOrientation, RangeSliderModel, ToastSeverity,
};

fn slider_ascii_bar(model: &RangeSliderModel) -> String {
    const CELLS: usize = 10;
    let hi_pos = usize::from(model.thumb_ratio_bps(model.high())) * CELLS / 10_000;
    let lo_pos = if model.is_range() {
        usize::from(model.thumb_ratio_bps(model.low())) * CELLS / 10_000
    } else {
        0
    };
    let mut bar = String::with_capacity(CELLS);
    for i in 0..CELLS {
        if i >= lo_pos
            && i < hi_pos
                .max(lo_pos.saturating_add(usize::from(model.high() > model.bounds_range().0)))
        {
            bar.push('#');
        } else {
            bar.push('-');
        }
    }
    bar
}

/// Renders a [`RangeSliderModel`] as one non-color-safe ASCII bar line.
#[must_use]
pub fn render_range_slider_line(model: &RangeSliderModel, theme: &TuiWidgetTheme) -> Line<'static> {
    let style = if model.is_disabled() || model.is_read_only() {
        theme.muted
    } else if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    Line::from(vec![
        Span::styled(format!("{}: ", model.label()), theme.muted),
        Span::styled(
            format!("{} [{}]", model.format_display(), slider_ascii_bar(model)),
            style,
        ),
    ])
}

/// Renders a [`RadioGroupModel`] with ASCII markers (`(*)` / `( )` / `(-)`).
#[must_use]
pub fn render_radio_group_lines(
    model: &RadioGroupModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let selected = model.selected_index();
    let active = model.active_index();
    match model.orientation() {
        RadioOrientation::Horizontal => {
            let mut spans = vec![Span::styled(format!("{}: ", model.label()), theme.muted)];
            for (idx, opt) in model.options().iter().enumerate() {
                let is_sel = selected == Some(idx);
                let style = if opt.disabled {
                    theme.muted
                } else if is_sel || active == Some(idx) {
                    theme.accent
                } else {
                    theme.fg
                };
                if idx > 0 {
                    spans.push(Span::raw(" "));
                }
                spans.push(Span::styled(opt.format_marker(is_sel), style));
            }
            vec![Line::from(spans)]
        }
        RadioOrientation::Vertical => {
            let mut lines = vec![Line::from(Span::styled(
                format!("{}:", model.label()),
                theme.muted,
            ))];
            for (idx, opt) in model.options().iter().enumerate() {
                let is_sel = selected == Some(idx);
                let style = if opt.disabled {
                    theme.muted
                } else if is_sel || active == Some(idx) {
                    theme.accent
                } else {
                    theme.fg
                };
                lines.push(Line::from(Span::styled(
                    format!("  {}", opt.format_marker(is_sel)),
                    style,
                )));
            }
            lines
        }
    }
}

/// Renders a bounded [`PaginationBarModel`] line capped to `max_chars`.
#[must_use]
pub fn render_pagination_bar_line(
    model: &PaginationBarModel,
    max_chars: usize,
    theme: &TuiWidgetTheme,
) -> Line<'static> {
    let style = if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    Line::from(vec![
        Span::styled(format!("{}: ", model.label()), theme.muted),
        Span::styled(model.format_bar(max_chars), style),
    ])
}

/// Renders a filtered [`PropertyInspectorModel`] capped to `max_rows`.
#[must_use]
pub fn render_property_inspector_lines(
    model: &PropertyInspectorModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(Span::styled(
        model.label().to_owned(),
        theme.accent.add_modifier(Modifier::BOLD),
    ))];
    for entry in model.visible_entries(max_rows) {
        let ro = if entry.read_only { " [RO]" } else { "" };
        let style = if entry.read_only {
            theme.muted
        } else {
            theme.fg
        };
        lines.push(Line::from(Span::styled(
            format!("[{}] {}: {}{ro}", entry.section, entry.key, entry.value),
            style,
        )));
    }
    lines
}

/// Renders an [`AlertBannerModel`], returning `None` when dismissed.
#[must_use]
pub fn render_alert_banner_line(
    model: &AlertBannerModel,
    theme: &TuiWidgetTheme,
) -> Option<Line<'static>> {
    if model.is_dismissed() {
        return None;
    }
    let style = match model.severity() {
        ToastSeverity::Pass => theme.pass,
        ToastSeverity::Warn => theme.warn,
        ToastSeverity::Fail => theme.fail,
        ToastSeverity::Info => theme.accent,
    };
    Some(Line::from(Span::styled(model.format_banner(), style)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::community::{ThemeRef, palette_for};
    use srx_icons::theme::{OutputCapability, ThemeId};
    use srx_kit::{PropertyEntry, RadioOption};
    use srx_proto::FidelityProfile;

    fn nocolor_theme() -> TuiWidgetTheme {
        let palette = palette_for(ThemeRef::Builtin(ThemeId::SharbhDark), false);
        TuiWidgetTheme::from_palette(&palette, OutputCapability::NoColor, FidelityProfile::Plain)
    }

    #[test]
    fn batch4_presenters_emit_ascii_markers_and_respect_dismissal() {
        let theme = nocolor_theme();

        let slider = RangeSliderModel::single(1, "Zoom", 50, 200, 10, 125).with_unit("%");
        let slider_text = render_range_slider_line(&slider, &theme).to_string();
        assert!(slider_text.contains("Zoom:"));
        assert!(slider_text.contains("125 %"));
        assert!(slider_text.contains('#'));

        let h_radio = RadioGroupModel::new(
            2,
            "Mode",
            vec![RadioOption::new(1, "steer"), RadioOption::new(2, "queue")],
            RadioOrientation::Horizontal,
        )
        .with_selected(0);
        let h_lines = render_radio_group_lines(&h_radio, &theme);
        assert_eq!(h_lines.len(), 1);
        assert!(h_lines[0].to_string().contains("steer"));

        let v_radio = RadioGroupModel::new(
            3,
            "Mode",
            vec![RadioOption::new(1, "steer"), RadioOption::new(2, "queue")],
            RadioOrientation::Vertical,
        )
        .with_selected(1);
        assert_eq!(render_radio_group_lines(&v_radio, &theme).len(), 3);

        let pager = PaginationBarModel::new(4, "Pages", 2, 5);
        assert!(
            render_pagination_bar_line(&pager, 32, &theme)
                .to_string()
                .contains("Pages:")
        );

        let mut inspector = PropertyInspectorModel::new(
            5,
            "Inspector",
            vec![
                PropertyEntry::new(1, "Gate", "verdict", "PASS").with_read_only(true),
                PropertyEntry::new(2, "Run", "cases", "4"),
            ],
        );
        inspector.set_filter_query("verdict");
        let insp_text: String = render_property_inspector_lines(&inspector, 10, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(insp_text.contains("[Gate] verdict: PASS [RO]"));
        assert!(!insp_text.contains("cases"));

        let mut alert = AlertBannerModel::new(6, ToastSeverity::Warn, "Blocked", "Needs review")
            .with_dismissible(true);
        assert!(render_alert_banner_line(&alert, &theme).is_some());
        assert!(alert.dismiss());
        assert!(render_alert_banner_line(&alert, &theme).is_none());
    }
}
