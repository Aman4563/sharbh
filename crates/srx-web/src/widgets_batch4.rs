//! Zero-JS, zero-inline-style HTML presenters for M3b Batch 4 `srx-kit` widget models.

use crate::widgets::escape_html;
use srx_kit::{
    AlertBannerModel, PaginationBarModel, PropertyInspectorModel, RadioGroupModel,
    RangeSliderModel, ToastSeverity,
};

const fn alert_severity_class(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Pass => "srx-widget-pass",
        ToastSeverity::Warn => "srx-widget-warn",
        ToastSeverity::Fail => "srx-widget-fail",
        ToastSeverity::Info => "srx-widget-info",
    }
}

/// Renders a [`RangeSliderModel`] as zero-JS semantic HTML.
#[must_use]
pub fn render_range_slider_html(id: &str, model: &RangeSliderModel) -> String {
    let state_cls = if model.is_disabled() || model.is_read_only() {
        " srx-widget-muted"
    } else {
        ""
    };
    let (min, max) = model.bounds_range();
    format!(
        "<div class=\"srx-widget srx-widget-slider{state_cls}\" data-widget-id=\"{id}\" data-min=\"{min}\" data-max=\"{max}\">\
<span class=\"srx-widget-muted\">{label}:</span> {display}\
</div>",
        id = escape_html(id),
        label = escape_html(model.label()),
        display = escape_html(&model.format_display()),
    )
}

/// Renders a [`RadioGroupModel`] as zero-JS semantic HTML with non-color markers.
#[must_use]
pub fn render_radio_group_html(id: &str, model: &RadioGroupModel) -> String {
    let mut out = format!(
        "<div class=\"srx-widget srx-widget-radio-group\" data-widget-id=\"{id}\" role=\"radiogroup\" aria-label=\"{label}\">",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    let selected = model.selected_index();
    for (idx, opt) in model.options().iter().enumerate() {
        let is_sel = selected == Some(idx);
        let cls = if opt.disabled {
            "srx-widget-muted"
        } else if is_sel {
            "srx-widget-accent"
        } else {
            ""
        };
        out.push_str(&format!(
            "<span role=\"radio\" aria-checked=\"{is_sel}\" class=\"badge {cls}\">{}</span>",
            escape_html(&opt.format_marker(is_sel)),
        ));
    }
    out.push_str("</div>");
    out
}

/// Renders a [`PaginationBarModel`] as zero-JS semantic `<nav>` HTML.
#[must_use]
pub fn render_pagination_bar_html(
    id: &str,
    model: &PaginationBarModel,
    max_chars: usize,
) -> String {
    format!(
        "<nav class=\"srx-widget srx-widget-pagination\" data-widget-id=\"{id}\" aria-label=\"{label}\">{bar}</nav>",
        id = escape_html(id),
        label = escape_html(model.label()),
        bar = escape_html(&model.format_bar(max_chars)),
    )
}

/// Renders a [`PropertyInspectorModel`] as zero-JS semantic `<dl>` HTML.
#[must_use]
pub fn render_property_inspector_html(
    id: &str,
    model: &PropertyInspectorModel,
    max_rows: usize,
) -> String {
    let mut out = format!(
        "<dl class=\"srx-widget srx-widget-inspector\" data-widget-id=\"{id}\" aria-label=\"{label}\">",
        id = escape_html(id),
        label = escape_html(model.label()),
    );
    for entry in model.visible_entries(max_rows) {
        let ro = if entry.read_only { " [RO]" } else { "" };
        out.push_str(&format!(
            "<dt>[{}] {}</dt><dd>{}{ro}</dd>",
            escape_html(&entry.section),
            escape_html(&entry.key),
            escape_html(&entry.value),
        ));
    }
    out.push_str("</dl>");
    out
}

/// Renders an [`AlertBannerModel`], returning empty when dismissed.
#[must_use]
pub fn render_alert_banner_html(id: &str, model: &AlertBannerModel) -> String {
    if model.is_dismissed() {
        return String::new();
    }
    let sev_cls = alert_severity_class(model.severity());
    format!(
        "<div class=\"srx-widget srx-widget-alert {sev_cls}\" role=\"status\" data-widget-id=\"{id}\">{banner}</div>",
        id = escape_html(id),
        banner = escape_html(&model.format_banner()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kit::{PropertyEntry, RadioOption, RadioOrientation};

    #[test]
    fn batch4_html_presenters_escape_xss_emit_zero_js_and_respect_dismissal() {
        let xss = "<script>alert(1)</script>\" onclick=\"x";
        let slider = RangeSliderModel::single(1, xss, 0, 100, 1, 50).with_unit("%");
        let radio = RadioGroupModel::new(
            2,
            xss,
            vec![RadioOption::new(1, xss)],
            RadioOrientation::Horizontal,
        )
        .with_selected(0);
        let pager = PaginationBarModel::new(3, xss, 1, 4);
        let inspector = PropertyInspectorModel::new(
            4,
            xss,
            vec![PropertyEntry::new(1, xss, xss, xss).with_read_only(true)],
        );
        let mut alert =
            AlertBannerModel::new(5, ToastSeverity::Fail, xss, xss).with_dismissible(true);

        for html in [
            render_range_slider_html(xss, &slider),
            render_radio_group_html(xss, &radio),
            render_pagination_bar_html(xss, &pager, 32),
            render_property_inspector_html(xss, &inspector, 10),
            render_alert_banner_html(xss, &alert),
        ] {
            assert!(!html.contains("<script"));
            assert!(!html.contains("style="));
            assert!(html.contains("&lt;script&gt;"));
        }
        assert!(alert.dismiss());
        assert!(render_alert_banner_html("a", &alert).is_empty());
    }
}
