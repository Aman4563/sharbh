//! GPUI presenters for code-level Prangri M3B Batch 2 models (`28/28` catalog parity).

use gpui::{
    AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use srx_kit::{
    AccordionGroupModel, ActionListModel, CrumbTrailModel, DataTableModel, DialogSheetModel,
    MAX_PROGRESS_BPS, ProgressMeterModel, should_show_focus_ring,
};

use super::controls::{ControlStyle, render_button_bar};

fn show_ring(style: &ControlStyle) -> bool {
    should_show_focus_ring(
        style.focus_modality,
        style.high_contrast,
        style.tv_10ft,
        false,
    )
}

/// Renders a tickless [`ProgressMeterModel`] as a styled [`Div`] with ASCII and static fill bars.
pub fn render_progress_meter_div(
    id: impl Into<String>,
    model: &ProgressMeterModel,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let pct = f32::from(model.value_bps()) / f32::from(MAX_PROGRESS_BPS);
    let fill_color = if model.value_bps() >= MAX_PROGRESS_BPS {
        style.accent
    } else {
        style.fg
    };
    let id = id.into();
    let selector = format!("progress-meter:{id}");

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .min_w_0()
        .min_h(px(min_target))
        .px(px(10.0))
        .py(px(6.0))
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
                .text_color(style.fg)
                .child(model.label().to_owned())
                .child(div().text_color(fill_color).child(model.format_ascii_bar())),
        )
        .child(
            div()
                .w_full()
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(style.border)
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(pct.clamp(0.0, 1.0)))
                        .rounded(px(3.0))
                        .bg(fill_color),
                ),
        )
}

/// Renders a tickless [`ProgressMeterModel`] with ASCII bar and static fill bar.
pub fn render_progress_meter(
    id: &'static str,
    model: &ProgressMeterModel,
    style: &ControlStyle,
) -> AnyElement {
    render_progress_meter_div(id, model, style).into_any_element()
}

/// Renders a compact foldable [`CrumbTrailModel`] as a styled [`Div`].
pub fn render_crumb_trail_div(
    id: impl Into<String>,
    model: &CrumbTrailModel,
    max_chars: usize,
    style: &ControlStyle,
) -> Div {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && show_ring(style);
    let id = id.into();
    let selector = format!("crumb-trail:{id}");

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_row()
        .items_center()
        .min_w_0()
        .min_h(px(min_target))
        .px(px(10.0))
        .gap(px(6.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_color(style.fg)
        .child(model.format_folded(max_chars))
}

/// Renders a compact foldable [`CrumbTrailModel`].
pub fn render_crumb_trail(
    id: &'static str,
    model: &CrumbTrailModel,
    max_chars: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_crumb_trail_div(id, model, max_chars, style).into_any_element()
}

/// Renders a collapsible [`AccordionGroupModel`] honoring single/multi-open state.
pub fn render_accordion_group(
    id: &'static str,
    model: &AccordionGroupModel,
    style: &ControlStyle,
) -> AnyElement {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && show_ring(style);
    let selector = format!("accordion-group:{id}");
    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .min_w_0()
        .gap(px(4.0))
        .bg(style.bg)
        .rounded(px(style.radius_px))
        .border_1()
        .border_color(if ring { style.accent } else { style.border });

    for (idx, sec) in model.sections().iter().enumerate() {
        let is_active = model.active_index() == Some(idx);
        let marker = if sec.disabled {
            "[-]"
        } else if sec.expanded {
            "[v]"
        } else {
            "[>]"
        };
        let fg = if sec.disabled {
            style.muted
        } else if is_active {
            style.accent
        } else {
            style.fg
        };
        let sec_id = sec.id;
        let mut block = div()
            .debug_selector(move || format!("accordion-section:{id}:{sec_id}"))
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .min_h(px(min_target))
                    .px(px(10.0))
                    .gap(px(6.0))
                    .when(is_active && ring && !sec.disabled, |el| {
                        el.border_1().border_color(style.accent)
                    })
                    .text_color(fg)
                    .child(format!("{marker} {}", sec.title)),
            );
        if sec.expanded && !sec.body.is_empty() {
            block = block.child(
                div()
                    .px(px(24.0))
                    .pb(px(8.0))
                    .text_color(style.muted)
                    .child(sec.body.clone()),
            );
        }
        root = root.child(block);
    }

    root.into_any_element()
}

/// Renders a bounded [`DataTableModel`] with ASCII sort markers.
pub fn render_data_table(
    id: &'static str,
    model: &DataTableModel,
    max_rows: usize,
    style: &ControlStyle,
) -> AnyElement {
    let min_target = f32::from(ActionListModel::min_target_px(style.touch, style.tv_10ft));
    let ring = model.is_focused() && show_ring(style);
    let (sort_col, sort_order) = model.sort_state();
    let selector = format!("data-table:{id}");

    let mut header = div()
        .debug_selector(move || format!("data-table-header:{id}"))
        .flex()
        .flex_row()
        .items_center()
        .min_h(px(min_target))
        .px(px(10.0))
        .gap(px(12.0))
        .border_b_1()
        .border_color(style.border);

    for (idx, col) in model.columns().iter().enumerate() {
        let marker = if sort_col == Some(idx) {
            sort_order.marker()
        } else {
            ""
        };
        header = header.child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(if sort_col == Some(idx) {
                    style.accent
                } else {
                    style.fg
                })
                .child(format!("{}{marker}", col.title)),
        );
    }

    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .min_w_0()
        .bg(style.bg)
        .rounded(px(style.radius_px))
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .child(header);

    for (disp, &raw_idx) in model.display_order().iter().take(max_rows).enumerate() {
        let Some(row) = model.rows().get(raw_idx) else {
            continue;
        };
        let is_active = model.active_display_row() == Some(disp);
        let fg = if row.disabled {
            style.muted
        } else if is_active {
            style.accent
        } else {
            style.fg
        };
        let rid = row.id;
        let mut row_el = div()
            .debug_selector(move || format!("data-table-row:{id}:{rid}"))
            .flex()
            .flex_row()
            .items_center()
            .min_h(px(min_target))
            .px(px(10.0))
            .gap(px(12.0))
            .when(is_active && ring && !row.disabled, |el| {
                el.border_1().border_color(style.accent)
            })
            .text_color(fg);
        for cell in &row.cells {
            row_el = row_el.child(div().flex_1().min_w_0().child(cell.clone()));
        }
        root = root.child(row_el);
    }

    root.into_any_element()
}

/// Renders a non-safety [`DialogSheetModel`], suppressing output while `safety_sealed` is true.
pub fn render_dialog_sheet(
    id: &'static str,
    model: &DialogSheetModel,
    viewport_w: u32,
    safety_sealed: bool,
    style: &ControlStyle,
) -> AnyElement {
    if !model.is_visible(safety_sealed) {
        return div()
            .debug_selector(move || format!("dialog-sheet-suppressed:{id}"))
            .into_any_element();
    }
    let ring = model.is_focused() && show_ring(style);
    let bottom_sheet = model.is_bottom_sheet(viewport_w);
    let selector = format!("dialog-sheet:{id}");

    div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .min_w_0()
        .p(px(12.0))
        .gap(px(8.0))
        .bg(style.bg)
        .rounded(px(style.radius_px))
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .when(bottom_sheet, |el| el.w_full())
        .child(div().text_color(style.fg).child(model.title().to_owned()))
        .child(div().text_color(style.muted).child(model.body().to_owned()))
        .child(render_button_bar(id, model.actions(), style))
        .into_any_element()
}
