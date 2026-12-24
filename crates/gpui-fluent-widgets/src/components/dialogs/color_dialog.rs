use crate::common::color::{Hsv, format_hex, hsv_to_rgb, rgb_to_hsv, rgba_with_alpha};
use crate::common::theme::FluentTheme;
use crate::components::slider::fluent_slider;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Pure GPUI Fluent color dialog with continuous 2D Saturation/Value panel (`HuePanel`),
/// rainbow hue strip, RGB/Hex readout, and brightness presets (`ColorDialog`).
pub fn color_dialog(
    t: FluentTheme,
    selected: Rgba,
    on_pick: impl Fn(&Rgba, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_pick);
    let hsv = rgb_to_hsv(selected);
    let hex = format_hex(selected, false);
    let r_u8 = (selected.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g_u8 = (selected.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b_u8 = (selected.b.clamp(0.0, 1.0) * 255.0).round() as u8;

    // 2D Saturation/Value interactive panel rendered as crisp canvas cells.
    let sv_bounds = std::sync::Arc::new(parking_lot::Mutex::new(None::<Bounds<Pixels>>));
    let sv_paint = std::sync::Arc::clone(&sv_bounds);
    let sv_click = std::sync::Arc::clone(&sv_bounds);
    let cb_sv = Rc::clone(&cb);
    let cur_h = hsv.h;
    let cur_s = hsv.s;
    let cur_v = hsv.v;
    let sv_panel = div()
        .id("color-sv-panel")
        .w_full()
        .h(px(120.0))
        .rounded(px(6.0))
        .overflow_hidden()
        .border_1()
        .border_color(t.border_control)
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
            if let Some(b) = *sv_click.lock() {
                let s = ((f32::from(ev.position.x - b.origin.x))
                    / f32::from(b.size.width).max(1.0))
                .clamp(0.0, 1.0);
                let v = (1.0
                    - (f32::from(ev.position.y - b.origin.y)) / f32::from(b.size.height).max(1.0))
                .clamp(0.0, 1.0);
                let col = hsv_to_rgb(Hsv { h: cur_h, s, v });
                cb_sv(&col, win, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _w, _cx| {
                    *sv_paint.lock() = Some(bounds);
                },
                move |bounds, _, window, _cx| {
                    let cols = 20usize;
                    let rows = 12usize;
                    let cw = f32::from(bounds.size.width) / cols as f32;
                    let ch = f32::from(bounds.size.height) / rows as f32;
                    for ry in 0..rows {
                        let v = 1.0 - (ry as f32 + 0.5) / rows as f32;
                        for rx in 0..cols {
                            let s = (rx as f32 + 0.5) / cols as f32;
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(
                                        bounds.origin.x + px(rx as f32 * cw),
                                        bounds.origin.y + px(ry as f32 * ch),
                                    ),
                                    size(px(cw + 0.8), px(ch + 0.8)),
                                ),
                                hsv_to_rgb(Hsv { h: cur_h, s, v }),
                            ));
                        }
                    }
                    let mx = bounds.origin.x + px(cur_s * f32::from(bounds.size.width));
                    let my = bounds.origin.y + px((1.0 - cur_v) * f32::from(bounds.size.height));
                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(mx - px(5.0), my - px(5.0)),
                            size(px(10.0), px(10.0)),
                        ),
                        corner_radii: Corners::all(px(5.0)),
                        background: selected.into(),
                        border_widths: Edges::all(px(2.0)),
                        border_color: rgb(0xffffff).into(),
                        border_style: BorderStyle::Solid,
                    });
                },
            )
            .size_full(),
        );

    let mut hue_row = div().flex().items_center().gap(px(3.0)).flex_wrap();
    for i in 0..18 {
        let h = i as f32 * 20.0;
        let col = hsv_to_rgb(Hsv {
            h,
            s: hsv.s.max(0.75),
            v: hsv.v.max(0.85),
        });
        let cb_c = Rc::clone(&cb);
        hue_row = hue_row.child(
            div()
                .id(SharedString::from(format!("hue-sw-{i}")))
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(3.0))
                .bg(col)
                .border_1()
                .border_color(t.border_subtle)
                .cursor_pointer()
                .on_click(move |_, win, cx| cb_c(&col, win, cx)),
        );
    }
    let mut val_row = div().flex().items_center().gap(px(4.0));
    for step in [0.2f32, 0.35, 0.5, 0.65, 0.8, 0.92, 1.0] {
        let col = hsv_to_rgb(Hsv {
            h: hsv.h,
            s: hsv.s.max(0.6),
            v: step,
        });
        let cb_c = Rc::clone(&cb);
        val_row = val_row.child(
            div()
                .id(SharedString::from(format!(
                    "val-sw-{}",
                    (step * 100.0) as u32
                )))
                .flex_1()
                .h(px(18.0))
                .rounded(px(4.0))
                .bg(col)
                .border_1()
                .border_color(t.border_subtle)
                .cursor_pointer()
                .on_click(move |_, win, cx| cb_c(&col, win, cx)),
        );
    }
    div()
        .w(px(360.0))
        .p(px(14.0))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_control)
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child("Color Picker"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .w(px(24.0))
                                .h(px(18.0))
                                .rounded(px(4.0))
                                .bg(selected)
                                .border_1()
                                .border_color(t.border_control),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(t.text_secondary)
                                .child(format!("{hex}  RGB({r_u8}, {g_u8}, {b_u8})")),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().min_w(px(0.0)).child(sv_panel))
                .child(
                    div()
                        .w(px(28.0))
                        .h(px(120.0))
                        .rounded(px(6.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(t.border_control)
                        .flex()
                        .flex_col()
                        .child(div().flex_1().bg(selected))
                        .child(div().flex_1().bg(t.accent)),
                ),
        )
        .child(hue_row)
        .child(val_row)
}

/// Compact dropdown color swatch palette popover for quick accent selection.
pub fn color_palette_popover(
    t: FluentTheme,
    id_prefix: &'static str,
    palette: &[Rgba],
    selected: Rgba,
    on_pick: impl Fn(&Rgba, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_pick);
    div()
        .w(px(210.0))
        .p(px(10.0))
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .shadow_lg()
        .flex()
        .flex_wrap()
        .gap(px(6.0))
        .children(palette.iter().copied().enumerate().map(|(idx, col)| {
            let is_sel = (col.r - selected.r).abs() < 0.02
                && (col.g - selected.g).abs() < 0.02
                && (col.b - selected.b).abs() < 0.02;
            let cb_c = Rc::clone(&cb);
            div()
                .id(SharedString::from(format!("{id_prefix}-pal-{idx}")))
                .w(px(26.0))
                .h(px(26.0))
                .rounded(px(5.0))
                .bg(col)
                .border_2()
                .border_color(if is_sel {
                    rgb(0xffffff)
                } else {
                    rgba(0x00000022)
                })
                .cursor_pointer()
                .hover(move |s| s.border_color(t.accent))
                .on_click(move |_, w, cx| cb_c(&col, w, cx))
        }))
}

/// Extended color dialog adding alpha/opacity slider and optional inline Hex/RGB input slots (`ColorDialog`).
#[allow(clippy::too_many_arguments)]
pub fn color_dialog_with_alpha(
    t: FluentTheme,
    selected: Rgba,
    hex_input: Option<AnyElement>,
    on_pick: impl Fn(&Rgba, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_pick);
    let cb_a = Rc::clone(&cb);
    let alpha_pct = (selected.a.clamp(0.0, 1.0) * 100.0).round() as u32;
    color_dialog(t, selected, move |col, win, cx| {
        cb(&rgba_with_alpha(*col, selected.a), win, cx);
    })
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(t.text_muted)
                    .w(px(46.0))
                    .child("Opacity"),
            )
            .child(fluent_slider(
                "color-alpha-slider",
                t,
                selected.a.clamp(0.0, 1.0),
                move |v, win, cx| {
                    cb_a(&rgba_with_alpha(selected, *v), win, cx);
                },
            ))
            .child(
                div()
                    .w(px(36.0))
                    .text_size(px(11.0))
                    .text_color(t.text_secondary)
                    .child(format!("{alpha_pct}%")),
            ),
    )
    .when_some(hex_input, |d, slot| {
        d.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .w(px(46.0))
                        .child("Hex"),
                )
                .child(div().flex_1().min_w(px(0.0)).child(slot)),
        )
    })
}
