//! Ratatui presenters for M3b Batch 10 `srx-kit` Prangri widget models.

use crate::widgets::TuiWidgetTheme;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use srx_kit::{
    CollapsibleSectionModel, CommandBarModel, GaugeZone, MeterGaugeModel, TagInputModel,
    TimelineFeedModel, ToastSeverity,
};

fn ratio_bar_ascii(ratio_bps: u16) -> String {
    const CELLS: usize = 10;
    let filled = (usize::from(ratio_bps.min(10_000)) * CELLS) / 10_000;
    let mut out = String::with_capacity(CELLS);
    for i in 0..CELLS {
        out.push(if i < filled { '#' } else { '-' });
    }
    out
}

/// Renders a [`CollapsibleSectionModel`] with `[v]`/`[>]` marker and bounded body lines.
#[must_use]
pub fn render_collapsible_section_lines(
    model: &CollapsibleSectionModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let marker = if model.is_expanded() { "[v]" } else { "[>]" };
    let disabled_tag = if model.is_disabled() {
        " [disabled]"
    } else {
        ""
    };
    let header_style = if model.is_disabled() {
        theme.muted
    } else if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    let mut lines = vec![Line::from(Span::styled(
        format!("{marker} {}{disabled_tag}", model.summary()),
        header_style,
    ))];
    if model.is_expanded() {
        for line in model.lines().iter().take(max_rows) {
            lines.push(Line::from(Span::styled(format!("  {line}"), theme.muted)));
        }
    }
    lines
}

/// Renders a [`MeterGaugeModel`] as one non-color-safe ASCII line with threshold tag.
#[must_use]
pub fn render_meter_gauge_line(model: &MeterGaugeModel, theme: &TuiWidgetTheme) -> Line<'static> {
    let zone = model.zone();
    let style = match zone {
        GaugeZone::Optimum => theme.pass,
        GaugeZone::Suboptimal => theme.warn,
        GaugeZone::Critical => theme.fail,
    };
    Line::from(vec![
        Span::styled(format!("{}: ", model.label()), theme.muted),
        Span::styled(
            format!(
                "[{}] {}{} {}",
                ratio_bar_ascii(model.ratio_bps()),
                model.value(),
                model.unit(),
                zone.tag()
            ),
            style,
        ),
    ])
}

/// Renders a [`TagInputModel`] with bracketed tag chips and optional scrubbed draft.
#[must_use]
pub fn render_tag_input_line(model: &TagInputModel, theme: &TuiWidgetTheme) -> Line<'static> {
    let disabled_tag = if model.is_disabled() {
        " [disabled]"
    } else {
        ""
    };
    let mut spans = vec![Span::styled(format!("{}: ", model.label()), theme.muted)];
    let chip_style = if model.is_disabled() {
        theme.muted
    } else if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    if model.tags().is_empty() {
        spans.push(Span::styled("(none)", theme.muted));
    } else {
        let joined = model
            .tags()
            .iter()
            .map(|t| format!("[{t}]"))
            .collect::<Vec<_>>()
            .join(" ");
        spans.push(Span::styled(joined, chip_style));
    }
    if !model.draft().is_empty() {
        spans.push(Span::styled(format!(" + {}", model.draft()), theme.accent));
    }
    if !disabled_tag.is_empty() {
        spans.push(Span::styled(disabled_tag, theme.muted));
    }
    Line::from(spans)
}

/// Renders a [`CommandBarModel`] toolbar line highlighting the active focusable item.
#[must_use]
pub fn render_command_bar_line(model: &CommandBarModel, theme: &TuiWidgetTheme) -> Line<'static> {
    let mut spans = vec![Span::styled(format!("{}: ", model.label()), theme.muted)];
    for (idx, item) in model.items().iter().enumerate() {
        if idx > 0 {
            spans.push(Span::raw(" "));
        }
        let style = if item.disabled {
            theme.muted
        } else if model.is_item_focused(idx) {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.fg
        };
        spans.push(Span::styled(item.format_chip(), style));
    }
    Line::from(spans)
}

/// Renders a bounded slice of [`TimelineFeedModel`] rows with ASCII severity prefixes.
#[must_use]
pub fn render_timeline_feed_lines(
    model: &TimelineFeedModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let header_style = if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.muted
    };
    let mut lines = vec![Line::from(Span::styled(
        format!("{} ({} events)", model.label(), model.events().len()),
        header_style,
    ))];
    for ev in model.visible_events(max_rows) {
        let style = match ev.severity {
            ToastSeverity::Pass => theme.pass,
            ToastSeverity::Warn => theme.warn,
            ToastSeverity::Fail => theme.fail,
            ToastSeverity::Info => theme.fg,
        };
        lines.push(Line::from(Span::styled(ev.format_row(), style)));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::community::{ThemeRef, palette_for};
    use srx_icons::theme::{OutputCapability, ThemeId};
    use srx_kit::{CommandBarItem, TimelineEvent};
    use srx_proto::FidelityProfile;

    fn nocolor_theme() -> TuiWidgetTheme {
        let palette = palette_for(ThemeRef::Builtin(ThemeId::SharbhDark), false);
        TuiWidgetTheme::from_palette(&palette, OutputCapability::NoColor, FidelityProfile::Plain)
    }

    #[test]
    fn batch10_presenters_emit_ascii_markers_respect_collapse_and_bounds() {
        let theme = nocolor_theme();

        let mut section = CollapsibleSectionModel::new(
            1,
            "Details",
            vec![
                "line 1".to_owned(),
                "line 2".to_owned(),
                "line 3".to_owned(),
            ],
            false,
        );
        let collapsed = render_collapsible_section_lines(&section, 2, &theme);
        assert_eq!(collapsed.len(), 1);
        assert!(collapsed[0].to_string().contains("[>] Details"));
        section.set_expanded(true);
        let expanded = render_collapsible_section_lines(&section, 2, &theme);
        assert_eq!(expanded.len(), 3);
        assert!(expanded[0].to_string().contains("[v] Details"));

        let meter = MeterGaugeModel::new(2, "Context", 0, 100, 90)
            .with_unit("%")
            .with_thresholds(60, 85, 0);
        let meter_text = render_meter_gauge_line(&meter, &theme).to_string();
        assert!(meter_text.contains("[#########-] 90% [CRIT]"));

        let mut tags =
            TagInputModel::new(3, "Scopes", vec!["rules".to_owned(), "skills".to_owned()]);
        tags.set_draft("hooks");
        let tags_text = render_tag_input_line(&tags, &theme).to_string();
        assert!(tags_text.contains("[rules] [skills]"));
        assert!(tags_text.contains("+ hooks"));

        let bar = CommandBarModel::new(
            4,
            "Toolbar",
            vec![
                CommandBarItem::button(1, "Run").with_shortcut("Enter"),
                CommandBarItem::separator(2),
                CommandBarItem::toggle(3, "Watch", true),
            ],
        );
        let bar_text = render_command_bar_line(&bar, &theme).to_string();
        assert!(bar_text.contains("[Run] (Enter)"));
        assert!(bar_text.contains("[x] Watch"));

        let feed = TimelineFeedModel::new(
            5,
            "Activity",
            vec![
                TimelineEvent::new(1, ToastSeverity::Pass, "09:00", "daemon", "started"),
                TimelineEvent::new(2, ToastSeverity::Warn, "09:01", "agent", "queued"),
                TimelineEvent::new(3, ToastSeverity::Fail, "09:02", "gate", "blocked"),
            ],
        );
        let feed_lines = render_timeline_feed_lines(&feed, 2, &theme);
        assert_eq!(feed_lines.len(), 3);
        assert!(feed_lines[0].to_string().contains("(3 events)"));
        assert!(
            feed_lines[1]
                .to_string()
                .contains("[v] 09:00 daemon: started")
        );
        assert!(
            feed_lines[2]
                .to_string()
                .contains("[!] 09:01 agent: queued")
        );
    }
}
