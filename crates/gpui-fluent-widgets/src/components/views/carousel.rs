use crate::common::anim::fluent_fade_in;
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::*;
use std::rc::Rc;

/// Carousel container with prev/next arrows and dot pager (`FlipView`).
pub fn flip_view(
    t: FluentTheme,
    id_prefix: &'static str,
    total: usize,
    current: usize,
    slide: impl IntoElement,
    on_page: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_page);
    let safe_cur = current.min(total.saturating_sub(1));
    let prev = if safe_cur == 0 {
        total.saturating_sub(1)
    } else {
        safe_cur - 1
    };
    let next = if total == 0 {
        0
    } else {
        (safe_cur + 1) % total
    };
    let cb_p = Rc::clone(&cb);
    let cb_n = Rc::clone(&cb);
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .relative()
                .w_full()
                .rounded(px(8.0))
                .overflow_hidden()
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .child(fluent_fade_in(
                    t.motion,
                    SharedString::from(format!("{id_prefix}-slide-{safe_cur}")),
                    160.0,
                    div().w_full().child(slide),
                ))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(8.0))
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-prev")))
                                .w(px(28.0))
                                .h(px(40.0))
                                .rounded(px(6.0))
                                .bg(rgba_with_alpha(t.bg_popup, 0.85))
                                .border_1()
                                .border_color(t.border_control)
                                .shadow_sm()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-left", 14.0, t.text_primary))
                                .on_click(move |_, win, cx| cb_p(&prev, win, cx)),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(8.0))
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-next")))
                                .w(px(28.0))
                                .h(px(40.0))
                                .rounded(px(6.0))
                                .bg(rgba_with_alpha(t.bg_popup, 0.85))
                                .border_1()
                                .border_color(t.border_control)
                                .shadow_sm()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-right", 14.0, t.text_primary))
                                .on_click(move |_, win, cx| cb_n(&next, win, cx)),
                        ),
                ),
        )
        .child(pips_pager(
            t,
            id_prefix,
            total,
            safe_cur,
            move |idx, win, cx| {
                cb(idx, win, cx);
            },
        ))
}

/// Horizontal dot indicator pager (`PipsPager` / `HorizontalPipsPager`).
pub fn pips_pager(
    t: FluentTheme,
    id_prefix: &'static str,
    total: usize,
    current: usize,
    on_page: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_page);
    let mut row = div().flex().items_center().justify_center().gap(px(6.0));
    for i in 0..total {
        let active = i == current;
        let cb_c = Rc::clone(&cb);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-pip-{i}")))
                .w(px(if active { 14.0 } else { 7.0 }))
                .h(px(7.0))
                .rounded(px(999.0))
                .bg(if active { t.accent } else { t.border_control })
                .cursor_pointer()
                .on_click(move |_, win, cx| cb_c(&i, win, cx)),
        );
    }
    row
}

/// Vertical dot indicator pager (`VerticalPipsPager`).
pub fn vertical_pips_pager(
    t: FluentTheme,
    id_prefix: &'static str,
    total: usize,
    current: usize,
    on_page: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_page);
    let mut col = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0));
    for i in 0..total {
        let active = i == current;
        let cb_c = Rc::clone(&cb);
        col = col.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-vpip-{i}")))
                .w(px(7.0))
                .h(px(if active { 14.0 } else { 7.0 }))
                .rounded(px(999.0))
                .bg(if active { t.accent } else { t.border_control })
                .cursor_pointer()
                .on_click(move |_, win, cx| cb_c(&i, win, cx)),
        );
    }
    col
}

/// Vertical carousel container with top/bottom controls and `VerticalPipsPager` (`VerticalFlipView`).
pub fn vertical_flip_view(
    t: FluentTheme,
    id_prefix: &'static str,
    total: usize,
    current: usize,
    slide: impl IntoElement,
    on_page: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_page);
    let safe_cur = current.min(total.saturating_sub(1));
    let prev = if safe_cur == 0 {
        total.saturating_sub(1)
    } else {
        safe_cur - 1
    };
    let next = if total == 0 {
        0
    } else {
        (safe_cur + 1) % total
    };
    let cb_p = Rc::clone(&cb);
    let cb_n = Rc::clone(&cb);
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .relative()
                .flex_1()
                .rounded(px(8.0))
                .overflow_hidden()
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .child(fluent_fade_in(
                    t.motion,
                    SharedString::from(format!("{id_prefix}-slide-{safe_cur}")),
                    160.0,
                    div().w_full().child(slide),
                ))
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-vprev")))
                        .absolute()
                        .top(px(6.0))
                        .right(px(6.0))
                        .w(px(24.0))
                        .h(px(24.0))
                        .rounded(px(999.0))
                        .bg(rgba_with_alpha(t.bg_popup, 0.85))
                        .border_1()
                        .border_color(t.border_control)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(fluent_icon("chevron-up", 12.0, t.text_primary))
                        .on_click(move |_, w, cx| cb_p(&prev, w, cx)),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-vnext")))
                        .absolute()
                        .bottom(px(6.0))
                        .right(px(6.0))
                        .w(px(24.0))
                        .h(px(24.0))
                        .rounded(px(999.0))
                        .bg(rgba_with_alpha(t.bg_popup, 0.85))
                        .border_1()
                        .border_color(t.border_control)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(fluent_icon("chevron-down", 12.0, t.text_primary))
                        .on_click(move |_, w, cx| cb_n(&next, w, cx)),
                ),
        )
        .child(vertical_pips_pager(
            t,
            id_prefix,
            total,
            safe_cur,
            move |idx, w, cx| cb(idx, w, cx),
        ))
}
