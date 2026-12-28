//! Viewport-clamped modal container backed by `srx_kit::ModalLayoutModel`.

use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, Rgba, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use srx_kit::ModalLayoutModel;

/// Visual styling and dismissal options for [`render_clamped_modal`].
pub struct ModalConfig<'a> {
    pub id: &'static str,
    pub card_selector: Option<&'a str>,
    pub layout: ModalLayoutModel,
    pub viewport_w: u32,
    pub viewport_h: u32,
    pub bg: Rgba,
    pub border: Rgba,
    pub border_px: f32,
    pub radius_px: f32,
    pub shadow: bool,
    pub top_padding_px: Option<f32>,
    pub fixed_height: bool,
    pub body_scrollable: bool,
    pub on_dismiss: Option<&'a str>,
}

/// Renders a centered modal clamped inside `(viewport_w, viewport_h)` with internal scrolling.
pub fn render_clamped_modal(
    cfg: ModalConfig<'_>,
    header: AnyElement,
    body: AnyElement,
    on_scrim_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let rect = cfg.layout.clamp_to_viewport(cfg.viewport_w, cfg.viewport_h);
    let scrim_id = SharedString::from(format!("{}-scrim", cfg.id));
    let card_name = cfg
        .card_selector
        .map_or_else(|| format!("modal:{}", cfg.id), ToOwned::to_owned);
    let card_id = SharedString::from(card_name.clone());
    let body_id = SharedString::from(format!("{}-body-scroll", cfg.id));
    let selector = card_name;

    div()
        .id(scrim_id)
        .absolute()
        .inset_0()
        .p(px(cfg.layout.margin_px as f32))
        .flex()
        .when_some(cfg.top_padding_px, |el, pt| {
            el.flex_col().items_center().pt(px(pt))
        })
        .when(cfg.top_padding_px.is_none(), |el| {
            el.items_center().justify_center()
        })
        .bg(Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.55,
        })
        .on_click(move |ev, win, app| {
            if cfg.layout.dismissible_by_scrim {
                on_scrim_click(ev, win, app);
            }
        })
        .child(
            div()
                .id(card_id)
                .debug_selector(move || selector.clone())
                .flex()
                .flex_col()
                .w(px(rect.width as f32))
                .when(cfg.fixed_height, |el| el.h(px(rect.height as f32)))
                .max_w_full()
                .max_h(px(rect.height as f32))
                .rounded(px(cfg.radius_px))
                .bg(cfg.bg)
                .border(px(cfg.border_px))
                .border_color(cfg.border)
                .when(cfg.shadow, |el| el.shadow_lg())
                .overflow_hidden()
                .on_click(|_, _, cx| {
                    cx.stop_propagation();
                })
                .child(header)
                .child(
                    div()
                        .id(body_id)
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .when(cfg.body_scrollable, |el| el.overflow_y_scroll())
                        .when(!cfg.body_scrollable, |el| el.overflow_hidden())
                        .child(body),
                ),
        )
}
