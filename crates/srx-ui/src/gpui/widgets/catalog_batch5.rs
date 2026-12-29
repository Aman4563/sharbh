//! GPUI presenters for code-level Prangri M3B Batch 5 models (`43`-widget catalog parity).

use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use srx_kit::{
    ActionListModel, ComboboxModel, KpiStatCardModel, SegmentedControlModel, TextAreaModel,
    ToastSeverity, TooltipPopoverModel, should_show_focus_ring,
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

/// Renders a bounded multi-line [`TextAreaModel`] as a styled [`Div`].
pub fn render_text_area_div(
    id: impl Into<String>,
    model: &TextAreaModel,
    max_rows: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("text-area:{id}");
    let ring = model.is_focused() && !model.is_disabled() && show_ring(style);
    let fg = if model.is_disabled() {
        style.muted
    } else {
        style.fg
    };
    let ro_tag = if model.is_read_only() { " [RO]" } else { "" };
    let empty = model.total_bytes() == 0 && model.line_count() == 1;

    let mut body = div().flex().flex_col().w_full().min_w_0().gap(px(2.0));
    if empty {
        body = body.child(
            div()
                .min_w_0()
                .text_xs()
                .text_color(style.muted)
                .child(model.placeholder().to_owned()),
        );
    } else {
        for idx in 0..model.line_count().min(max_rows) {
            let line = model.display_line(idx).unwrap_or_default();
            body = body.child(
                div()
                    .min_w_0()
                    .text_xs()
                    .text_color(fg)
                    .child(if line.is_empty() {
                        " ".to_owned()
                    } else {
                        line
                    }),
            );
        }
    }

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .min_h(px(56.0))
        .p(px(8.0))
        .gap(px(4.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .w_full()
                .min_w_0()
                .text_xs()
                .text_color(style.muted)
                .child(format!("{}{}", model.label(), ro_tag))
                .child(format!(
                    "{}L · {}B",
                    model.line_count(),
                    model.total_bytes()
                )),
        )
        .child(body)
}

/// Renders a bounded [`TextAreaModel`] element.
pub fn render_text_area(
    id: &'static str,
    model: &TextAreaModel,
    max_rows: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_text_area_div(id, model, max_rows, style).into_any_element()
}

/// Renders a filterable [`ComboboxModel`] as a styled [`Div`]; dropdown suppressed when sealed.
pub fn render_combobox_div(
    id: impl Into<String>,
    model: &ComboboxModel,
    max_rows: usize,
    sealed: bool,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let id = id.into();
    let selector = format!("combobox:{id}");
    let ring = model.is_focused() && show_ring(style);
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

    let mut container = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .w_full()
                .min_w_0()
                .min_h(px(min_target))
                .px(px(10.0))
                .py(px(5.0))
                .gap(px(6.0))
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
                .child(div().min_w_0().text_color(style.fg).child(display)),
        );

    if model.is_open() && !sealed {
        let active = model.active_filtered_index();
        let mut popup = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .p(px(4.0))
            .gap(px(2.0))
            .rounded(px((style.radius_px - 2.0).max(0.0)))
            .bg(style.bg)
            .border_1()
            .border_color(style.border);
        for (f_idx, &raw_idx) in model.filtered_indices().iter().take(max_rows).enumerate() {
            if let Some(opt) = model.options().get(raw_idx) {
                let is_active = active == Some(f_idx);
                let is_selected = model.selected_index() == Some(raw_idx);
                let fg = if opt.disabled {
                    style.muted
                } else if is_selected {
                    style.accent
                } else {
                    style.fg
                };
                popup = popup.child(
                    div()
                        .w_full()
                        .min_w_0()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(4.0))
                        .when(is_active && ring && !opt.disabled, |el| {
                            el.border_1().border_color(style.accent)
                        })
                        .text_xs()
                        .text_color(fg)
                        .child(opt.label.clone()),
                );
            }
        }
        container = container.child(popup);
    }
    container
}

/// Renders a filterable [`ComboboxModel`] element.
pub fn render_combobox(
    id: &'static str,
    model: &ComboboxModel,
    max_rows: usize,
    sealed: bool,
    style: &ControlStyle,
) -> AnyElement {
    render_combobox_div(id, model, max_rows, sealed, style).into_any_element()
}

/// Renders a horizontal [`SegmentedControlModel`] as a styled [`Div`].
pub fn render_segmented_control_div(
    id: impl Into<String>,
    model: &SegmentedControlModel,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let id = id.into();
    let selector = format!("segmented-control:{id}");
    let selected = model.selected_index();
    let active = model.active_index();
    let ring = model.is_focused() && show_ring(style);

    let mut row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap(px(4.0));
    for (idx, item) in model.items().iter().enumerate() {
        let is_selected = selected == Some(idx);
        let is_active = active == Some(idx);
        let border_c = if is_selected || (is_active && ring) {
            style.accent
        } else {
            style.border
        };
        let fg_c = if item.disabled {
            style.muted
        } else if is_selected {
            style.accent
        } else {
            style.fg
        };
        row = row.child(
            div()
                .flex()
                .items_center()
                .min_h(px(min_target.min(28.0)))
                .px(px(8.0))
                .py(px(3.0))
                .rounded(px((style.radius_px - 2.0).max(0.0)))
                .bg(style.bg)
                .border_1()
                .border_color(border_c)
                .text_xs()
                .text_color(fg_c)
                .child(item.format_marker(is_selected)),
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
        .child(row)
}

/// Renders a horizontal [`SegmentedControlModel`] element.
pub fn render_segmented_control(
    id: &'static str,
    model: &SegmentedControlModel,
    style: &ControlStyle,
) -> AnyElement {
    render_segmented_control_div(id, model, style).into_any_element()
}

/// Renders an anchored Band-1 [`TooltipPopoverModel`]; collapses to `0x0` when closed or sealed.
pub fn render_tooltip_popover_div(
    id: impl Into<String>,
    model: &TooltipPopoverModel,
    sealed: bool,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("tooltip-popover:{id}");
    if !model.is_open() || sealed {
        return div()
            .debug_selector(move || selector.clone())
            .w_0()
            .h_0()
            .overflow_hidden();
    }
    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .px(px(10.0))
        .py(px(6.0))
        .gap(px(2.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(style.accent)
        .text_xs()
        .child(
            div()
                .min_w_0()
                .text_color(style.fg)
                .child(model.title().to_owned()),
        )
        .child(
            div()
                .min_w_0()
                .text_color(style.muted)
                .child(model.body().to_owned()),
        )
}

/// Renders a Band-1 [`TooltipPopoverModel`] element.
pub fn render_tooltip_popover(
    id: &'static str,
    model: &TooltipPopoverModel,
    sealed: bool,
    style: &ControlStyle,
) -> AnyElement {
    render_tooltip_popover_div(id, model, sealed, style).into_any_element()
}

/// Renders a telemetry [`KpiStatCardModel`] with trend delta and clipped sparkline.
pub fn render_kpi_stat_card_div(
    id: impl Into<String>,
    model: &KpiStatCardModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("kpi-stat-card:{id}");
    let border_c = match model.severity() {
        ToastSeverity::Fail => style.danger,
        ToastSeverity::Pass | ToastSeverity::Warn => style.accent,
        ToastSeverity::Info => style.border,
    };
    let mut card = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(5.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(border_c)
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
                .child(
                    div()
                        .text_color(style.muted)
                        .child(model.title().to_owned()),
                )
                .child(div().text_color(border_c).child(model.format_delta())),
        )
        .child(
            div()
                .min_w_0()
                .text_xs()
                .text_color(style.fg)
                .child(format!("{}{}", model.value(), model.unit())),
        );

    if !model.samples().is_empty() {
        let mut spark = div()
            .flex()
            .flex_row()
            .items_end()
            .w_full()
            .min_w_0()
            .h(px(18.0))
            .gap(px(2.0))
            .overflow_hidden();
        for &s in model.samples() {
            let h = ((f32::from(s) / 10_000.0) * 18.0).clamp(2.0, 18.0);
            spark = spark.child(div().w(px(6.0)).h(px(h)).rounded(px(1.0)).bg(border_c));
        }
        card = card.child(spark);
    }
    card
}

/// Renders a telemetry [`KpiStatCardModel`] element.
pub fn render_kpi_stat_card(
    id: &'static str,
    model: &KpiStatCardModel,
    style: &ControlStyle,
) -> AnyElement {
    render_kpi_stat_card_div(id, model, style).into_any_element()
}
