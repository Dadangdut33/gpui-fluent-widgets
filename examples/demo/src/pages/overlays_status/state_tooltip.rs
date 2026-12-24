use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_slider,
    param_switch,
};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_state_tooltip_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let title = if app.state_tip_done {
        "Export completed"
    } else if app.state_tip_progress.is_some() {
        "Packaging artifacts..."
    } else {
        "Preparing build workspace..."
    };
    let subtitle = if app.state_tip_done {
        "Bundle saved cleanly — ready to dismiss."
    } else if let Some(p) = app.state_tip_progress {
        if p < 0.5 {
            "Compressing release assets and shaders..."
        } else {
            "Finalizing package checksums..."
        }
    } else {
        "Analyzing dependency graph in background..."
    };

    let code = format!(
        r#"// Animated background-task progress pill (indeterminate spinner OR determinate % ring + bottom bar)
state_tool_tip_with_progress(
    t,
    "export-task",
    "{title}",
    "{subtitle}",
    {:?}, // None = spinning indeterminate ring, Some(0.0..=1.0) = radial progress + % badge
    {},
    Some(Box::new(on_close)),
)"#,
        app.state_tip_progress, app.state_tip_done
    );

    let typical_code = r#"// Float a live StateToolTip in the corner while a long-running async task runs so the user can keep working:
if let Some(job) = &self.background_job {
    deferred(
        div().absolute().bottom(px(16.0)).right(px(16.0)).child(
            state_tool_tip_with_progress(
                t, "job-pill", &job.title, &job.detail,
                job.progress, job.completed,
                Some(Box::new(on_dismiss)),
            ),
        ),
    ).with_priority(88)
}"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(12.0))
        .child(state_tool_tip_with_progress(
            t,
            "demo-stt-preview",
            title,
            subtitle,
            app.state_tip_progress,
            app.state_tip_done,
            Some(Box::new(cx.listener(|this, _, _, cx| {
                this.state_tip_running = false;
                this.state_tip_done = false;
                this.state_tip_progress = None;
                this.state_tip_floating = false;
                cx.notify();
            }))),
        ))
        .child(
            group_layout()
                .gap(SpacingSize::Sm)
                .child(push_button(
                    t,
                    "stt-run-task",
                    if app.state_tip_running {
                        "Task Running..."
                    } else {
                        "Run Simulated Background Task"
                    },
                    ButtonVariant::Primary,
                    cx.listener(|this, _, _, cx| {
                        this.start_state_tooltip_task(cx);
                    }),
                ))
                .child(push_button(
                    t,
                    "stt-pin-corner",
                    if app.state_tip_floating {
                        "Unpin Corner Widget"
                    } else {
                        "Pin Floating Corner Widget"
                    },
                    ButtonVariant::Standard,
                    cx.listener(|this, _, _, cx| {
                        this.state_tip_floating = !this.state_tip_floating;
                        cx.notify();
                    }),
                ))
                .build(),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child("Unlike transient InfoBar toasts, StateToolTip tracks an active background job (compile, export, upload) with a live progress ring & bar until it finishes."),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "completed",
            param_switch(
                t,
                "stt-done",
                app.state_tip_done,
                cx.listener(|this, _, _, cx| {
                    this.state_tip_running = false;
                    this.state_tip_done = !this.state_tip_done;
                    if this.state_tip_done {
                        this.state_tip_progress = Some(1.0);
                    }
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "determinate",
            param_switch(
                t,
                "stt-det",
                app.state_tip_progress.is_some(),
                cx.listener(|this, _, _, cx| {
                    this.state_tip_running = false;
                    this.state_tip_done = false;
                    this.state_tip_progress = if this.state_tip_progress.is_some() {
                        None
                    } else {
                        Some(0.42)
                    };
                    cx.notify();
                }),
            ),
        ))
        .when_some(app.state_tip_progress, |d, pct| {
            d.child(param_row(
                t,
                "progress",
                param_slider(
                    t,
                    "stt-pct",
                    pct,
                    0.0,
                    1.0,
                    cx.listener(|this, v: &f32, _, cx| {
                        this.state_tip_running = false;
                        this.state_tip_progress = Some(*v);
                        this.state_tip_done = *v >= 0.999;
                        cx.notify();
                    }),
                ),
            ))
        })
        .child(param_row(
            t,
            "pin_floating",
            param_switch(
                t,
                "stt-float",
                app.state_tip_floating,
                cx.listener(|this, _, _, cx| {
                    this.state_tip_floating = !this.state_tip_floating;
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
            "StateToolTip",
            "Persistent floating background-task progress pill with animated spinning or determinate progress ring, bottom progress bar, and completion transition.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "st-state-tooltip",
                title: "state_tool_tip & state_tool_tip_with_progress",
                qt_equiv: "StateToolTip",
                summary: "Stays visible in a window corner while an async job runs (indeterminate spinner → determinate % → green completed checkmark) without blocking the UI.",
                props: &[
                    PropDoc::new("progress", "Option<f32>", "None", "`None` renders an animated spinning ring + sweeping bar; `Some(0.0..=1.0)` renders radial ring + `%` badge."),
                    PropDoc::new("completed", "bool", "false", "Transitions cleanly to a green check-circle emblem and `Done` badge."),
                    PropDoc::new("on_close", "Option<ClickHandler>", "None", "Optional close/dismiss button callback."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Floating task card background"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active progress ring & bottom bar"),
                    StyleTokenDoc::color("t.success", t.success, "Completed checkmark & accent bar"),
                ],
                style_notes: &["Click `Run Simulated Background Task` or `Pin Floating Corner Widget` to watch it run live even while switching pages."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
