//! Zero-JS, zero-inline-style HTML presenters for M3b Batch 7 `srx-kit` widget models.

use crate::widgets::escape_html;
use srx_kit::{
    CalendarDate, CalendarGridModel, ColorSwatchPickerModel, DrawerEdge, DrawerSheetModel,
    KanbanBoardModel, TerminalPaneModel, days_in_month, weekday_sun0,
};

const fn drawer_edge_name(edge: DrawerEdge) -> &'static str {
    match edge {
        DrawerEdge::Left => "left",
        DrawerEdge::Right => "right",
        DrawerEdge::Bottom => "bottom",
    }
}

/// Renders a CVD-safe [`ColorSwatchPickerModel`] with zero inline styles.
#[must_use]
pub fn render_color_swatch_picker_html(id: &str, model: &ColorSwatchPickerModel) -> String {
    let selected = model.selected_index();
    let mut out = format!(
        "<div class=\"srx-widget srx-widget-swatch-picker\" data-widget-id=\"{id}\" role=\"radiogroup\" aria-label=\"{label}\">",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    for (idx, sw) in model.swatches().iter().enumerate() {
        let is_sel = selected == Some(idx);
        let cls = if sw.disabled {
            "badge srx-widget-muted"
        } else if is_sel {
            "badge srx-widget-accent"
        } else {
            "badge"
        };
        let label_part = if sw.label.is_empty() {
            String::new()
        } else {
            format!(" {}", escape_html(&sw.label))
        };
        out.push_str(&format!(
            "<span role=\"radio\" aria-checked=\"{is_sel}\" class=\"{cls}\">{}{}</span>",
            escape_html(&sw.format_marker(is_sel)),
            label_part,
        ));
    }
    out.push_str("</div>");
    out
}

/// Renders a semantic [`CalendarGridModel`] HTML table with zero JS.
#[must_use]
pub fn render_calendar_grid_html(id: &str, model: &CalendarGridModel) -> String {
    let year = model.view_year();
    let month = model.view_month();
    let sel = model.selected();
    let mut out = format!(
        "<table class=\"srx-widget srx-widget-calendar\" data-widget-id=\"{id}\" aria-label=\"{label}\">\
<caption>{label}: {year:04}-{month:02} ({iso})</caption>\
<thead><tr><th>Su</th><th>Mo</th><th>Tu</th><th>We</th><th>Th</th><th>Fr</th><th>Sa</th></tr></thead><tbody>",
        id = escape_html(id),
        label = escape_html(model.label()),
        iso = escape_html(&sel.format_iso()),
    );
    let total_days = days_in_month(year, month);
    let first_wd = usize::from(weekday_sun0(year, month, 1));
    out.push_str("<tr>");
    for _ in 0..first_wd {
        out.push_str("<td></td>");
    }
    let mut col = first_wd;
    for day in 1..=total_days {
        let is_sel = sel.year == year && sel.month == month && sel.day == day;
        let in_range = model.is_in_range(CalendarDate::new(year, month, day));
        let cls = if !in_range || model.is_disabled() {
            " class=\"srx-widget-muted\""
        } else if is_sel {
            " class=\"srx-widget-accent\""
        } else {
            ""
        };
        out.push_str(&format!("<td aria-selected=\"{is_sel}\"{cls}>{day}</td>"));
        col += 1;
        if col == 7 && day < total_days {
            out.push_str("</tr><tr>");
            col = 0;
        }
    }
    while col > 0 && col < 7 {
        out.push_str("<td></td>");
        col += 1;
    }
    out.push_str("</tr></tbody></table>");
    out
}

/// Renders a non-modal [`DrawerSheetModel`]; returns empty when closed or `safety_sealed`.
#[must_use]
pub fn render_drawer_sheet_html(
    id: &str,
    model: &DrawerSheetModel,
    max_rows: usize,
    safety_sealed: bool,
) -> String {
    if !model.is_open() || safety_sealed {
        return String::new();
    }
    let mut out = format!(
        "<aside class=\"srx-widget srx-widget-drawer\" data-widget-id=\"{id}\" data-edge=\"{edge}\" aria-label=\"{title}\">\
<strong>{title}</strong>",
        id = escape_html(id),
        edge = drawer_edge_name(model.edge()),
        title = escape_html(model.title()),
    );
    for line in model.visible_lines(max_rows) {
        out.push_str(&format!("<div>{}</div>", escape_html(line)));
    }
    if let Some(action) = model.action_label() {
        out.push_str(&format!(
            "<span class=\"badge srx-widget-accent\">{}</span>",
            escape_html(action),
        ));
    }
    out.push_str("</aside>");
    out
}

/// Renders a multi-column [`KanbanBoardModel`] as zero-JS semantic HTML.
#[must_use]
pub fn render_kanban_board_html(
    id: &str,
    model: &KanbanBoardModel,
    max_cards_per_col: usize,
) -> String {
    let active_col = model.active_column();
    let active_card = model.active_card();
    let mut out = format!(
        "<section class=\"srx-widget srx-widget-kanban\" data-widget-id=\"{id}\" aria-label=\"{label}\">",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    for (c_idx, col) in model.columns().iter().enumerate() {
        out.push_str(&format!(
            "<div class=\"srx-widget-kanban-col\"><h4>{} ({})</h4><ul>",
            escape_html(&col.title),
            col.cards.len(),
        ));
        for (card_idx, card) in col.cards.iter().take(max_cards_per_col).enumerate() {
            let is_active = c_idx == active_col && card_idx == active_card;
            let cls = if card.disabled {
                " class=\"srx-widget-muted\""
            } else if is_active {
                " class=\"srx-widget-accent\""
            } else {
                ""
            };
            out.push_str(&format!(
                "<li{cls}>{}</li>",
                escape_html(&card.format_row(is_active)),
            ));
        }
        out.push_str("</ul></div>");
    }
    out.push_str("</section>");
    out
}

/// Renders a [`TerminalPaneModel`] as zero-JS semantic HTML with `[TAIL]`/`[HOLD]` badge.
#[must_use]
pub fn render_terminal_pane_html(id: &str, model: &TerminalPaneModel, max_rows: usize) -> String {
    let mode = if model.follow_tail() {
        "[TAIL]"
    } else {
        "[HOLD]"
    };
    let mut out = format!(
        "<section class=\"srx-widget srx-widget-terminal\" data-widget-id=\"{id}\" aria-label=\"{label}\">\
<div><span class=\"srx-widget-muted\">{label}</span> <span class=\"badge\">{mode}</span></div><pre>",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    for line in model.visible_lines(max_rows) {
        out.push_str(&escape_html(&line.format_row()));
        out.push('\n');
    }
    out.push_str("</pre></section>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{
        ColorSwatch, KanbanCard, KanbanColumn, KanbanPriority, TerminalLine, TerminalLineKind,
    };

    #[test]
    fn batch7_html_presenters_escape_xss_emit_zero_js_and_respect_safety_seal() {
        let xss = "<script>alert(1)</script>\" onclick=\"x";
        let picker =
            ColorSwatchPickerModel::new(1, xss, vec![ColorSwatch::new(1, xss, 0xFFD9_532F)], 2)
                .with_selected(0);
        let cal = CalendarGridModel::new(2, xss, CalendarDate::new(2026, 12, 29));
        let drawer =
            DrawerSheetModel::new(3, DrawerEdge::Right, xss, vec![xss.to_owned()], 320, true)
                .with_action(xss);
        let board = KanbanBoardModel::new(
            4,
            xss,
            vec![KanbanColumn::new(
                1,
                xss,
                vec![KanbanCard::new(1, xss, KanbanPriority::P0)],
            )],
        );
        let mut term = TerminalPaneModel::new(5, xss);
        term.push_line(TerminalLine::new(1, TerminalLineKind::Command, xss));

        for html in [
            render_color_swatch_picker_html(xss, &picker),
            render_calendar_grid_html(xss, &cal),
            render_drawer_sheet_html(xss, &drawer, 4, false),
            render_kanban_board_html(xss, &board, 4),
            render_terminal_pane_html(xss, &term, 4),
        ] {
            assert!(!html.contains("<script"));
            assert!(!html.contains("style="));
            assert!(html.contains("&lt;script&gt;"));
            assert!(!html.contains("onclick=\"x\""));
        }

        assert!(render_drawer_sheet_html("d", &drawer, 4, true).is_empty());
    }
}
