use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_fluent_widgets::prelude::*;
use std::rc::Rc;

/// Website-style page hero header with category pill, title, and subtitle.
pub(crate) fn doc_page_header(
    t: FluentTheme,
    category: &'static str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
) -> Div {
    div()
        .w_full()
        .pb(px(12.0))
        .border_b_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(badge(rgba_with_alpha(t.accent, 0.16), t.accent, category)),
        )
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::BOLD)
                .text_color(t.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(t.text_secondary)
                .child(subtitle.into()),
        )
}

/// Dedicated showcase sub-card for separating component variants cleanly within the same page.
pub(crate) fn variant_section(
    t: FluentTheme,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    content: impl IntoElement,
) -> Div {
    div()
        .w_full()
        .rounded(px(7.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(12.0))
                .py(px(8.0))
                .bg(t.bg_window)
                .border_b_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(t.text_muted)
                        .child(subtitle.into()),
                ),
        )
        .child(div().p(px(14.0)).child(content))
}

/// Structured Fluent property tile used inside the right-side Properties inspector.
pub(crate) fn param_row(
    t: FluentTheme,
    label: impl Into<SharedString>,
    control: impl IntoElement,
) -> Div {
    div()
        .w_full()
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_primary)
                .flex_shrink_0()
                .child(label.into()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .min_w(px(0.0))
                .child(control),
        )
}

/// Stacked Fluent property tile (label on top, full-width segmented control or slider below)
/// for multi-option parameters that need horizontal breathing room.
pub(crate) fn param_block(
    t: FluentTheme,
    label: impl Into<SharedString>,
    value_hint: Option<SharedString>,
    control: impl IntoElement,
) -> Div {
    div()
        .w_full()
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_primary)
                        .child(label.into()),
                )
                .when_some(value_hint, |d, hint| {
                    d.child(
                        div()
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .bg(rgba_with_alpha(t.accent, 0.14))
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.accent)
                            .child(hint),
                    )
                }),
        )
        .child(control)
}

/// Windows 11 Fluent segmented selector for the Properties inspector.
pub(crate) fn param_segment(
    t: FluentTheme,
    id_prefix: &'static str,
    options: &[(&str, &str)],
    selected: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut track = div()
        .w_full()
        .p(px(2.0))
        .rounded(px(6.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(2.0));

    for (idx, (id, lbl)) in options.iter().enumerate() {
        let active = *id == selected;
        let id_str = (*id).to_string();
        let cb_c = Rc::clone(&cb);
        track = track.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-seg-{idx}")))
                .flex_1()
                .min_w(px(44.0))
                .h(px(24.0))
                .px(px(7.0))
                .rounded(px(4.5))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(10.5))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(t.bg_control_hover)
                        .border_1()
                        .border_color(rgba_with_alpha(t.accent, 0.48))
                        .text_color(t.accent)
                })
                .when(!active, |d| {
                    d.text_color(t.text_secondary)
                        .hover(move |s| s.bg(t.bg_control).text_color(t.text_primary))
                })
                .on_click(move |_, win, cx| cb_c(&id_str, win, cx))
                .child((*lbl).to_string()),
        );
    }
    track
}

/// Windows 11 Settings-style toggle switch with crisp On/Off readout for the Properties inspector.
pub(crate) fn param_switch(
    t: FluentTheme,
    id: impl Into<ElementId>,
    on: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if on { t.accent } else { t.text_muted })
                .child(if on { "On" } else { "Off" }),
        )
        .child(switch_button(
            t,
            id,
            on,
            "",
            "",
            IndicatorPosition::Left,
            on_click,
        ))
}

/// Fluent range-mapped slider with a live numeric pill readout for the Properties inspector.
pub(crate) fn param_slider(
    t: FluentTheme,
    id: impl Into<ElementId>,
    value: f32,
    min: f32,
    max: f32,
    on_change: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Div {
    let span = (max - min).max(0.0001);
    let norm = ((value - min) / span).clamp(0.0, 1.0);
    let formatted = if (max - min) <= 2.5 {
        format!("{value:.2}")
    } else {
        format!("{value:.0}")
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(div().w(px(116.0)).child(fluent_slider(
            id,
            t,
            norm,
            move |frac, win, cx| {
                let mapped = min + frac * span;
                on_change(&mapped, win, cx);
            },
        )))
        .child(
            div()
                .min_w(px(36.0))
                .px(px(5.0))
                .py(px(1.5))
                .rounded(px(4.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .justify_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_secondary)
                .child(formatted),
        )
}
