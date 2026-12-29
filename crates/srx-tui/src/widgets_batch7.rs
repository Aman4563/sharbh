//! Ratatui presenters for M3b Batch 7 `srx-kit` Prangri widget models.

use crate::widgets::TuiWidgetTheme;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use srx_kit::{
    CalendarGridModel, ColorSwatchPickerModel, DrawerEdge, DrawerSheetModel, KanbanBoardModel,
    TerminalLineKind, TerminalPaneModel, days_in_month, weekday_sun0,
};

/// Renders a [`ColorSwatchPickerModel`] with non-color `#RRGGBB` markers.
#[must_use]
pub fn render_color_swatch_picker_lines(
    model: &ColorSwatchPickerModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(Span::styled(
        format!("{}:", model.label()),
        theme.muted,
    ))];
    let cols = model.columns().max(1);
    let selected = model.selected_index();
    let active = model.active_index();
    for (row_idx, chunk) in model.swatches().chunks(cols).enumerate() {
        let mut spans = Vec::new();
        for (col_idx, sw) in chunk.iter().enumerate() {
            let idx = row_idx * cols + col_idx;
            if col_idx > 0 {
                spans.push(Span::raw(" "));
            }
            let is_sel = selected == Some(idx);
            let style = if sw.disabled {
                theme.muted
            } else if is_sel || (model.is_focused() && idx == active) {
                theme.accent.add_modifier(Modifier::BOLD)
            } else {
                theme.fg
            };
            let text = if sw.label.is_empty() {
                sw.format_marker(is_sel)
            } else {
                format!("{} {}", sw.format_marker(is_sel), sw.label)
            };
            spans.push(Span::styled(text, style));
        }
        lines.push(Line::from(spans));
    }
    lines
}

/// Renders a compact ASCII [`CalendarGridModel`] month grid.
#[must_use]
pub fn render_calendar_grid_lines(
    model: &CalendarGridModel,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let year = model.view_year();
    let month = model.view_month();
    let sel = model.selected();
    let header_style = if model.is_disabled() {
        theme.muted
    } else if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!("{}: ", model.label()), theme.muted),
            Span::styled(
                format!("{year:04}-{month:02} (sel={})", sel.format_iso()),
                header_style,
            ),
        ]),
        Line::from(Span::styled("Su Mo Tu We Th Fr Sa", theme.muted)),
    ];

    let total_days = days_in_month(year, month);
    let first_wd = usize::from(weekday_sun0(year, month, 1));
    let mut row = String::new();
    for _ in 0..first_wd {
        row.push_str("   ");
    }
    let mut col = first_wd;
    for day in 1..=total_days {
        let is_sel = sel.year == year && sel.month == month && sel.day == day;
        if is_sel {
            row.push_str(&format!("[{day:02}]"));
        } else {
            row.push_str(&format!("{day:2} "));
        }
        col += 1;
        if col == 7 {
            lines.push(Line::from(Span::styled(
                row.trim_end().to_owned(),
                if model.is_disabled() {
                    theme.muted
                } else {
                    theme.fg
                },
            )));
            row.clear();
            col = 0;
        }
    }
    if !row.is_empty() {
        lines.push(Line::from(Span::styled(
            row.trim_end().to_owned(),
            if model.is_disabled() {
                theme.muted
            } else {
                theme.fg
            },
        )));
    }
    lines
}

const fn drawer_edge_tag(edge: DrawerEdge) -> &'static str {
    match edge {
        DrawerEdge::Left => "L",
        DrawerEdge::Right => "R",
        DrawerEdge::Bottom => "B",
    }
}

/// Renders a non-modal [`DrawerSheetModel`]; returns empty when closed or `safety_sealed`.
#[must_use]
pub fn render_drawer_sheet_lines(
    model: &DrawerSheetModel,
    max_rows: usize,
    safety_sealed: bool,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    if !model.is_open() || safety_sealed {
        return Vec::new();
    }
    let mut lines = vec![Line::from(Span::styled(
        format!("[{}] {}", drawer_edge_tag(model.edge()), model.title()),
        theme.accent.add_modifier(Modifier::BOLD),
    ))];
    for row in model.visible_lines(max_rows) {
        lines.push(Line::from(Span::styled(format!("  {row}"), theme.fg)));
    }
    if let Some(action) = model.action_label() {
        lines.push(Line::from(Span::styled(
            format!("  [{action}]"),
            theme.accent,
        )));
    }
    lines
}

/// Renders a multi-column [`KanbanBoardModel`] with non-color priority tags.
#[must_use]
pub fn render_kanban_board_lines(
    model: &KanbanBoardModel,
    max_cards_per_col: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(Span::styled(
        format!("{}:", model.label()),
        theme.muted,
    ))];
    let active_col = model.active_column();
    let active_card = model.active_card();
    for (c_idx, col) in model.columns().iter().enumerate() {
        let col_style = if c_idx == active_col {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.fg
        };
        lines.push(Line::from(Span::styled(
            format!("{} ({})", col.title, col.cards.len()),
            col_style,
        )));
        for (card_idx, card) in col.cards.iter().take(max_cards_per_col).enumerate() {
            let is_active = c_idx == active_col && card_idx == active_card;
            let style = if card.disabled {
                theme.muted
            } else if is_active {
                theme.accent
            } else {
                theme.fg
            };
            lines.push(Line::from(Span::styled(
                format!("  {}", card.format_row(is_active)),
                style,
            )));
        }
    }
    lines
}

/// Renders a virtualized [`TerminalPaneModel`] with `[TAIL]`/`[HOLD]` status.
#[must_use]
pub fn render_terminal_pane_lines(
    model: &TerminalPaneModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let mode = if model.follow_tail() {
        "[TAIL]"
    } else {
        "[HOLD]"
    };
    let mut lines = vec![Line::from(Span::styled(
        format!("{} {mode} ({}L)", model.label(), model.lines().len()),
        if model.is_focused() {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.muted
        },
    ))];
    for entry in model.visible_lines(max_rows) {
        let style = match entry.kind {
            TerminalLineKind::Error => theme.fail,
            TerminalLineKind::Command => theme.accent,
            TerminalLineKind::Output => theme.fg,
        };
        lines.push(Line::from(Span::styled(entry.format_row(), style)));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::community::{ThemeRef, palette_for};
    use srx_icons::theme::{OutputCapability, ThemeId};
    use srx_kit::{
        CalendarDate, ColorSwatch, KanbanCard, KanbanColumn, KanbanPriority, TerminalLine,
    };
    use srx_proto::FidelityProfile;

    fn nocolor_theme() -> TuiWidgetTheme {
        let palette = palette_for(ThemeRef::Builtin(ThemeId::SharbhDark), false);
        TuiWidgetTheme::from_palette(&palette, OutputCapability::NoColor, FidelityProfile::Plain)
    }

    #[test]
    fn batch7_presenters_emit_ascii_markers_and_respect_safety_seal() {
        let theme = nocolor_theme();

        let picker = ColorSwatchPickerModel::new(
            1,
            "Swatches",
            vec![
                ColorSwatch::new(1, "Rust", 0xFFD9_532F),
                ColorSwatch::new(2, "Gold", 0xFFF2_B705).with_disabled(true),
            ],
            2,
        )
        .with_selected(0);
        let sw_text = render_color_swatch_picker_lines(&picker, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(sw_text.contains("[*#D9532F*] Rust"));
        assert!(sw_text.contains("[-] #F2B705 Gold"));

        let cal = CalendarGridModel::new(2, "Schedule", CalendarDate::new(2026, 12, 29));
        let cal_text = render_calendar_grid_lines(&cal, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(cal_text.contains("Schedule: 2026-12 (sel=2026-12-29)"));
        assert!(cal_text.contains("[29]"));

        let drawer = DrawerSheetModel::new(
            3,
            DrawerEdge::Right,
            "Details",
            vec!["alpha".to_owned()],
            320,
            true,
        )
        .with_action("Close");
        assert_eq!(
            render_drawer_sheet_lines(&drawer, 4, false, &theme).len(),
            3
        );
        assert!(render_drawer_sheet_lines(&drawer, 4, true, &theme).is_empty());

        let board = KanbanBoardModel::new(
            4,
            "Board",
            vec![KanbanColumn::new(
                1,
                "[TODO]",
                vec![KanbanCard::new(1, "Ship", KanbanPriority::P1)],
            )],
        );
        let board_text = render_kanban_board_lines(&board, 4, &theme)
            .into_iter()
            .map(|l| l.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(board_text.contains("[TODO] (1)"));
        assert!(board_text.contains(">[P1] Ship"));

        let mut term = TerminalPaneModel::new(5, "Shell");
        term.push_line(TerminalLine::new(
            1,
            TerminalLineKind::Command,
            "cargo test",
        ));
        term.push_line(TerminalLine::new(2, TerminalLineKind::Output, "ok"));
        assert!(
            render_terminal_pane_lines(&term, 4, &theme)[0]
                .to_string()
                .contains("[TAIL]")
        );
        term.set_follow_tail(false);
        assert!(
            render_terminal_pane_lines(&term, 4, &theme)[0]
                .to_string()
                .contains("[HOLD]")
        );
    }
}
