//! GPUI presenters for code-level Prangri M3B controls and composites (`K-INV-15a`).

use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use srx_kit::{
    ActionListModel, MAX_VISUAL_INDENT, SelectModel, StatusToastBarModel, ThemePickerModel,
    ToastSeverity, ToggleModel, TreeViewModel, should_show_focus_ring,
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

fn severity_color(severity: ToastSeverity, style: &ControlStyle) -> gpui::Rgba {
    match severity {
        ToastSeverity::Fail => style.danger,
        ToastSeverity::Pass | ToastSeverity::Info => style.accent,
        ToastSeverity::Warn => style.fg,
    }
}

/// Renders a [`ToggleModel`] (`Checkbox` or `Switch`) as a composable [`Div`].
pub fn render_toggle_div(id: impl Into<String>, model: &ToggleModel, style: &ControlStyle) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && !model.is_disabled() && show_ring(style);
    let fg = if model.is_disabled() {
        style.muted
    } else if model.is_invalid() {
        style.danger
    } else if model.is_checked() {
        style.accent
    } else {
        style.fg
    };
    let border = if ring {
        style.accent
    } else if model.is_invalid() {
        style.danger
    } else {
        style.border
    };
    let selector = format!("toggle:{}", id.into());
    let mut row = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_row()
        .items_center()
        .min_h(px(min_target))
        .px(px(10.0))
        .gap(px(8.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(border)
        .text_color(fg)
        .child(model.marker())
        .child(model.label().to_owned());

    if let Some(detail) = model.detail()
        && !detail.is_empty()
    {
        row = row.child(div().text_color(style.muted).child(detail.to_owned()));
    }
    row
}

/// Renders a [`ToggleModel`] (`Checkbox` or `Switch`) with non-color ASCII marker.
pub fn render_toggle(id: &'static str, model: &ToggleModel, style: &ControlStyle) -> AnyElement {
    render_toggle_div(id, model, style).into_any_element()
}

/// Renders a [`SelectModel`] trigger and optional bounded popup list.
pub fn render_select(id: &'static str, model: &SelectModel, style: &ControlStyle) -> AnyElement {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && !model.is_disabled() && show_ring(style);
    let border = if ring { style.accent } else { style.border };
    let fg = if model.is_disabled() {
        style.muted
    } else {
        style.fg
    };
    let chevron = if model.is_open() { "[^]" } else { "[v]" };
    let selector = format!("select:{id}");
    let trigger = div()
        .debug_selector(move || format!("select-trigger:{id}"))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .min_h(px(min_target))
        .px(px(10.0))
        .gap(px(8.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(border)
        .text_color(fg)
        .child(format!("{}: {}", model.label(), model.display_label()))
        .child(chevron);

    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(2.0))
        .child(trigger);

    if model.is_open() && !model.is_disabled() {
        let mut popup = div()
            .debug_selector(move || format!("select-popup:{id}"))
            .flex()
            .flex_col()
            .min_w_0()
            .rounded(px((style.radius_px - 2.0).max(0.0)))
            .bg(style.bg)
            .border_1()
            .border_color(style.border);

        for (idx, item) in model.options().iter().take(8).enumerate() {
            let is_sel = model.selected_index() == Some(idx);
            let is_focus = model.focused_index() == Some(idx);
            let mark = if item.disabled {
                "[-]"
            } else if is_sel {
                "[*]"
            } else if is_focus {
                "[>]"
            } else {
                "[ ]"
            };
            let item_fg = if item.disabled {
                style.muted
            } else if is_sel || is_focus {
                style.accent
            } else {
                style.fg
            };
            popup = popup.child(
                div()
                    .debug_selector(move || format!("select-option:{id}:{idx}"))
                    .flex()
                    .flex_row()
                    .items_center()
                    .min_h(px(min_target))
                    .px(px(10.0))
                    .gap(px(6.0))
                    .text_color(item_fg)
                    .child(format!("{mark} {}", item.label)),
            );
        }
        root = root.child(popup);
    }

    root.into_any_element()
}

/// Renders a tickless [`StatusToastBarModel`] with persistent segments and active toasts.
pub fn render_status_toast_bar(
    id: &'static str,
    model: &StatusToastBarModel,
    now_ms: u64,
    safety_sealed: bool,
    style: &ControlStyle,
) -> AnyElement {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && show_ring(style);
    let selector = format!("status-toast-bar:{id}");

    let mut bar = div()
        .debug_selector(move || format!("status-bar:{id}"))
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .min_h(px(min_target))
        .px(px(10.0))
        .py(px(4.0))
        .gap(px(10.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border });

    for seg in model.segments() {
        bar = bar.child(
            div()
                .text_color(severity_color(seg.severity, style))
                .child(format!("{} {}", seg.severity.marker(), seg.label)),
        );
    }

    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .gap(px(4.0));

    if !safety_sealed {
        for toast in model.toasts().iter().rev() {
            if toast.is_expired_at(now_ms) {
                continue;
            }
            let tid = toast.id;
            root = root.child(
                div()
                    .debug_selector(move || format!("toast:{id}:{tid}"))
                    .flex()
                    .flex_row()
                    .items_center()
                    .min_h(px(min_target))
                    .px(px(10.0))
                    .gap(px(8.0))
                    .rounded(px((style.radius_px - 2.0).max(0.0)))
                    .bg(style.bg)
                    .border_1()
                    .border_color(severity_color(toast.severity, style))
                    .text_color(severity_color(toast.severity, style))
                    .child(format!("{} {}", toast.severity.marker(), toast.message)),
            );
        }
    }

    root.child(bar).into_any_element()
}

/// Renders a presets-only [`ThemePickerModel`] as a composable [`Div`].
pub fn render_theme_picker_div(
    id: &'static str,
    model: &ThemePickerModel,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && show_ring(style);
    let cvd_tag = if model.cvd_safe() {
        "[CVD:ON]"
    } else {
        "[CVD:OFF]"
    };
    let selector = format!("theme-picker:{id}");

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .min_h(px(min_target))
        .px(px(10.0))
        .gap(px(8.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_color(style.fg)
        .child(format!(
            "{}: {} [{}]",
            model.label(),
            model.selected_theme().slug(),
            model.polarity().as_str()
        ))
        .child(
            div()
                .text_color(if model.cvd_safe() {
                    style.accent
                } else {
                    style.muted
                })
                .child(cvd_tag),
        )
}

/// Renders a presets-only [`ThemePickerModel`] over `ThemeId::ALL` and CVD-safe toggle state.
pub fn render_theme_picker(
    id: &'static str,
    model: &ThemePickerModel,
    style: &ControlStyle,
) -> AnyElement {
    render_theme_picker_div(id, model, style).into_any_element()
}

/// Renders a filtered, bounded-indent [`TreeViewModel`].
pub fn render_tree_view(
    id: &'static str,
    model: &TreeViewModel,
    style: &ControlStyle,
) -> AnyElement {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && show_ring(style);
    let selector = format!("tree-view:{id}");
    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(2.0))
        .bg(style.bg)
        .rounded(px(style.radius_px))
        .border_1()
        .border_color(if ring { style.accent } else { style.border });

    for idx in model.filtered_visible_indices() {
        let Some(node) = model.nodes().get(idx) else {
            continue;
        };
        let is_active = model.active_node() == Some(idx);
        let indent_px = f32::from(node.visual_indent().min(MAX_VISUAL_INDENT)) * 12.0;
        let marker = if node.is_branch {
            if node.expanded { "[-]" } else { "[+]" }
        } else {
            " * "
        };
        let fg = if node.disabled {
            style.muted
        } else if is_active {
            style.accent
        } else {
            style.fg
        };
        let node_id = node.id;
        root = root.child(
            div()
                .debug_selector(move || format!("tree-node:{id}:{node_id}"))
                .flex()
                .flex_row()
                .items_center()
                .min_h(px(min_target))
                .pl(px(10.0 + indent_px))
                .pr(px(10.0))
                .gap(px(6.0))
                .when(is_active && ring && !node.disabled, |el| {
                    el.border_1().border_color(style.accent)
                })
                .text_color(fg)
                .child(format!("{marker} {}", node.label)),
        );
    }

    root.into_any_element()
}
