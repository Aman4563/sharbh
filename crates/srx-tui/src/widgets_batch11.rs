//! Ratatui presenters for M3b Batch 11 `srx-kit` Prangri widget models.

use crate::widgets::TuiWidgetTheme;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use srx_kit::{
    CopyableCodeChipModel, DualRangeSliderModel, JsonTreeInspectorModel, LinkButtonModel,
    RangeThumb, TransferListModel, TransferSide,
};

fn dual_range_track_ascii(low_bps: u16, high_bps: u16) -> String {
    const CELLS: usize = 12;
    let lo = (usize::from(low_bps.min(10_000)) * CELLS) / 10_000;
    let hi = (usize::from(high_bps.min(10_000)) * CELLS) / 10_000;
    let start = lo.min(CELLS.saturating_sub(1));
    let end = hi.max(start + 1).min(CELLS);
    let mut out = String::with_capacity(CELLS);
    for i in 0..CELLS {
        out.push(if i >= start && i < end { '=' } else { '.' });
    }
    out
}

/// Renders a [`CopyableCodeChipModel`] using `display_value()` only (never exposes masked secrets).
#[must_use]
pub fn render_copyable_code_chip_line(
    model: &CopyableCodeChipModel,
    theme: &TuiWidgetTheme,
) -> Line<'static> {
    let label_style = if model.is_disabled() {
        theme.muted
    } else if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    let mut spans = vec![
        Span::styled(format!("{}: ", model.label()), label_style),
        Span::styled(
            format!("[{}]", model.display_value()),
            if model.is_disabled() {
                theme.muted
            } else {
                theme.accent
            },
        ),
    ];
    if model.is_masked() {
        let mask_tag = if model.is_revealed() {
            " [REVEALED]"
        } else {
            " [MASKED]"
        };
        spans.push(Span::styled(mask_tag, theme.warn));
    }
    if model.is_copied() {
        spans.push(Span::styled(" [COPIED]", theme.pass));
    }
    if model.is_disabled() {
        spans.push(Span::styled(" [disabled]", theme.muted));
    }
    Line::from(spans)
}

/// Renders a [`DualRangeSliderModel`] as one non-color-safe ASCII track line.
#[must_use]
pub fn render_dual_range_slider_line(
    model: &DualRangeSliderModel,
    theme: &TuiWidgetTheme,
) -> Line<'static> {
    let track = dual_range_track_ascii(model.low_ratio_bps(), model.high_ratio_bps());
    let unit_suffix = if model.unit().is_empty() {
        String::new()
    } else {
        format!(" {}", model.unit())
    };
    let thumb_tag = match model.active_thumb() {
        RangeThumb::Low => "[LO]",
        RangeThumb::High => "[HI]",
    };
    let track_style = if model.is_disabled() {
        theme.muted
    } else if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.fg
    };
    let mut spans = vec![
        Span::styled(format!("{}: ", model.label()), theme.fg),
        Span::styled(format!("[{track}]"), track_style),
        Span::styled(
            format!(
                " {}..={}{unit_suffix} {thumb_tag}",
                model.low(),
                model.high()
            ),
            theme.muted,
        ),
    ];
    if model.is_disabled() {
        spans.push(Span::styled(" [disabled]", theme.muted));
    }
    Line::from(spans)
}

/// Renders a [`LinkButtonModel`] showing target kind tag and validated `href` or `[invalid]`.
#[must_use]
pub fn render_link_button_line(model: &LinkButtonModel, theme: &TuiWidgetTheme) -> Line<'static> {
    let label_style = if model.is_disabled() {
        theme.muted
    } else if model.is_focused() {
        theme.accent.add_modifier(Modifier::BOLD)
    } else {
        theme.accent
    };
    let mut spans = vec![
        Span::styled(format!("{} ", model.kind().tag()), theme.muted),
        Span::styled(model.label().to_owned(), label_style),
    ];
    if let Some(href) = model.href() {
        spans.push(Span::styled(format!(" ({href})"), theme.muted));
    } else {
        spans.push(Span::styled(" [invalid]", theme.fail));
    }
    if model.is_visited() {
        spans.push(Span::styled(" [visited]", theme.pass));
    }
    if model.is_disabled() {
        spans.push(Span::styled(" [disabled]", theme.muted));
    }
    Line::from(spans)
}

/// Renders a [`JsonTreeInspectorModel`] as bounded header + visible indented rows.
#[must_use]
pub fn render_json_tree_inspector_lines(
    model: &JsonTreeInspectorModel,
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
        Span::styled(format!(" ({} nodes)", model.nodes().len()), theme.muted),
    ])];
    let visible = model.visible_nodes(max_rows.max(1));
    if visible.is_empty() {
        lines.push(Line::from(Span::styled("  (empty json)", theme.muted)));
        return lines;
    }
    let indices = model.visible_indices();
    let start = model.scroll_row().min(indices.len());
    for (offset, node) in visible.into_iter().enumerate() {
        let is_active = indices.get(start + offset).copied() == Some(model.active_index());
        let marker = if is_active { "> " } else { "  " };
        let style = if is_active {
            theme.accent.add_modifier(Modifier::BOLD)
        } else {
            theme.fg
        };
        lines.push(Line::from(Span::styled(
            format!("{marker}{}", node.format_row()),
            style,
        )));
    }
    lines
}

/// Renders a [`TransferListModel`] as bounded header + `Available` and `Selected` sections.
#[must_use]
pub fn render_transfer_list_lines(
    model: &TransferListModel,
    max_rows: usize,
    theme: &TuiWidgetTheme,
) -> Vec<Line<'static>> {
    let limit = max_rows.max(1);
    let mut header = vec![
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
                " (avail={} sel={})",
                model.available().len(),
                model.selected().len()
            ),
            theme.muted,
        ),
    ];
    if model.is_disabled() {
        header.push(Span::styled(" [disabled]", theme.muted));
    }
    let mut lines = vec![Line::from(header)];
    for (side, heading, items) in [
        (TransferSide::Available, "Available", model.available()),
        (TransferSide::Selected, "Selected", model.selected()),
    ] {
        let side_active = model.active_side() == side;
        let side_marker = if side_active { "*" } else { " " };
        lines.push(Line::from(Span::styled(
            format!("{side_marker} {heading} ({})", items.len()),
            if side_active {
                theme.accent
            } else {
                theme.muted
            },
        )));
        for (idx, item) in items.iter().take(limit).enumerate() {
            let row_active = side_active && idx == model.active_index();
            let prefix = if row_active { "  > " } else { "    " };
            let style = if model.is_disabled() {
                theme.muted
            } else if row_active {
                theme.accent.add_modifier(Modifier::BOLD)
            } else {
                theme.fg
            };
            lines.push(Line::from(Span::styled(
                format!("{prefix}{}", item.label),
                style,
            )));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_icons::community::{ThemeRef, palette_for};
    use srx_icons::theme::{OutputCapability, ThemeId};
    use srx_kit::{JsonTreeNode, JsonValueKind, LinkTargetKind, TransferItem};
    use srx_proto::FidelityProfile;

    fn test_theme() -> TuiWidgetTheme {
        let spec = palette_for(ThemeRef::Builtin(ThemeId::SharbhDark), false);
        TuiWidgetTheme::from_palette(&spec, OutputCapability::NoColor, FidelityProfile::Plain)
    }

    #[test]
    fn renders_all_m3b_batch11_presenters() {
        let theme = test_theme();

        let mut chip = CopyableCodeChipModel::new(1, "Pair Code", "SECRET-999").with_masked(true);
        let masked_text = render_copyable_code_chip_line(&chip, &theme).to_string();
        assert!(!masked_text.contains("SECRET-999"));
        assert!(masked_text.contains("[********]"));
        assert!(masked_text.contains("[MASKED]"));
        chip.toggle_reveal();
        assert!(chip.mark_copied());
        let revealed_text = render_copyable_code_chip_line(&chip, &theme).to_string();
        assert!(revealed_text.contains("SECRET-999"));
        assert!(revealed_text.contains("[REVEALED]"));
        assert!(revealed_text.contains("[COPIED]"));

        let mut slider = DualRangeSliderModel::new(2, "Budget", 0, 100, 25, 75, 5).with_unit("ms");
        slider.set_active_thumb(RangeThumb::High);
        let slider_text = render_dual_range_slider_line(&slider, &theme).to_string();
        assert!(slider_text.contains("25..=75 ms [HI]"));
        assert!(slider_text.contains('='));

        let mut valid_link =
            LinkButtonModel::new(3, "Docs", "https://docs.sharbh.dev", LinkTargetKind::Docs);
        let _ = valid_link.activate();
        let valid_text = render_link_button_line(&valid_link, &theme).to_string();
        assert!(valid_text.contains("[DOC] Docs (https://docs.sharbh.dev) [visited]"));

        let bad_link =
            LinkButtonModel::new(4, "Bad", "javascript:alert(1)", LinkTargetKind::External);
        let bad_text = render_link_button_line(&bad_link, &theme).to_string();
        assert!(bad_text.contains("[invalid]"));
        assert!(!bad_text.contains("javascript:"));

        let tree = JsonTreeInspectorModel::new(
            5,
            "Config",
            vec![
                JsonTreeNode::container(1, None, 0, "root", JsonValueKind::Object, true),
                JsonTreeNode::leaf(2, Some(0), 1, "mode", JsonValueKind::String, "strict"),
            ],
        );
        let tree_lines = render_json_tree_inspector_lines(&tree, 4, &theme);
        assert_eq!(tree_lines.len(), 3);
        assert!(tree_lines[0].to_string().contains("(2 nodes)"));
        assert!(tree_lines[1].to_string().starts_with("> "));
        assert!(tree_lines[2].to_string().contains("mode: strict"));

        let mut xfer = TransferListModel::new(
            6,
            "Capabilities",
            vec![TransferItem::new(1, "fs"), TransferItem::new(2, "net")],
            vec![TransferItem::new(3, "git")],
        );
        xfer.set_active_side(TransferSide::Selected);
        let xfer_lines = render_transfer_list_lines(&xfer, 3, &theme);
        assert!(xfer_lines[0].to_string().contains("(avail=2 sel=1)"));
        assert!(
            xfer_lines
                .iter()
                .any(|l| l.to_string().contains("* Selected (1)"))
        );
        assert!(xfer_lines.iter().any(|l| l.to_string().contains("  > git")));
    }
}
