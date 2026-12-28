//! GPUI presenters for code-level Prangri M3B Batch 4 models (`38/43` catalog parity).

use gpui::{AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use srx_kit::{
    ActionListModel, AlertBannerModel, PaginationBarModel, PropertyInspectorModel, RadioGroupModel,
    RadioOrientation, RangeSliderModel, ToastSeverity, should_show_focus_ring,
};

use super::controls::ControlStyle;

fn show_ring(style: &ControlStyle) -> bool {
    should_show_focus_ring(
        style.focus_modality,
        style.high_contrast,
        style.tv_10ft,
        false,
    )
}

/// Renders a bounded single- or dual-thumb [`RangeSliderModel`] as a styled [`Div`].
pub fn render_range_slider_div(
    id: impl Into<String>,
    model: &RangeSliderModel,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let id = id.into();
    let selector = format!("range-slider:{id}");
    let ring = model.is_focused() && show_ring(style);
    let fg = if model.is_disabled() {
        style.muted
    } else {
        style.fg
    };
    let start_pct = if model.is_range() {
        f32::from(model.thumb_ratio_bps(model.low())) / 10_000.0
    } else {
        0.0
    };
    let end_pct = f32::from(model.thumb_ratio_bps(model.high())) / 10_000.0;
    let width_pct = (end_pct - start_pct).clamp(0.0, 1.0);

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .min_h(px(min_target))
        .px(px(10.0))
        .py(px(6.0))
        .gap(px(5.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .justify_between()
                .w_full()
                .min_w_0()
                .gap(px(6.0))
                .text_xs()
                .child(div().text_color(fg).child(model.label().to_owned()))
                .child(
                    div()
                        .text_color(if model.is_read_only() {
                            style.muted
                        } else {
                            style.accent
                        })
                        .child(model.format_display()),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(style.border)
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(gpui::relative(start_pct.clamp(0.0, 1.0)))
                        .w(gpui::relative(width_pct))
                        .rounded(px(3.0))
                        .bg(if model.is_disabled() {
                            style.muted
                        } else {
                            style.accent
                        }),
                ),
        )
}

/// Renders a bounded [`RangeSliderModel`] element.
pub fn render_range_slider(
    id: &'static str,
    model: &RangeSliderModel,
    style: &ControlStyle,
) -> AnyElement {
    render_range_slider_div(id, model, style).into_any_element()
}

/// Renders a mutually exclusive [`RadioGroupModel`] as a styled [`Div`].
pub fn render_radio_group_div(
    id: impl Into<String>,
    model: &RadioGroupModel,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let id = id.into();
    let selector = format!("radio-group:{id}");
    let selected = model.selected_index();
    let active = model.active_index();
    let ring = model.is_focused() && show_ring(style);

    let mut items = div()
        .flex()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap(px(6.0));
    items = match model.orientation() {
        RadioOrientation::Vertical => items.flex_col(),
        RadioOrientation::Horizontal => items.flex_row().flex_wrap(),
    };
    for (idx, opt) in model.options().iter().enumerate() {
        let is_selected = selected == Some(idx);
        let is_active = active == Some(idx);
        let border_c = if is_selected || (is_active && ring) {
            style.accent
        } else {
            style.border
        };
        let fg_c = if opt.disabled {
            style.muted
        } else if is_selected {
            style.accent
        } else {
            style.fg
        };
        items = items.child(
            div()
                .flex()
                .items_center()
                .min_w_0()
                .min_h(px(min_target.min(28.0)))
                .px(px(8.0))
                .py(px(3.0))
                .rounded(px((style.radius_px - 2.0).max(0.0)))
                .bg(style.bg)
                .border_1()
                .border_color(border_c)
                .text_xs()
                .text_color(fg_c)
                .child(opt.format_marker(is_selected)),
        );
    }

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap(px(5.0))
        .child(
            div()
                .text_xs()
                .text_color(style.muted)
                .child(model.label().to_owned()),
        )
        .child(items)
}

/// Renders a mutually exclusive [`RadioGroupModel`] element.
pub fn render_radio_group(
    id: &'static str,
    model: &RadioGroupModel,
    style: &ControlStyle,
) -> AnyElement {
    render_radio_group_div(id, model, style).into_any_element()
}

/// Renders a responsive [`PaginationBarModel`] as a styled [`Div`].
pub fn render_pagination_bar_div(
    id: impl Into<String>,
    model: &PaginationBarModel,
    max_chars: usize,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let id = id.into();
    let selector = format!("pagination-bar:{id}");
    let ring = model.is_focused() && show_ring(style);

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .min_h(px(min_target))
        .gap(px(8.0))
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(
            div()
                .text_color(style.muted)
                .child(model.label().to_owned()),
        )
        .child(
            div()
                .text_color(style.fg)
                .child(model.format_bar(max_chars)),
        )
}

/// Renders a responsive [`PaginationBarModel`] element.
pub fn render_pagination_bar(
    id: &'static str,
    model: &PaginationBarModel,
    max_chars: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_pagination_bar_div(id, model, max_chars, style).into_any_element()
}

/// Renders a filterable key/value [`PropertyInspectorModel`] as a styled [`Div`].
pub fn render_property_inspector_div(
    id: impl Into<String>,
    model: &PropertyInspectorModel,
    max_rows: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("property-inspector:{id}");
    let mut container = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(4.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(style.border)
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .w_full()
                .min_w_0()
                .text_xs()
                .text_color(style.muted)
                .child(model.label().to_owned())
                .child(format!("{} rows", model.filtered_count())),
        );

    for entry in model.visible_entries(max_rows) {
        let ro_tag = if entry.read_only { " [RO]" } else { "" };
        container = container.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .justify_between()
                .w_full()
                .min_w_0()
                .overflow_hidden()
                .gap(px(6.0))
                .text_xs()
                .child(
                    div()
                        .min_w_0()
                        .text_color(style.muted)
                        .child(format!("[{}] {}{}", entry.section, entry.key, ro_tag)),
                )
                .child(
                    div()
                        .min_w_0()
                        .text_color(style.fg)
                        .child(entry.value.clone()),
                ),
        );
    }
    container
}

/// Renders a filterable [`PropertyInspectorModel`] element.
pub fn render_property_inspector(
    id: &'static str,
    model: &PropertyInspectorModel,
    max_rows: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_property_inspector_div(id, model, max_rows, style).into_any_element()
}

/// Renders an inline [`AlertBannerModel`]; collapses to `0x0` when dismissed.
pub fn render_alert_banner_div(
    id: impl Into<String>,
    model: &AlertBannerModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("alert-banner:{id}");
    if model.is_dismissed() {
        return div()
            .debug_selector(move || selector.clone())
            .w_0()
            .h_0()
            .overflow_hidden();
    }
    let border_c = match model.severity() {
        ToastSeverity::Fail => style.danger,
        ToastSeverity::Pass | ToastSeverity::Warn => style.accent,
        ToastSeverity::Info => style.border,
    };
    let fg_c = if model.severity() == ToastSeverity::Fail {
        style.danger
    } else {
        style.fg
    };

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(border_c)
        .text_xs()
        .text_color(fg_c)
        .child(model.format_banner())
}

/// Renders an inline [`AlertBannerModel`] element.
pub fn render_alert_banner(
    id: &'static str,
    model: &AlertBannerModel,
    style: &ControlStyle,
) -> AnyElement {
    render_alert_banner_div(id, model, style).into_any_element()
}
