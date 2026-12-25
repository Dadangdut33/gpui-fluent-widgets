use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_step_bar_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let steps = ["Account", "Workspace", "Integrations", "Launch"];
    let code = format!(
        r#"// Active step index: {}
stepper_step(t, idx + 1, label, idx < {}, idx == {})"#,
        app.step_idx, app.step_idx, app.step_idx
    );

    let typical_code = r#"let stages = ["Account", "Workspace", "Review", "Launch"];
let mut row = div().flex().items_center().gap(px(14.0));
for (idx, label) in stages.iter().enumerate() {
    row = row.child(stepper_step(t, idx + 1, *label, idx < self.step, idx == self.step));
}"#;

    let mut step_row = div().flex().flex_wrap().items_center().gap(px(14.0));
    for (idx, lbl) in steps.iter().enumerate() {
        step_row = step_row.child(
            div()
                .id(SharedString::from(format!("demo-stp-{idx}")))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.step_idx = idx;
                    cx.notify();
                }))
                .child(stepper_step(
                    t,
                    idx + 1,
                    *lbl,
                    idx < app.step_idx,
                    idx == app.step_idx,
                )),
        );
    }

    let preview = div().flex().flex_col().gap(px(12.0)).child(step_row).child(
        group_layout()
            .gap(SpacingSize::Sm)
            .child(push_button(
                t,
                "stp-prev",
                "Previous",
                ButtonVariant::Standard,
                cx.listener(|this, _, _, cx| {
                    this.step_idx = this.step_idx.saturating_sub(1);
                    cx.notify();
                }),
            ))
            .child(push_button(
                t,
                "stp-next",
                "Next Step",
                ButtonVariant::Primary,
                cx.listener(|this, _, _, cx| {
                    this.step_idx = (this.step_idx + 1).min(3);
                    cx.notify();
                }),
            ))
            .build(),
    );

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "NAVIGATION",
            "StepBar",
            "Multi-step wizard progress bar with completed checkmarks and clickable steps.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "nav-stepbar",
                title: "stepper_step",
                qt_equiv: "StepBar / FluentStepper",
                summary: "Tracks completed, active, and upcoming wizard stages cleanly.",
                props: &[
                    PropDoc::new(
                        "step_number",
                        "usize",
                        "1",
                        "1-based step index shown inside the indicator circle.",
                    ),
                    PropDoc::new(
                        "completed / active",
                        "bool",
                        "false",
                        "Switches between checkmark, accent ring, and pending styling.",
                    ),
                ],
                style_tokens: &[
                    StyleTokenDoc::color(
                        "t.accent",
                        t.accent,
                        "Active & completed step indicators",
                    ),
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Upcoming step circle"),
                ],
                style_notes: &["Click any step circle directly or use the Previous/Next buttons."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
