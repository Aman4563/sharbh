//! GPUI presenters for code-level Prangri M3B Batch 3 models (`33/43` catalog parity).

use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use srx_kit::{
    ActionListModel, ChipGroupModel, ContextMenuModel, LogStreamViewerModel, MenuItemKind,
    NumericStepperModel, ShortcutHelpSheetModel, should_show_focus_ring,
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

/// Renders a bounded [`NumericStepperModel`] as a styled [`Div`].
pub fn render_numeric_stepper_div(
    id: impl Into<String>,
    model: &NumericStepperModel,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let id = id.into();
    let selector = format!("numeric-stepper:{id}");
    let ring = model.is_focused() && show_ring(style);
    let fg = if model.is_disabled() {
        style.muted
    } else {
        style.fg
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
        .min_h(px(min_target))
        .gap(px(8.0))
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .child(
            div()
                .text_xs()
                .text_color(fg)
                .child(model.label().to_owned()),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(style.border)
                        .text_xs()
                        .text_color(fg)
                        .child("[-]"),
                )
                .child(
                    div()
                        .px(px(8.0))
                        .text_xs()
                        .text_color(if model.is_read_only() {
                            style.muted
                        } else {
                            fg
                        })
                        .child(model.format_display()),
                )
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(style.border)
                        .text_xs()
                        .text_color(fg)
                        .child("[+]"),
                ),
        )
}

/// Renders a bounded [`NumericStepperModel`] element.
pub fn render_numeric_stepper(
    id: &'static str,
    model: &NumericStepperModel,
    style: &ControlStyle,
) -> AnyElement {
    render_numeric_stepper_div(id, model, style).into_any_element()
}

/// Renders a roving [`ChipGroupModel`] with wrapped chip markers as a styled [`Div`].
pub fn render_chip_group_div(
    id: impl Into<String>,
    model: &ChipGroupModel,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let id = id.into();
    let selector = format!("chip-group:{id}");
    let active = model.active_index();
    let ring = model.is_focused() && show_ring(style);

    let mut row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap(px(6.0));
    for (idx, chip) in model.chips().iter().enumerate() {
        let is_active = active == Some(idx);
        let border_c = if chip.selected || (is_active && ring) {
            style.accent
        } else {
            style.border
        };
        let fg_c = if chip.disabled {
            style.muted
        } else if chip.selected {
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
                .child(chip.format_marker()),
        );
    }

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap(px(6.0))
        .child(
            div()
                .text_xs()
                .text_color(style.muted)
                .child(model.label().to_owned()),
        )
        .child(row)
}

/// Renders a roving [`ChipGroupModel`] element.
pub fn render_chip_group(
    id: &'static str,
    model: &ChipGroupModel,
    style: &ControlStyle,
) -> AnyElement {
    render_chip_group_div(id, model, style).into_any_element()
}

/// Renders a flat non-cascading Band-1 [`ContextMenuModel`]; collapses when closed or sealed.
pub fn render_context_menu_div(
    id: impl Into<String>,
    model: &ContextMenuModel,
    sealed: bool,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("context-menu:{id}");
    if !model.is_open() || sealed {
        return div()
            .debug_selector(move || selector.clone())
            .w_0()
            .h_0()
            .overflow_hidden();
    }
    let active = model.active_index();
    let ring = model.is_focused() && show_ring(style);

    let mut container = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(6.0))
        .gap(px(3.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .child(
            div()
                .text_xs()
                .text_color(style.muted)
                .child(model.label().to_owned()),
        );

    for (idx, item) in model.items().iter().enumerate() {
        if item.kind == MenuItemKind::Separator {
            container = container.child(div().w_full().h(px(1.0)).bg(style.border));
            continue;
        }
        let is_active = active == Some(idx);
        let fg = if item.disabled { style.muted } else { style.fg };
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .gap(px(8.0))
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .when(is_active, |el| el.border_1().border_color(style.accent))
            .child(
                div()
                    .min_w_0()
                    .text_xs()
                    .text_color(fg)
                    .child(item.label.clone()),
            );
        if let Some(shortcut) = &item.shortcut {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(style.muted)
                    .child(shortcut.clone()),
            );
        }
        container = container.child(row);
    }
    container
}

/// Renders a flat Band-1 [`ContextMenuModel`] element.
pub fn render_context_menu(
    id: &'static str,
    model: &ContextMenuModel,
    sealed: bool,
    style: &ControlStyle,
) -> AnyElement {
    render_context_menu_div(id, model, sealed, style).into_any_element()
}

/// Renders a ring-bounded [`LogStreamViewerModel`] as a styled [`Div`].
pub fn render_log_stream_viewer_div(
    id: impl Into<String>,
    model: &LogStreamViewerModel,
    max_rows: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("log-stream-viewer:{id}");
    let tail_tag = if model.follow_tail() {
        "[TAIL]"
    } else {
        "[PAUSED]"
    };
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
                .flex_wrap()
                .justify_between()
                .w_full()
                .min_w_0()
                .gap(px(6.0))
                .text_xs()
                .text_color(style.muted)
                .child(model.label().to_owned())
                .child(format!(
                    "{} {} ({})",
                    model.min_level().marker(),
                    tail_tag,
                    model.filtered_count()
                )),
        );

    for entry in model.visible_entries(max_rows) {
        container = container.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .w_full()
                .min_w_0()
                .overflow_hidden()
                .gap(px(6.0))
                .text_xs()
                .child(div().text_color(style.accent).child(entry.level.marker()))
                .child(div().text_color(style.muted).child(entry.source.clone()))
                .child(
                    div()
                        .min_w_0()
                        .text_color(style.fg)
                        .child(entry.message.clone()),
                ),
        );
    }
    container
}

/// Renders a ring-bounded [`LogStreamViewerModel`] element.
pub fn render_log_stream_viewer(
    id: &'static str,
    model: &LogStreamViewerModel,
    max_rows: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_log_stream_viewer_div(id, model, max_rows, style).into_any_element()
}

/// Renders a filterable Band-1 [`ShortcutHelpSheetModel`]; collapses when closed or sealed.
pub fn render_shortcut_help_sheet_div(
    id: impl Into<String>,
    model: &ShortcutHelpSheetModel,
    max_rows: usize,
    sealed: bool,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("shortcut-help-sheet:{id}");
    if !model.is_open() || sealed {
        return div()
            .debug_selector(move || selector.clone())
            .w_0()
            .h_0()
            .overflow_hidden();
    }
    let matches = model.filtered_indices();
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
                .child(model.title().to_owned())
                .child(format!("{} shown", matches.len().min(max_rows))),
        );

    for idx in matches.into_iter().take(max_rows) {
        if let Some(entry) = model.entries().get(idx) {
            container = container.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_between()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .gap(px(8.0))
                    .text_xs()
                    .child(
                        div()
                            .min_w_0()
                            .text_color(style.fg)
                            .child(format!("[{}] {}", entry.category, entry.chord)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .text_color(style.muted)
                            .child(entry.description.clone()),
                    ),
            );
        }
    }
    container
}

/// Renders a filterable Band-1 [`ShortcutHelpSheetModel`] element.
pub fn render_shortcut_help_sheet(
    id: &'static str,
    model: &ShortcutHelpSheetModel,
    max_rows: usize,
    sealed: bool,
    style: &ControlStyle,
) -> AnyElement {
    render_shortcut_help_sheet_div(id, model, max_rows, sealed, style).into_any_element()
}
