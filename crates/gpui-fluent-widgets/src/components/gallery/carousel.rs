use super::card::{GalleryItem, gallery_poster};
use crate::common::anim::fluent_fade_in;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::cards::badge;
use crate::components::views::pips_pager;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Hero media carousel with caption overlay, counter pill, prev/next arrows, dot pager, and click-to-open.
pub fn image_carousel(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[GalleryItem],
    current_index: usize,
    height_px: f32,
    on_change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    on_open: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    if items.is_empty() {
        return div()
            .w_full()
            .h(px(height_px))
            .rounded(px(8.0))
            .bg(t.bg_card)
            .border_1()
            .border_color(t.border_subtle)
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .text_color(t.text_muted)
            .child("No media items");
    }
    let total = items.len();
    let cur = current_index.min(total - 1);
    let item = &items[cur];
    let prev = if cur == 0 { total - 1 } else { cur - 1 };
    let next = (cur + 1) % total;
    let cb = Rc::new(on_change);
    let cb_p = Rc::clone(&cb);
    let cb_n = Rc::clone(&cb);
    let cb_pip = Rc::clone(&cb);
    let cb_open = Rc::new(on_open);

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .relative()
                .w_full()
                .rounded(px(8.0))
                .overflow_hidden()
                .border_1()
                .border_color(t.border_subtle)
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-hero")))
                        .cursor_pointer()
                        .on_click(move |_, w, cx| cb_open(&cur, w, cx))
                        .child(fluent_fade_in(
                            t.motion,
                            SharedString::from(format!("{id_prefix}-car-slide-{cur}")),
                            160.0,
                            gallery_poster(t, item, height_px),
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .px(px(14.0))
                        .py(px(10.0))
                        .bg(rgba(0x00000099))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0xffffff))
                                        .truncate()
                                        .child(item.title.clone()),
                                )
                                .when_some(item.subtitle.clone(), |d, sub| {
                                    d.child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(rgba(0xffffffcc))
                                            .truncate()
                                            .child(sub),
                                    )
                                }),
                        )
                        .child(badge(
                            rgba(0xffffff28),
                            rgb(0xffffff),
                            format!("{} / {total}", cur + 1),
                        )),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-cprev")))
                        .absolute()
                        .left(px(10.0))
                        .top(px((height_px * 0.5 - 16.0).max(8.0)))
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded(px(999.0))
                        .bg(rgba(0x00000088))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgba(0x000000cc)))
                        .child(fluent_icon("chevron-left", 15.0, rgb(0xffffff)))
                        .on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            cb_p(&prev, w, cx);
                        }),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-cnext")))
                        .absolute()
                        .right(px(10.0))
                        .top(px((height_px * 0.5 - 16.0).max(8.0)))
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded(px(999.0))
                        .bg(rgba(0x00000088))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgba(0x000000cc)))
                        .child(fluent_icon("chevron-right", 15.0, rgb(0xffffff)))
                        .on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            cb_n(&next, w, cx);
                        }),
                ),
        )
        .child(pips_pager(t, id_prefix, total, cur, move |i, w, cx| {
            cb_pip(i, w, cx);
        }))
}
