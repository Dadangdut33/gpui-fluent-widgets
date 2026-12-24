use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
    variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_slider_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// 1. Horizontal Slider
fluent_slider_with_style("vol", t, {:.2}, {}, on_change);

// 2. Dual-thumb RangeSlider
range_slider("range", t, {:.2}, {:.2}, on_range);

// 3. Vertical Slider
vertical_slider("vslide", t, {:.2}, 110.0, {}, on_vchange);"#,
        app.slider_val / 100.0,
        app.slider_hollow,
        app.range_lo / 100.0,
        app.range_hi / 100.0,
        app.vslider_val / 100.0,
        app.slider_hollow
    );

    let typical_code = r#"// Hook root mouse handlers once for smooth out-of-track dragging:
root.on_mouse_move(|ev, win, cx| { handle_slider_drag_move(ev, win, cx); })
    .on_mouse_up(MouseButton::Left, |_, _, _| { end_slider_drag(); });

fluent_slider("volume", t, self.volume, cx.listener(|this, v: &f32, _, cx| {
    this.volume = *v;
    cx.notify();
}))"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Standard Horizontal Slider",
            format!("Value: {:.0}%", app.slider_val),
            fluent_slider_with_style(
                "demo-sl",
                t,
                (app.slider_val / 100.0).clamp(0.0, 1.0),
                app.slider_hollow,
                cx.listener(|this, v: &f32, _, cx| {
                    this.slider_val = (*v * 100.0).clamp(0.0, 100.0);
                    cx.notify();
                }),
            ),
        ))
        .child(variant_section(
            t,
            "Dual-Thumb Range Slider",
            format!("Range: {:.0}% — {:.0}%", app.range_lo, app.range_hi),
            range_slider(
                "demo-rsl",
                t,
                (app.range_lo / 100.0).clamp(0.0, 1.0),
                (app.range_hi / 100.0).clamp(0.0, 1.0),
                cx.listener(|this, (lo, hi): &(f32, f32), _, cx| {
                    this.range_lo = (*lo * 100.0).clamp(0.0, 100.0);
                    this.range_hi = (*hi * 100.0).clamp(0.0, 100.0);
                    cx.notify();
                }),
            ),
        ))
        .child(variant_section(
            t,
            "Vertical Slider",
            format!("Level: {:.0}%", app.vslider_val),
            div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .child(vertical_slider(
                    "demo-vsl",
                    t,
                    (app.vslider_val / 100.0).clamp(0.0, 1.0),
                    110.0,
                    app.slider_hollow,
                    cx.listener(|this, v: &f32, _, cx| {
                        this.vslider_val = (*v * 100.0).clamp(0.0, 100.0);
                        cx.notify();
                    }),
                ))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_secondary)
                        .child(format!("Current vertical value: {:.0}%", app.vslider_val)),
                ),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "hollow_handle",
            param_switch(
                t,
                "sl-hol",
                app.slider_hollow,
                cx.listener(|this, _, _, cx| {
                    this.slider_hollow = !this.slider_hollow;
                    cx.notify();
                }),
            ),
        ))
        .into_any_element();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "INPUTS",
            "Slider",
            "Continuous horizontal, hollow-handle, dual-thumb range, and vertical Fluent sliders with root drag capture.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-slider",
                title: "fluent_slider / range_slider / vertical_slider",
                qt_equiv: "Slider / HollowHandleSlider",
                summary: "Smooth drag tracking across the whole window via `handle_slider_drag_move`.",
                props: &[
                    PropDoc::new("value", "f32", "0.0..=1.0", "Normalized value along the track."),
                    PropDoc::new("hollow_handle", "bool", "false", "Uses ring-shaped thumb handle."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Active track & thumb core"),
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Unfilled track"),
                ],
                style_notes: &["Register `handle_slider_drag_move` and `end_slider_drag` on your root window container."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
