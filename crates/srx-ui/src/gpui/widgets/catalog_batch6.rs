//! GPUI presenters for code-level Prangri M3B Batch 6 models (`48`-widget catalog parity).

use gpui::{AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use srx_kit::{
    EmptyStateCardModel, SearchFilterBarModel, SplitDividerModel, SplitTabOrientation,
    StepperWizardModel, TabPanelContainerModel, ToastSeverity, WizardOrientation,
    should_show_focus_ring,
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

/// Renders an interactive [`SplitDividerModel`] with proportional track and handle indicator.
pub fn render_split_divider_div(
    id: impl Into<String>,
    model: &SplitDividerModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("split-divider:{id}");
    let ring = model.is_focused() && show_ring(style);
    let axis = match model.orientation() {
        SplitTabOrientation::Row => "Row",
        SplitTabOrientation::Column => "Col",
    };
    let ratio_pct = model.effective_ratio_bp() / 100;
    let state_tag = if model.is_disabled() {
        " [-]"
    } else if model.is_dragging() {
        " [drag]"
    } else {
        ""
    };
    let (first_px, second_px) = model.split_extents(200);
    let first_flex = f32::from(first_px.max(1) as u16);
    let second_flex = f32::from(second_px.max(1) as u16);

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
                .flex_wrap()
                .justify_between()
                .w_full()
                .min_w_0()
                .gap(px(6.0))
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
                        .text_color(style.muted)
                        .child(format!("{axis} · {ratio_pct}%")),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .w_full()
                .min_w_0()
                .h(px(10.0))
                .gap(px(3.0))
                .child(
                    div()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .bg(if model.is_disabled() {
                            style.muted
                        } else {
                            style.accent
                        })
                        .flex_grow(first_flex)
                        .min_w(px(8.0)),
                )
                .child(div().w(px(4.0)).h(px(10.0)).rounded(px(2.0)).bg(style.fg))
                .child(
                    div()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .bg(style.border)
                        .flex_grow(second_flex)
                        .min_w(px(8.0)),
                ),
        )
}

/// Renders an interactive [`SplitDividerModel`] element.
pub fn render_split_divider(
    id: &'static str,
    model: &SplitDividerModel,
    style: &ControlStyle,
) -> AnyElement {
    render_split_divider_div(id, model, style).into_any_element()
}

/// Renders a [`SearchFilterBarModel`] with `[Aa]` / `[W]` toggle pills and match counter.
pub fn render_search_filter_bar_div(
    id: impl Into<String>,
    model: &SearchFilterBarModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("search-filter-bar:{id}");
    let ring = model.is_focused() && show_ring(style);
    let fg = if model.is_disabled() {
        style.muted
    } else {
        style.fg
    };
    let state_tag = if model.is_dismissed() {
        " [dismissed]"
    } else if model.is_disabled() {
        " [-]"
    } else {
        ""
    };
    let body_text = if model.query().is_empty() {
        model.placeholder().to_owned()
    } else {
        model.query().to_owned()
    };
    let body_color = if model.query().is_empty() || model.is_disabled() {
        style.muted
    } else {
        fg
    };
    let case_tag = if model.case_sensitive() {
        "[*Aa*]"
    } else {
        "[Aa]"
    };
    let word_tag = if model.whole_word() { "[*W*]" } else { "[W]" };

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
                .flex_wrap()
                .justify_between()
                .w_full()
                .min_w_0()
                .gap(px(6.0))
                .text_xs()
                .child(div().text_color(style.muted).child(format!(
                    "{}{}",
                    model.label(),
                    state_tag
                )))
                .child(div().text_color(style.muted).child(format!(
                    "{}/{}",
                    model.match_index(),
                    model.match_count()
                ))),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .w_full()
                .min_w_0()
                .gap(px(6.0))
                .text_xs()
                .child(div().min_w_0().text_color(body_color).child(body_text))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(4.0))
                        .child(
                            div()
                                .px(px(4.0))
                                .py(px(1.0))
                                .rounded(px(3.0))
                                .border_1()
                                .border_color(if model.case_sensitive() {
                                    style.accent
                                } else {
                                    style.border
                                })
                                .text_color(if model.case_sensitive() {
                                    style.accent
                                } else {
                                    style.muted
                                })
                                .child(case_tag),
                        )
                        .child(
                            div()
                                .px(px(4.0))
                                .py(px(1.0))
                                .rounded(px(3.0))
                                .border_1()
                                .border_color(if model.whole_word() {
                                    style.accent
                                } else {
                                    style.border
                                })
                                .text_color(if model.whole_word() {
                                    style.accent
                                } else {
                                    style.muted
                                })
                                .child(word_tag),
                        ),
                ),
        )
}

/// Renders a [`SearchFilterBarModel`] element.
pub fn render_search_filter_bar(
    id: &'static str,
    model: &SearchFilterBarModel,
    style: &ControlStyle,
) -> AnyElement {
    render_search_filter_bar_div(id, model, style).into_any_element()
}

/// Renders an [`EmptyStateCardModel`] with non-color severity marker and optional CTA chip.
pub fn render_empty_state_card_div(
    id: impl Into<String>,
    model: &EmptyStateCardModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("empty-state:{id}");
    let ring = model.is_focused() && show_ring(style);
    let accent_c = match model.severity() {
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
        .p(px(10.0))
        .gap(px(4.0))
        .rounded(px((style.radius_px - 2.0).max(0.0)))
        .bg(style.bg)
        .border_1()
        .border_color(if ring { style.accent } else { accent_c })
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .w_full()
                .min_w_0()
                .gap(px(6.0))
                .text_xs()
                .child(div().text_color(accent_c).child(model.severity().marker()))
                .child(div().text_color(style.fg).child(model.title().to_owned())),
        )
        .child(
            div()
                .min_w_0()
                .text_xs()
                .text_color(style.muted)
                .child(model.body().to_owned()),
        );

    if let Some(action) = model.action_label() {
        let disabled = model.is_action_disabled();
        card = card.child(
            div()
                .flex()
                .flex_row()
                .w_full()
                .min_w_0()
                .pt(px(2.0))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px((style.radius_px - 3.0).max(0.0)))
                        .border_1()
                        .border_color(if disabled { style.border } else { style.accent })
                        .text_xs()
                        .text_color(if disabled { style.muted } else { style.fg })
                        .child(if disabled {
                            format!("[-] {action}")
                        } else {
                            action.to_owned()
                        }),
                ),
        );
    }
    card
}

/// Renders an [`EmptyStateCardModel`] element.
pub fn render_empty_state_card(
    id: &'static str,
    model: &EmptyStateCardModel,
    style: &ControlStyle,
) -> AnyElement {
    render_empty_state_card_div(id, model, style).into_any_element()
}

/// Renders a [`TabPanelContainerModel`] with marked tab headers and bounded visible lines.
pub fn render_tab_panel_container_div(
    id: impl Into<String>,
    model: &TabPanelContainerModel,
    max_rows: usize,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("tab-panel:{id}");
    let ring = model.is_focused() && show_ring(style);

    let mut strip = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .w_full()
        .min_w_0()
        .gap(px(4.0))
        .text_xs();
    for (idx, page) in model.pages().iter().enumerate() {
        let selected = idx == model.active_index();
        strip = strip.child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if selected { style.accent } else { style.border })
                .text_color(if page.tab.disabled {
                    style.muted
                } else if selected {
                    style.fg
                } else {
                    style.muted
                })
                .child(page.format_marker(selected)),
        );
    }

    let mut body = div().flex().flex_col().w_full().min_w_0().gap(px(2.0));
    for line in model.visible_lines(max_rows) {
        body = body.child(
            div()
                .min_w_0()
                .text_xs()
                .text_color(style.fg)
                .child(line.clone()),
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
                .min_w_0()
                .text_xs()
                .text_color(style.muted)
                .child(model.label().to_owned()),
        )
        .child(strip)
        .child(body)
}

/// Renders a [`TabPanelContainerModel`] element.
pub fn render_tab_panel_container(
    id: &'static str,
    model: &TabPanelContainerModel,
    max_rows: usize,
    style: &ControlStyle,
) -> AnyElement {
    render_tab_panel_container_div(id, model, max_rows, style).into_any_element()
}

/// Renders a [`StepperWizardModel`] with non-color step markers and active step detail.
pub fn render_stepper_wizard_div(
    id: impl Into<String>,
    model: &StepperWizardModel,
    style: &ControlStyle,
) -> Div {
    let id = id.into();
    let selector = format!("stepper-wizard:{id}");
    let ring = model.is_focused() && show_ring(style);

    let mut steps_el = div().flex().w_full().min_w_0().gap(px(4.0)).text_xs();
    steps_el = match model.orientation() {
        WizardOrientation::Horizontal => steps_el.flex_row().flex_wrap(),
        WizardOrientation::Vertical => steps_el.flex_col(),
    };
    for (idx, step) in model.steps().iter().enumerate() {
        let active = idx == model.active_index();
        steps_el = steps_el.child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if active { style.accent } else { style.border })
                .text_color(if step.disabled {
                    style.muted
                } else if active {
                    style.fg
                } else {
                    style.muted
                })
                .child(step.format_row()),
        );
    }

    let mut root = div()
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
                .min_w_0()
                .text_xs()
                .text_color(style.muted)
                .child(model.label().to_owned()),
        )
        .child(steps_el);

    if let Some(active) = model.active_step()
        && !active.detail.is_empty()
    {
        root = root.child(
            div()
                .min_w_0()
                .text_xs()
                .text_color(style.muted)
                .child(active.detail.clone()),
        );
    }
    root
}

/// Renders a [`StepperWizardModel`] element.
pub fn render_stepper_wizard(
    id: &'static str,
    model: &StepperWizardModel,
    style: &ControlStyle,
) -> AnyElement {
    render_stepper_wizard_div(id, model, style).into_any_element()
}
