use crate::common::anim::FluentAnimationType;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Segmented control strip (`SegmentedWidget` / `TopNavigationBar` core).
pub fn segmented_widget(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[(&str, &str, Option<&'static str>)],
    active_id: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut strip = div()
        .p(px(3.0))
        .rounded(px(6.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .gap(px(2.0));
    for (idx, (id, label, icon)) in items.iter().enumerate() {
        let active = *id == active_id;
        let id_owned = (*id).to_string();
        let cb_c = Rc::clone(&cb);
        strip = strip.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .relative()
                .h(px(28.0))
                .px(px(12.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_xs()
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .cursor_pointer()
                .when(active, |d| {
                    let seg_ind_id = SharedString::from(format!("{id_prefix}-seg-ind-{idx}"));
                    d.bg(t.bg_card)
                        .border_1()
                        .border_color(t.border_control)
                        .text_color(t.text_primary)
                        .shadow_sm()
                        .child(
                            div()
                                .absolute()
                                .bottom(px(2.0))
                                .h(px(2.0))
                                .rounded(px(2.0))
                                .bg(t.accent)
                                .with_animation(
                                    seg_ind_id,
                                    t.motion.animation(150.0, FluentAnimationType::FastInvoke),
                                    |el, p| {
                                        let inset = 10.0 + (1.0 - p) * 8.0;
                                        el.left(px(inset)).right(px(inset)).opacity(p)
                                    },
                                ),
                        )
                })
                .when(!active, |d| {
                    d.text_color(t.text_secondary)
                        .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_primary))
                })
                .when_some(*icon, |d, ic| {
                    d.child(fluent_icon(
                        ic,
                        13.0,
                        if active { t.accent } else { t.text_secondary },
                    ))
                })
                .child((*label).to_string())
                .on_click(move |_, win, cx| cb_c(&id_owned, win, cx)),
        );
    }
    strip
}

/// Horizontal top navigation bar with title, segmented strip, and trailing slot.
pub fn top_navigation_bar(
    t: FluentTheme,
    id_prefix: &'static str,
    title: Option<&str>,
    items: &[(&str, &str, Option<&'static str>)],
    active_id: &str,
    trailing: Option<AnyElement>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .w_full()
        .h(px(46.0))
        .px(px(14.0))
        .bg(t.bg_window)
        .border_b_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .when_some(title, |d, ttl| {
                    d.child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .child(ttl.to_string()),
                    )
                })
                .child(segmented_widget(t, id_prefix, items, active_id, on_select)),
        )
        .children(trailing)
}

/// Icon-only segmented tool strip (`SegmentedToolWidget` / `SegmentedToggleToolWidget`).
pub fn segmented_tool_widget(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[(&str, &'static str)],
    active_id: &str,
    pill_toggle: bool,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut strip = div()
        .p(px(3.0))
        .rounded(px(6.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .gap(px(2.0));
    for (idx, (id, icon)) in items.iter().enumerate() {
        let active = *id == active_id;
        let id_owned = (*id).to_string();
        let cb_c = Rc::clone(&cb);
        strip = strip.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-tool-{idx}")))
                .relative()
                .w(px(32.0))
                .h(px(28.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(active && pill_toggle, |d| d.bg(t.accent))
                .when(active && !pill_toggle, |d| {
                    d.bg(t.bg_card)
                        .border_1()
                        .border_color(t.border_control)
                        .shadow_sm()
                })
                .when(!active, |d| d.hover(move |s| s.bg(t.bg_control_hover)))
                .child(fluent_icon(
                    icon,
                    14.0,
                    if active && pill_toggle {
                        t.accent_text
                    } else if active {
                        t.accent
                    } else {
                        t.text_secondary
                    },
                ))
                .on_click(move |_, win, cx| cb_c(&id_owned, win, cx)),
        );
    }
    strip
}
