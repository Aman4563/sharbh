//! GPUI presenters for code-level Prangri M3B Batch 9 models (`63`-widget catalog parity).

use gpui::{AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use srx_kit::{
    AvatarBadgeModel, FileDropZoneModel, MarkdownViewerModel, PinCodeInputModel,
    SkeletonPlaceholderModel, SkeletonVariant, format_size_bytes, should_show_focus_ring,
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

/// Renders an [`AvatarBadgeModel`] with initials badge and non-color presence tag.
pub fn render_avatar_badge_div(
    id: impl Into<String>,
    model: &AvatarBadgeModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("avatar-badge:{id}");
    let ring = model.is_focused() && show_ring(style);
    let fg = if model.is_disabled() {
        style.muted
    } else {
        style.fg
    };
    let status_text = if model.is_disabled() {
        format!("{} [-]", model.status().tag())
    } else {
        format!("{} {}", model.status().tag(), model.status().label())
    };
    let name_line = if model.subtitle().is_empty() {
        model.display_name().to_owned()
    } else {
        format!("{} · {}", model.display_name(), model.subtitle())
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
        .gap(px(8.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .min_w_0()
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(3.0))
                        .rounded(px(style.radius_px.max(0.0)))
                        .border_1()
                        .border_color(style.border)
                        .text_color(fg)
                        .child(model.initials().to_owned()),
                )
                .child(div().min_w_0().truncate().text_color(fg).child(name_line)),
        )
        .child(div().text_color(style.muted).child(status_text))
}

/// Renders an [`AvatarBadgeModel`] element.
pub fn render_avatar_badge(
    id: &'static str,
    model: &AvatarBadgeModel,
    style: &ControlStyle,
) -> AnyElement {
    render_avatar_badge_div(id, model, style).into_any_element()
}

/// Renders a [`PinCodeInputModel`] with masked or visible ASCII cells.
pub fn render_pin_code_input_div(
    id: impl Into<String>,
    model: &PinCodeInputModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("pin-code-input:{id}");
    let ring = model.is_focused() && show_ring(style);
    let tag = if model.is_disabled() {
        " [-]"
    } else if model.is_invalid() {
        " [!]"
    } else if model.is_complete() {
        " [OK]"
    } else {
        ""
    };
    let border_c = if ring || model.is_invalid() {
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
                .child(format!(
                    "{} ({}/{}){}",
                    model.label(),
                    model.filled_count(),
                    model.length(),
                    tag
                )),
        )
        .child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(style.border)
                .text_color(if model.is_disabled() {
                    style.muted
                } else {
                    style.fg
                })
                .child(model.format_cells()),
        )
}

/// Renders a [`PinCodeInputModel`] element.
pub fn render_pin_code_input(
    id: &'static str,
    model: &PinCodeInputModel,
    style: &ControlStyle,
) -> AnyElement {
    render_pin_code_input_div(id, model, style).into_any_element()
}

/// Renders a static `0 Hz` [`SkeletonPlaceholderModel`], collapsing when inactive.
pub fn render_skeleton_placeholder_div(
    id: impl Into<String>,
    model: &SkeletonPlaceholderModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("skeleton-placeholder:{id}");
    if !model.is_active() {
        return div()
            .debug_selector(move || selector.clone())
            .w_full()
            .h(px(0.0))
            .overflow_hidden();
    }

    let heading = if model.label().is_empty() {
        "[LOADING]".to_owned()
    } else {
        format!("[LOADING] {}", model.label())
    };
    let mut root = div()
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
        .text_xs()
        .child(div().text_color(style.muted).child(heading));

    if matches!(model.variant(), SkeletonVariant::Card) {
        root = root.child(div().w_full().h(px(14.0)).rounded(px(2.0)).bg(style.border));
    }

    for idx in 0..model.rows() {
        let pct = f32::from(SkeletonPlaceholderModel::row_width_bps(idx)) / 10_000.0;
        let width_px = (pct * 220.0).max(40.0);
        let row = if matches!(model.variant(), SkeletonVariant::MediaRow) {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .w(px(14.0))
                        .h(px(14.0))
                        .rounded(px(2.0))
                        .bg(style.border),
                )
                .child(
                    div()
                        .w(px(width_px))
                        .h(px(8.0))
                        .rounded(px(2.0))
                        .bg(style.border),
                )
        } else {
            div()
                .w(px(width_px))
                .h(px(8.0))
                .rounded(px(2.0))
                .bg(style.border)
        };
        root = root.child(row);
    }
    root
}

/// Renders a [`SkeletonPlaceholderModel`] element.
pub fn render_skeleton_placeholder(
    id: &'static str,
    model: &SkeletonPlaceholderModel,
    style: &ControlStyle,
) -> AnyElement {
    render_skeleton_placeholder_div(id, model, style).into_any_element()
}

/// Renders a [`FileDropZoneModel`] with extension allowlist summary and bounded file rows.
pub fn render_file_drop_zone_div(
    id: impl Into<String>,
    model: &FileDropZoneModel,
    max_visible: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("file-drop-zone:{id}");
    let ring = model.is_focused() && show_ring(style);
    let allow = if model.allowed_extensions().is_empty() {
        "any".to_owned()
    } else {
        model.allowed_extensions().join(", ")
    };
    let tag = if model.is_disabled() { " [-]" } else { "" };

    let mut root = div()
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
        .text_xs()
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .text_color(if model.is_disabled() {
                            style.muted
                        } else {
                            style.fg
                        })
                        .child(format!(
                            "{}{} ({} files)",
                            model.label(),
                            tag,
                            model.files().len()
                        )),
                )
                .child(
                    div()
                        .text_color(style.muted)
                        .child(format!("allow: {allow}")),
                ),
        );

    if model.files().is_empty() {
        root = root.child(div().text_color(style.muted).child("[No files queued]"));
    } else {
        for (idx, file) in model.files().iter().take(max_visible.max(1)).enumerate() {
            let marker = if idx == model.active_index() {
                ">"
            } else {
                " "
            };
            root = root.child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .gap(px(6.0))
                    .text_color(if model.is_disabled() {
                        style.muted
                    } else {
                        style.fg
                    })
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(format!("{marker} {}", file.name)),
                    )
                    .child(
                        div()
                            .text_color(style.muted)
                            .child(format_size_bytes(file.size_bytes)),
                    ),
            );
        }
    }
    root
}

/// Renders a [`FileDropZoneModel`] element.
pub fn render_file_drop_zone(
    id: &'static str,
    model: &FileDropZoneModel,
    max_visible: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_file_drop_zone_div(id, model, max_visible, style).into_any_element()
}

/// Renders a read-only [`MarkdownViewerModel`] with bounded visible rows.
pub fn render_markdown_viewer_div(
    id: impl Into<String>,
    model: &MarkdownViewerModel,
    visible_rows: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("markdown-viewer:{id}");
    let ring = model.is_focused() && show_ring(style);

    let mut root = div()
        .debug_selector(move || selector.clone())
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .p(px(8.0))
        .gap(px(3.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { style.border })
        .text_xs()
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .gap(px(6.0))
                .child(div().text_color(style.fg).child(model.title().to_owned()))
                .child(div().text_color(style.muted).child(format!(
                    "row {}/{}",
                    model.scroll_row(),
                    model.lines().len()
                ))),
        );

    for line in model.visible_lines(visible_rows.max(1)) {
        root = root.child(
            div()
                .min_w_0()
                .truncate()
                .text_color(style.muted)
                .child(line.format_row()),
        );
    }
    root
}

/// Renders a [`MarkdownViewerModel`] element.
pub fn render_markdown_viewer(
    id: &'static str,
    model: &MarkdownViewerModel,
    visible_rows: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_markdown_viewer_div(id, model, visible_rows, style).into_any_element()
}
