use super::card::{GalleryItem, gallery_poster, thumbnail_strip};
use crate::common::anim::fluent_slide_in_y;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::cards::badge;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Full-window lightbox preview overlay with prev/next arrows, zoom controls, caption, and thumbnails.
#[allow(clippy::too_many_arguments)]
pub fn image_lightbox(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[GalleryItem],
    current_index: usize,
    zoom_pct: u32,
    on_change: impl Fn(&usize, &mut Window, &mut App) + 'static,
    on_zoom: impl Fn(&u32, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let total = items.len().max(1);
    let cur = current_index.min(total - 1);
    let prev = if cur == 0 { total - 1 } else { cur - 1 };
    let next = (cur + 1) % total;
    let zoom_out = zoom_pct.saturating_sub(25).max(50);
    let zoom_in = (zoom_pct + 25).min(200);
    let cb = Rc::new(on_change);
    let cb_p = Rc::clone(&cb);
    let cb_n = Rc::clone(&cb);
    let cb_th = Rc::clone(&cb);
    let cb_z = Rc::new(on_zoom);
    let cb_zo = Rc::clone(&cb_z);
    let cb_zi = Rc::clone(&cb_z);
    let stage_h = (280.0 * (zoom_pct as f32 / 100.0)).clamp(180.0, 440.0);
    let item = &items[cur];

    let lb_card = div()
        .w(px(760.0))
        .max_w_full()
        .p(px(16.0))
        .rounded(px(10.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_control)
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(item.title.clone()),
                        )
                        .child(badge(
                            t.bg_control,
                            t.text_secondary,
                            format!("{} / {total}", cur + 1),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-zo")))
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(px(5.0))
                                .bg(t.bg_control)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(fluent_icon("zoom-out", 13.0, t.text_primary))
                                .on_click(move |_, w, cx| cb_zo(&zoom_out, w, cx)),
                        )
                        .child(
                            div()
                                .w(px(44.0))
                                .text_xs()
                                .text_color(t.text_secondary)
                                .flex()
                                .justify_center()
                                .child(format!("{zoom_pct}%")),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-zi")))
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(px(5.0))
                                .bg(t.bg_control)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .child(fluent_icon("zoom-in", 13.0, t.text_primary))
                                .on_click(move |_, w, cx| cb_zi(&zoom_in, w, cx)),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-close")))
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(px(5.0))
                                .bg(t.bg_control)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.danger))
                                .child(fluent_icon("close", 13.0, t.text_primary))
                                .on_click(on_close),
                        ),
                ),
        )
        .child(
            div()
                .relative()
                .rounded(px(8.0))
                .overflow_hidden()
                .child(gallery_poster(t, item, stage_h))
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-lbp")))
                        .absolute()
                        .left(px(10.0))
                        .top(px((stage_h * 0.5 - 16.0).max(8.0)))
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded(px(999.0))
                        .bg(rgba(0x00000088))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(fluent_icon("chevron-left", 15.0, rgb(0xffffff)))
                        .on_click(move |_, w, cx| cb_p(&prev, w, cx)),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-lbn")))
                        .absolute()
                        .right(px(10.0))
                        .top(px((stage_h * 0.5 - 16.0).max(8.0)))
                        .w(px(32.0))
                        .h(px(32.0))
                        .rounded(px(999.0))
                        .bg(rgba(0x00000088))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(fluent_icon("chevron-right", 15.0, rgb(0xffffff)))
                        .on_click(move |_, w, cx| cb_n(&next, w, cx)),
                ),
        )
        .when_some(item.subtitle.clone(), |d, sub| {
            d.child(div().text_xs().text_color(t.text_secondary).child(sub))
        })
        .child(thumbnail_strip(
            t,
            id_prefix,
            items,
            cur,
            move |i, w, cx| {
                cb_th(i, w, cx);
            },
        ));

    div()
        .absolute()
        .inset_0()
        .occlude()
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-lb-backdrop")))
                .size_full()
                .occlude()
                .bg(rgba(0x000000cc))
                .p(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(|_, _, cx| cx.stop_propagation())
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .child(fluent_slide_in_y(
                    t.motion,
                    SharedString::from(format!("{id_prefix}-lb-enter")),
                    12.0,
                    165.0,
                    lb_card,
                )),
        )
}
