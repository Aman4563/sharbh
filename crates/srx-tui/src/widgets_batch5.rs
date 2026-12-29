//! Ratatui presenters for M3b Batch 5 `srx-kit` Prangri widget models.

use crate::widgets::TuiWidgetTheme;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use srx_kit::{
    ComboboxModel, KpiStatCardModel, SegmentedControlModel, TextAreaModel, ToastSeverity,
    TooltipPopoverModel,
};

fn sparkline_ascii(samples: &std::collections::VecDeque<u16>) -> String {
    const BARS: [char; 5] = ['_', '.', ':', '=', '#'];
    samples
        .iter()
        .map(|&v| {
            let idx = (usize::from(v.min(10_000)) * (BARS.len() - 1)) / 10_000;
            BARS[idx]
        })
        .collect()
}

/// Renders a bounded multi-line [`TextAreaModel`] as non-color-safe ASCII lines.
#[must_use]
pub fn render_text_area_lines(
    model: &TextAreaModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let ro_tag = if model.is_read_only() { " [RO]" } else { "" };
    let header_style = if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.muted
    };
    let mut lines = vec![Line::from(Span::styled(
        format!(
            "{}{ro_tag} ({}L {}B):",
            model.label(),
            model.line_count(),
            model.total_bytes()
        ),
        header_style,
    ))];
    let empty = model.total_bytes() == 0 && model.line_count() == 1;
    if empty {
        lines.push(Line::from(Span::styled(
            format!("  {}", model.placeholder()),
            theme.muted,
        )));
    } else {
        let body_style = if model.is_disabled() {
            theme.muted
        } else {
            theme.fg
        };
        for line in model.lines().iter().take(max_rows) {
            lines.push(Line::from(Span::styled(format!("  {line}"), body_style)));
        }
    }
    lines
}

/// Renders a filterable [`ComboboxModel`]; suppresses dropdown rows when `safety_sealed`.
#[must_use]
pub fn render_combobox_lines(
    model: &ComboboxModel,
    max_rows: usize,
    safety_sealed: bool,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let display = if !model.query().is_empty() {
        model.query().to_owned()
    } else if let Some(sel) = model.selected_index() {
        model
            .options()
            .get(sel)
            .map_or_else(|| model.placeholder().to_owned(), |o| o.label.clone())
    } else {
        model.placeholder().to_owned()
    };
    let state_tag = if safety_sealed {
        "[sealed]"
    } else if model.is_open() {
        "[^]"
    } else {
        "[v]"
    };
    let header_style = if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    let mut lines = vec![Line::from(vec![
        Span::styled(format!("{}: ", model.label()), theme.muted),
        Span::styled(format!("{display} {state_tag}"), header_style),
    ])];

    if model.is_open() && !safety_sealed {
        let active = model.active_filtered_index();
        for (f_idx, &raw_idx) in model.filtered_indices().iter().take(max_rows).enumerate() {
            if let Some(opt) = model.options().get(raw_idx) {
                let marker = if opt.disabled {
                    "[-]"
                } else if model.selected_index() == Some(raw_idx) {
                    "*"
                } else if active == Some(f_idx) {
                    ">"
                } else {
                    " "
                };
                let style = if opt.disabled {
                    theme.muted
                } else if active == Some(f_idx) || model.selected_index() == Some(raw_idx) {
                    theme.accent
                } else {
                    theme.fg
                };
                lines.push(Line::from(Span::styled(
                    format!("  {marker} {}", opt.label),
                    style,
                )));
            }
        }
    }
    lines
}

/// Renders a horizontal [`SegmentedControlModel`] with non-color ASCII segment markers.
#[must_use]
pub fn render_segmented_control_line(
    model: &SegmentedControlModel,
    theme: &TuiWidgetTheme,
) -> Line<'static> {
    let selected = model.selected_index();
    let active = model.active_index();
    let mut spans = vec![Span::styled(format!("{}: ", model.label()), theme.muted)];
    for (idx, item) in model.items().iter().enumerate() {
        if idx > 0 {
            spans.push(Span::raw(" "));
        }
        let is_sel = selected == Some(idx);
        let style = if item.disabled {
            theme.muted
        } else if is_sel || (model.is_focused() && active == Some(idx)) {
            theme.accent
        } else {
            theme.fg
        };
        spans.push(Span::styled(item.format_marker(is_sel), style));
    }
    Line::from(spans)
}

/// Renders a Band-1 [`TooltipPopoverModel`]; returns empty when closed or `safety_sealed`.
#[must_use]
pub fn render_tooltip_popover_lines(
    model: &TooltipPopoverModel,
    safety_sealed: bool,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    if !model.is_open() || safety_sealed {
        return Vec::new();
    }
    vec![
        Line::from(Span::styled(
            format!("[i] {}", model.title()),
            theme.accent.add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(format!("  {}", model.body()), theme.muted)),
    ]
}

/// Renders a compact [`KpiStatCardModel`] line with optional ASCII sparkline.
#[must_use]
pub fn render_kpi_stat_card_line(
    model: &KpiStatCardModel,
    theme: &TuiWidgetTheme,
) -> Line<'static> {
    let style = match model.severity() {
        ToastSeverity::Pass => theme.pass,
        ToastSeverity::Warn => theme.warn,
        ToastSeverity::Fail => theme.fail,
        ToastSeverity::Info => theme.accent,
    };
    let mut spans = vec![Span::styled(model.format_summary(), style)];
    if !model.samples().is_empty() {
        spans.push(Span::styled(
            format!(" [{}]", sparkline_ascii(model.samples())),
            theme.muted,
        ));
    }
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::community::{ThemeRef, palette_for};
    use srx_icons::theme::{OutputCapability, ThemeId};
    use srx_kit::{ActionItemModel, SegmentItem};
    use srx_proto::FidelityProfile;

    fn nocolor_theme() -> TuiWidgetTheme {
        let palette = palette_for(ThemeRef::Builtin(ThemeId::SharbhDark), false);
        TuiWidgetTheme::from_palette(&palette, OutputCapability::NoColor, FidelityProfile::Plain)
    }

    #[test]
    fn batch5_presenters_emit_ascii_markers_and_respect_safety_seal() {
        let theme = nocolor_theme();

        let area = TextAreaModel::new(1, "Notes", "Empty").with_text("alpha\nbeta");
        let area_text = render_text_area_lines(&area, 4, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(area_text.contains("Notes (2L 9B):"));
        assert!(area_text.contains("alpha"));
        assert!(area_text.contains("beta"));

        let empty_area = TextAreaModel::new(2, "Draft", "Write body").with_read_only(true);
        let empty_text = render_text_area_lines(&empty_area, 4, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(empty_text.contains("[RO]"));
        assert!(empty_text.contains("Write body"));

        let mut combo = ComboboxModel::new(
            3,
            "Model",
            "Select",
            vec![
                ActionItemModel::new(1, "sonnet", ""),
                ActionItemModel::new(2, "opus", "").with_disabled(true),
            ],
        )
        .with_selected(0);
        combo.open();
        let open_lines = render_combobox_lines(&combo, 4, false, &theme);
        assert_eq!(open_lines.len(), 3);
        assert!(open_lines[0].to_string().contains("[^]"));
        assert!(open_lines[1].to_string().contains("* sonnet"));
        assert!(open_lines[2].to_string().contains("[-] opus"));

        let sealed_lines = render_combobox_lines(&combo, 4, true, &theme);
        assert_eq!(sealed_lines.len(), 1);
        assert!(sealed_lines[0].to_string().contains("[sealed]"));

        let seg = SegmentedControlModel::new(
            4,
            "View",
            vec![
                SegmentItem::new(1, "DagTree"),
                SegmentItem::new(2, "Kanban"),
            ],
        )
        .with_selected(1);
        let seg_text = render_segmented_control_line(&seg, &theme).to_string();
        assert!(seg_text.contains("View:"));
        assert!(seg_text.contains("[*Kanban*]"));

        let tip = TooltipPopoverModel::new(5, "Hint", "Press /aux", 0, 0, true);
        assert_eq!(render_tooltip_popover_lines(&tip, false, &theme).len(), 2);
        assert!(render_tooltip_popover_lines(&tip, true, &theme).is_empty());

        let mut kpi = KpiStatCardModel::new(6, "Budget", "42", ToastSeverity::Pass)
            .with_unit("%")
            .with_delta_bps(-150);
        kpi.push_sample(0);
        kpi.push_sample(5_000);
        kpi.push_sample(10_000);
        let kpi_text = render_kpi_stat_card_line(&kpi, &theme).to_string();
        assert!(kpi_text.contains("Budget: 42% [-1.5%]"));
        assert!(kpi_text.contains("[_:#]"));
    }
}
