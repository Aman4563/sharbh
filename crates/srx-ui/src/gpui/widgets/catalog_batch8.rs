//! GPUI presenters for code-level Prangri M3B Batch 8 models (`58`-widget catalog parity).

use gpui::{AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use srx_kit::{
    HotkeyRecorderModel, MetricBarChartModel, NotificationCenterModel, RatingControlModel,
    TimeInputModel, ToastSeverity, should_show_focus_ring,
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

/// Renders a [`HotkeyRecorderModel`] with state tag and chord badge.
pub fn render_hotkey_recorder_div(
    id: impl Into<String>,
    model: &HotkeyRecorderModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("hotkey-recorder:{id}");
    let ring = model.is_focused() && show_ring(style);
    let state_tag = if model.is_recording() {
        " [REC]"
    } else if model.is_disabled() {
        " [-]"
    } else {
        ""
    };
    let border_c = if model.is_recording() || ring {
        style.accent
    } else {
        style.border
    };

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
        .p(px(8.0))
        .gap(px(6.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(border_c)
        .text_xs()
        .child(
            div()
                .text_color(if model.is_disabled() {
                    style.muted
                } else {
                    style.fg
                })
                .child(format!("{}{}", model.label(), state_tag)),
        )
        .child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if model.is_recording() {
                    style.accent
                } else {
                    style.border
                })
                .text_color(if model.is_disabled() {
                    style.muted
                } else {
                    style.fg
                })
                .child(model.display_chord()),
        )
}

/// Renders a [`HotkeyRecorderModel`] element.
pub fn render_hotkey_recorder(
    id: &'static str,
    model: &HotkeyRecorderModel,
    style: &ControlStyle,
) -> AnyElement {
    render_hotkey_recorder_div(id, model, style).into_any_element()
}

/// Renders a [`RatingControlModel`] with non-color ASCII star cells.
pub fn render_rating_control_div(
    id: impl Into<String>,
    model: &RatingControlModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("rating-control:{id}");
    let ring = model.is_focused() && show_ring(style);
    let tag = if model.is_disabled() {
        " [-]"
    } else if model.is_read_only() {
        " [RO]"
    } else {
        ""
    };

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
        .p(px(8.0))
        .gap(px(6.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(
            div()
                .text_color(if model.is_disabled() {
                    style.muted
                } else {
                    style.fg
                })
                .child(format!("{}{}", model.label(), tag)),
        )
        .child(
            div()
                .text_color(if model.is_disabled() {
                    style.muted
                } else {
                    style.accent
                })
                .child(model.format_stars()),
        )
}

/// Renders a [`RatingControlModel`] element.
pub fn render_rating_control(
    id: &'static str,
    model: &RatingControlModel,
    style: &ControlStyle,
) -> AnyElement {
    render_rating_control_div(id, model, style).into_any_element()
}

/// Renders a segmented [`TimeInputModel`] with active segment badge and formatted time.
pub fn render_time_input_div(
    id: impl Into<String>,
    model: &TimeInputModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("time-input:{id}");
    let ring = model.is_focused() && show_ring(style);
    let tag = if model.is_disabled() { " [-]" } else { "" };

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
        .p(px(8.0))
        .gap(px(6.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(
            div()
                .text_color(if model.is_disabled() {
                    style.muted
                } else {
                    style.fg
                })
                .child(format!(
                    "{} {}{}",
                    model.label(),
                    model.active_segment().tag(),
                    tag
                )),
        )
        .child(
            div()
                .text_color(if model.is_disabled() {
                    style.muted
                } else {
                    style.fg
                })
                .child(model.format_display()),
        )
}

/// Renders a [`TimeInputModel`] element.
pub fn render_time_input(
    id: &'static str,
    model: &TimeInputModel,
    style: &ControlStyle,
) -> AnyElement {
    render_time_input_div(id, model, style).into_any_element()
}

/// Renders an overflow-safe horizontal [`MetricBarChartModel`].
pub fn render_metric_bar_chart_div(
    id: impl Into<String>,
    model: &MetricBarChartModel,
    max_bars: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("metric-bar-chart:{id}");
    let ring = model.is_focused() && show_ring(style);
    let unit = model.unit();

    let mut rows = div().flex().flex_col().w_full().min_w_0().gap(px(4.0));
    for (idx, bar) in model.bars().iter().take(max_bars).enumerate() {
        let ratio_bp = model.bar_ratio_bps(bar.value);
        let fill_grow = f32::from(ratio_bp.max(1));
        let rest_grow = f32::from(10_000u16.saturating_sub(ratio_bp).max(1));
        let bar_color = match bar.severity {
            ToastSeverity::Fail => style.danger,
            ToastSeverity::Pass | ToastSeverity::Warn => style.accent,
            ToastSeverity::Info => style.muted,
        };
        let active = idx == model.active_index() && model.is_focused();
        rows = rows.child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .min_w_0()
                .gap(px(2.0))
                .text_xs()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .justify_between()
                        .w_full()
                        .min_w_0()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_color(if active { style.fg } else { style.muted })
                                .child(format!("{} {}", bar.severity_marker(), bar.label)),
                        )
                        .child(
                            div()
                                .text_color(style.fg)
                                .child(format!("{}{unit}", bar.value)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .w_full()
                        .min_w_0()
                        .h(px(6.0))
                        .rounded(px(2.0))
                        .overflow_hidden()
                        .bg(style.border)
                        .child(div().h(px(6.0)).flex_grow(fill_grow).bg(bar_color))
                        .child(div().h(px(6.0)).flex_grow(rest_grow)),
                ),
        );
    }

    div()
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
        .border_color(if ring { style.accent } else { style.border })
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .w_full()
                .min_w_0()
                .text_xs()
                .child(
                    div()
                        .text_color(style.muted)
                        .child(model.label().to_owned()),
                )
                .child(div().text_color(style.muted).child(if unit.is_empty() {
                    format!("max {}", model.effective_max_value())
                } else {
                    format!("max {}{unit}", model.effective_max_value())
                })),
        )
        .child(rows)
}

/// Renders a [`MetricBarChartModel`] element.
pub fn render_metric_bar_chart(
    id: &'static str,
    model: &MetricBarChartModel,
    max_bars: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_metric_bar_chart_div(id, model, max_bars, style).into_any_element()
}

/// Renders a [`NotificationCenterModel`] with unread badge and filter indicator.
pub fn render_notification_center_div(
    id: impl Into<String>,
    model: &NotificationCenterModel,
    max_rows: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("notification-center:{id}");
    let ring = model.is_focused() && show_ring(style);
    let filter_tag = if model.unread_only() {
        "[Unread]"
    } else {
        "[All]"
    };

    let mut rows = div().flex().flex_col().w_full().min_w_0().gap(px(3.0));
    for (idx, entry) in model.visible_entries(max_rows).into_iter().enumerate() {
        let active = idx == model.active_index() && model.is_focused();
        let row_color = match entry.severity {
            ToastSeverity::Fail => style.danger,
            ToastSeverity::Pass | ToastSeverity::Warn => style.fg,
            ToastSeverity::Info => {
                if entry.read {
                    style.muted
                } else {
                    style.fg
                }
            }
        };
        rows = rows.child(
            div()
                .min_w_0()
                .px(px(4.0))
                .py(px(2.0))
                .rounded(px(2.0))
                .border_1()
                .border_color(if active { style.accent } else { style.bg })
                .text_xs()
                .text_color(row_color)
                .child(entry.format_row()),
        );
    }

    div()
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
                .child(
                    div()
                        .text_color(style.muted)
                        .child(model.label().to_owned()),
                )
                .child(
                    div()
                        .text_color(if model.unread_count() > 0 {
                            style.accent
                        } else {
                            style.muted
                        })
                        .child(format!("{} unread · {filter_tag}", model.unread_count())),
                ),
        )
        .child(rows)
}

/// Renders a [`NotificationCenterModel`] element.
pub fn render_notification_center(
    id: &'static str,
    model: &NotificationCenterModel,
    max_rows: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_notification_center_div(id, model, max_rows, style).into_any_element()
}
