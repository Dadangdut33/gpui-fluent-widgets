use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_slider,
    param_switch, variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_progress_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// 1. Determinate progress bar & ring
progress_bar(t, {:.2}, {:.1}, {});
progress_ring(t, {:.2}, {:.0}, 5.0);

// 2. Indeterminate bar & ring with Start/Stop control
indeterminate_progress_bar_animated(t, "indet-bar", {}, {:.1});
indeterminate_progress_ring_animated(t, "indet-ring", {}, {:.0}, 5.0);"#,
        app.progress_val,
        app.progress_bar_h,
        app.progress_paused,
        app.progress_val,
        app.progress_ring_sz,
        app.indet_running,
        app.progress_bar_h,
        app.indet_running,
        app.progress_ring_sz
    );

    let typical_code = r#"// Show determinate progress when total size is known, or indeterminate while waiting:
if let Some(pct) = self.download_fraction {
    progress_bar(t, pct, 6.0, self.paused)
} else {
    indeterminate_progress_bar_animated(t, "dl-busy", self.is_busy, 6.0)
}"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Determinate Progress Bar & Ring",
            format!("{}% complete", (app.progress_val * 100.0).round() as i32),
            div()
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
                                .text_color(t.text_secondary)
                                .child("Toggle Start/Stop or drag the value slider"),
                        )
                        .child(push_button(
                            t,
                            "pr-det-go",
                            if app.det_running { "Stop" } else { "Start" },
                            ButtonVariant::Primary,
                            cx.listener(|this, _, _, cx| {
                                this.toggle_determinate_demo(cx);
                            }),
                        )),
                )
                .child(progress_bar(
                    t,
                    app.progress_val,
                    app.progress_bar_h,
                    app.progress_paused,
                ))
                .child(progress_ring(
                    t,
                    app.progress_val,
                    app.progress_ring_sz,
                    5.0,
                )),
        ))
        .child(variant_section(
            t,
            "Indeterminate Progress Bar & Ring",
            if app.indet_running {
                "Animating"
            } else {
                "Stopped"
            },
            div()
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
                                .text_color(t.text_secondary)
                                .child("Continuous sweep & spinner with Start/Stop"),
                        )
                        .child(push_button(
                            t,
                            "pr-indet-go",
                            if app.indet_running { "Stop" } else { "Start" },
                            ButtonVariant::Standard,
                            cx.listener(|this, _, _, cx| {
                                this.indet_running = !this.indet_running;
                                cx.notify();
                            }),
                        )),
                )
                .child(indeterminate_progress_bar_animated(
                    t,
                    "demo-indet-bar",
                    app.indet_running,
                    app.progress_bar_h,
                ))
                .child(indeterminate_progress_ring_animated(
                    t,
                    "demo-indet-ring",
                    app.indet_running,
                    app.progress_ring_sz,
                    5.0,
                )),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "value",
            param_slider(
                t,
                "pr-val",
                app.progress_val,
                0.0,
                1.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.progress_val = *v;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "paused",
            param_switch(
                t,
                "pr-pau",
                app.progress_paused,
                cx.listener(|this, _, _, cx| {
                    this.progress_paused = !this.progress_paused;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "bar_height",
            param_slider(
                t,
                "pr-bh",
                app.progress_bar_h,
                3.0,
                12.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.progress_bar_h = *v;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "ring_size",
            param_slider(
                t,
                "pr-rs",
                app.progress_ring_sz,
                32.0,
                80.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.progress_ring_sz = *v;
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
            "FEEDBACK & STATUS",
            "ProgressBar & ProgressRing",
            "Determinate and indeterminate linear bars & radial rings with live Start/Stop controls.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "st-progress",
                title: "progress_bar & progress_ring",
                qt_equiv: "ProgressBar / IndeterminateProgressBar / ProgressRing",
                summary: "Vector-drawn rings and GPU-animated indeterminate sweeps honoring `t.motion`.",
                props: &[
                    PropDoc::new("fraction", "f32", "0.0", "Normalized completion in `0.0..=1.0`."),
                    PropDoc::new("running", "bool", "false", "Starts or stops the indeterminate animation loop."),
                    PropDoc::new("paused", "bool", "false", "Switches determinate fill to warning amber."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Active progress fill"),
                    StyleTokenDoc::color("t.warning", t.warning, "Paused state fill"),
                    StyleTokenDoc::motion("t.motion", "Indeterminate sweep timing"),
                ],
                style_notes: &["Click `Start` on either determinate or indeterminate sections to see live animation."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
