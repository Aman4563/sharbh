//! Zero-JS, zero-inline-style HTML presenters for M3b Batch 3 `srx-kit` widget models.

use crate::widgets::escape_html;
use srx_kit::{
    ChipGroupModel, ContextMenuModel, LogLevel, LogStreamViewerModel, MenuItemKind,
    NumericStepperModel, ShortcutHelpSheetModel,
};

const fn log_level_class(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Error => "srx-widget-fail",
        LogLevel::Warn => "srx-widget-warn",
        LogLevel::Info => "srx-widget-info",
        LogLevel::Trace => "srx-widget-muted",
    }
}

/// Renders a [`NumericStepperModel`] as zero-JS semantic HTML.
#[must_use]
pub fn render_numeric_stepper_html(id: &str, model: &NumericStepperModel) -> String {
    let state_cls = if model.is_disabled() || model.is_read_only() {
        " srx-widget-muted"
    } else {
        ""
    };
    format!(
        "<div class=\"srx-widget srx-widget-stepper{state_cls}\" data-widget-id=\"{id}\">\
<span class=\"srx-widget-muted\">{label}:</span> \
<span class=\"srx-widget-marker\">[-]</span> {display} <span class=\"srx-widget-marker\">[+]</span>\
</div>",
        id = escape_html(id),
        label = escape_html(model.label()),
        display = escape_html(&model.format_display()),
    )
}

/// Renders a [`ChipGroupModel`] as zero-JS semantic HTML with non-color markers.
#[must_use]
pub fn render_chip_group_html(id: &str, model: &ChipGroupModel) -> String {
    let mut out = format!(
        "<div class=\"srx-widget srx-widget-chips\" data-widget-id=\"{id}\" aria-label=\"{label}\">",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    let active = model.active_index();
    for (idx, chip) in model.chips().iter().enumerate() {
        let cls = if chip.disabled {
            "srx-widget-muted"
        } else if chip.selected || active == Some(idx) {
            "srx-widget-accent"
        } else {
            ""
        };
        out.push_str(&format!(
            "<span class=\"badge {cls}\">{}</span>",
            escape_html(&chip.format_marker()),
        ));
    }
    out.push_str("</div>");
    out
}

/// Renders a [`ContextMenuModel`], returning empty when closed or while `safety_sealed` is true.
#[must_use]
pub fn render_context_menu_html(id: &str, model: &ContextMenuModel, safety_sealed: bool) -> String {
    if !model.is_open() || safety_sealed {
        return String::new();
    }
    let mut out = format!(
        "<ul class=\"srx-widget srx-widget-menu\" data-widget-id=\"{id}\" role=\"menu\" aria-label=\"{label}\">",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    let active = model.active_index();
    for (idx, item) in model.items().iter().enumerate() {
        match item.kind {
            MenuItemKind::Separator => {
                out.push_str("<li role=\"separator\">---</li>");
            }
            MenuItemKind::Action => {
                let marker = if item.disabled {
                    "[-]"
                } else if active == Some(idx) {
                    "[>]"
                } else {
                    "[ ]"
                };
                let cls = if item.disabled {
                    "srx-widget-muted"
                } else if active == Some(idx) {
                    "srx-widget-accent"
                } else {
                    ""
                };
                let shortcut = item
                    .shortcut
                    .as_deref()
                    .map(|s| format!(" ({})", escape_html(s)))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "<li role=\"menuitem\" class=\"{cls}\"><span class=\"srx-widget-marker\">{marker}</span> {}{shortcut}</li>",
                    escape_html(&item.label),
                ));
            }
        }
    }
    out.push_str("</ul>");
    out
}

/// Renders a ring-bounded [`LogStreamViewerModel`] as zero-JS escaped HTML.
#[must_use]
pub fn render_log_stream_html(id: &str, model: &LogStreamViewerModel, max_rows: usize) -> String {
    let mut out = format!(
        "<div class=\"srx-widget srx-widget-log-stream\" data-widget-id=\"{id}\" aria-label=\"{label}\">",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    for entry in model.visible_entries(max_rows) {
        let cls = log_level_class(entry.level);
        out.push_str(&format!(
            "<div class=\"{cls}\"><span class=\"srx-widget-marker\">{}</span> <code>{}</code> {}</div>",
            escape_html(entry.level.marker()),
            escape_html(&entry.source),
            escape_html(&entry.message),
        ));
    }
    out.push_str("</div>");
    out
}

/// Renders a [`ShortcutHelpSheetModel`], returning empty when closed or while `safety_sealed` is true.
#[must_use]
pub fn render_shortcut_help_html(
    id: &str,
    model: &ShortcutHelpSheetModel,
    safety_sealed: bool,
    max_rows: usize,
) -> String {
    if !model.is_open() || safety_sealed {
        return String::new();
    }
    let mut out = format!(
        "<div class=\"srx-widget srx-widget-shortcuts\" data-widget-id=\"{id}\" aria-label=\"{title}\"><ul>",
        id = escape_html(id),
        title = escape_html(model.title()),
    );
    for idx in model.filtered_indices().into_iter().take(max_rows) {
        let Some(entry) = model.entries().get(idx) else {
            continue;
        };
        out.push_str(&format!(
            "<li><span class=\"badge\">{}</span> <code>{}</code> {}</li>",
            escape_html(&entry.category),
            escape_html(&entry.chord),
            escape_html(&entry.description),
        ));
    }
    out.push_str("</ul></div>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{ChipItem, LogEntry, MenuItem, ShortcutEntry};

    #[test]
    fn batch3_html_presenters_escape_xss_emit_zero_js_and_respect_safety_seal() {
        let xss = "<script>alert(1)</script>\" onclick=\"x";
        let stepper = NumericStepperModel::new(1, xss, 0, 100, 1, 10).with_unit("px");
        let chips = ChipGroupModel::new(
            2,
            xss,
            vec![ChipItem::new(1, xss).with_selected(true)],
            false,
        );
        let menu = ContextMenuModel::new(
            3,
            xss,
            vec![MenuItem::action(1, xss).with_shortcut(xss)],
            0,
            0,
            true,
        );
        let mut logs = LogStreamViewerModel::new(4, xss);
        logs.push_entry(LogEntry::new(1, 1, LogLevel::Error, xss, xss));
        let sheet =
            ShortcutHelpSheetModel::new(5, xss, vec![ShortcutEntry::new(1, xss, xss, xss)], true);

        assert!(render_context_menu_html("m", &menu, true).is_empty());
        assert!(render_shortcut_help_html("s", &sheet, true, 10).is_empty());

        for html in [
            render_numeric_stepper_html(xss, &stepper),
            render_chip_group_html(xss, &chips),
            render_context_menu_html(xss, &menu, false),
            render_log_stream_html(xss, &logs, 10),
            render_shortcut_help_html(xss, &sheet, false, 10),
        ] {
            assert!(!html.contains("<script"));
            assert!(!html.contains("style="));
            assert!(html.contains("&lt;script&gt;"));
        }
    }
}
