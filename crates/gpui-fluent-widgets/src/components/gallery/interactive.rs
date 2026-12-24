use super::card::{GalleryItem, gallery_poster};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::cards::badge;
use crate::components::slider::start_horizontal_drag;
use gpui::*;
use std::sync::Arc;

/// Interactive split-view image comparison control (`before` on the left, `after` on the right).
/// Reuses the crate's root drag handler (`handle_slider_drag_move`) for smooth handle sliding.
#[allow(clippy::too_many_arguments)]
pub fn image_comparison_slider(
    t: FluentTheme,
    id: impl Into<ElementId>,
    before: &GalleryItem,
    after: &GalleryItem,
    split_0_1: f32,
    height_px: f32,
    on_split: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let frac = split_0_1.clamp(0.05, 0.95);
    let bounds_slot = Arc::new(parking_lot::Mutex::new(None::<Bounds<Pixels>>));
    let b_paint = Arc::clone(&bounds_slot);
    let b_down = Arc::clone(&bounds_slot);
    let b_drag = Arc::clone(&bounds_slot);
    type SplitCallback = Arc<dyn Fn(&f32, &mut Window, &mut App) + 'static>;
    let cb: SplitCallback = Arc::new(on_split);
    let cb_drag = Arc::clone(&cb);
    let left_layer = div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .child(gallery_poster(t, before, height_px));
    let right_layer = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(frac))
        .right_0()
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(relative(1.0 / (1.0 - frac).max(0.05)))
                .child(gallery_poster(t, after, height_px)),
        );

    div()
        .id(id)
        .relative()
        .w_full()
        .h(px(height_px))
        .rounded(px(8.0))
        .overflow_hidden()
        .border_1()
        .border_color(t.border_control)
        .cursor(CursorStyle::ResizeLeftRight)
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
            cx.stop_propagation();
            start_horizontal_drag(
                win.window_handle(),
                Arc::clone(&b_drag),
                Arc::clone(&cb_drag),
            );
            if let Some(b) = *b_down.lock() {
                let rel = f32::from(ev.position.x - b.origin.x) / f32::from(b.size.width).max(1.0);
                cb(&rel.clamp(0.05, 0.95), win, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _w, _cx| {
                    *b_paint.lock() = Some(bounds);
                },
                |_b, _, _w, _cx| {},
            )
            .absolute()
            .inset_0(),
        )
        .child(left_layer)
        .child(right_layer)
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(frac))
                .w(px(2.0))
                .bg(rgb(0xffffff))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(28.0))
                        .h(px(28.0))
                        .rounded(px(999.0))
                        .bg(t.accent)
                        .border_2()
                        .border_color(rgb(0xffffff))
                        .shadow_md()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(fluent_icon("swap", 13.0, t.accent_text)),
                ),
        )
        .child(div().absolute().top(px(8.0)).left(px(8.0)).child(badge(
            rgba(0x00000099),
            rgb(0xffffff),
            before.title.clone(),
        )))
        .child(div().absolute().top(px(8.0)).right(px(8.0)).child(badge(
            rgba(0x00000099),
            rgb(0xffffff),
            after.title.clone(),
        )))
}

/// Interactive magnifier preview frame showing a zoomed loupe region controlled by `focus_xy` (`0.0..=1.0`).
pub fn image_magnifier(
    t: FluentTheme,
    id: impl Into<ElementId>,
    item: &GalleryItem,
    height_px: f32,
    zoom: f32,
    focus_xy: (f32, f32),
    on_focus: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let bounds_slot = Arc::new(parking_lot::Mutex::new(None::<Bounds<Pixels>>));
    let b_paint = Arc::clone(&bounds_slot);
    let b_move = Arc::clone(&bounds_slot);
    let z = zoom.clamp(1.5, 4.0);
    let (fx, fy) = (focus_xy.0.clamp(0.0, 1.0), focus_xy.1.clamp(0.0, 1.0));
    let loupe = 96.0_f32;
    let loupe_img = item.image.clone().map(|data| {
        img(data)
            .w(relative(z))
            .h(relative(z))
            .object_fit(ObjectFit::Cover)
            .ml(px(-fx * (loupe * (z - 1.0))))
            .mt(px(-fy * (loupe * (z - 1.0))))
            .into_any_element()
    });

    div()
        .id(id)
        .relative()
        .w_full()
        .h(px(height_px))
        .rounded(px(8.0))
        .overflow_hidden()
        .border_1()
        .border_color(t.border_subtle)
        .cursor(CursorStyle::Crosshair)
        .on_mouse_move(move |ev: &MouseMoveEvent, win, cx| {
            if let Some(b) = *b_move.lock() {
                let x = (f32::from(ev.position.x - b.origin.x) / f32::from(b.size.width).max(1.0))
                    .clamp(0.0, 1.0);
                let y = (f32::from(ev.position.y - b.origin.y) / f32::from(b.size.height).max(1.0))
                    .clamp(0.0, 1.0);
                on_focus(&(x, y), win, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _w, _cx| {
                    *b_paint.lock() = Some(bounds);
                },
                |_b, _, _w, _cx| {},
            )
            .absolute()
            .inset_0(),
        )
        .child(gallery_poster(t, item, height_px))
        .child(
            div()
                .absolute()
                .right(px(12.0))
                .bottom(px(12.0))
                .w(px(loupe))
                .h(px(loupe))
                .rounded(px(999.0))
                .overflow_hidden()
                .bg(t.bg_popup)
                .border_2()
                .border_color(t.accent)
                .shadow_lg()
                .flex()
                .items_start()
                .justify_start()
                .children(loupe_img)
                .child(
                    div()
                        .absolute()
                        .bottom(px(4.0))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(badge(rgba(0x000000aa), rgb(0xffffff), format!("{z:.1}x"))),
                ),
        )
}
