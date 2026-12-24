use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_checkbox_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"checkbox_state(
    t,
    CheckBoxState::{:?},
    {},
    "Tri-state Fluent CheckBox",
)"#,
        app.check_state, app.check_disabled
    );

    let typical_code = r#"div()
    .id("opt-gpu")
    .cursor_pointer()
    .on_click(cx.listener(|this, _, _, cx| {
        this.gpu_enabled = !this.gpu_enabled;
        cx.notify();
    }))
    .child(checkbox_state(
        t,
        if self.gpu_enabled { CheckBoxState::Checked } else { CheckBoxState::Unchecked },
        false,
        "Enable hardware acceleration",
    ))"#;

    let preview = stack()
        .gap(SpacingSize::Sm)
        .child(
            div()
                .id("demo-cb")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    if !this.check_disabled {
                        this.check_state = match this.check_state {
                            CheckBoxState::Unchecked => CheckBoxState::PartiallyChecked,
                            CheckBoxState::PartiallyChecked => CheckBoxState::Checked,
                            CheckBoxState::Checked => CheckBoxState::Unchecked,
                        };
                        cx.notify();
                    }
                }))
                .child(checkbox_state(
                    t,
                    app.check_state,
                    app.check_disabled,
                    "Tri-state Fluent CheckBox (click to cycle)",
                )),
        )
        .child(
            div()
                .id("demo-cb-sub")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    if !this.check_disabled {
                        this.sub_check_on = !this.sub_check_on;
                        cx.notify();
                    }
                }))
                .child(checkbox_state(
                    t,
                    if app.sub_check_on {
                        CheckBoxState::Checked
                    } else {
                        CheckBoxState::Unchecked
                    },
                    app.check_disabled,
                    "Secondary option",
                )),
        )
        .build();

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "state",
            Some(format!("{:?}", app.check_state).into()),
            param_segment(
                t,
                "cb-st",
                &[("u", "Unchecked"), ("i", "Partial"), ("c", "Checked")],
                match app.check_state {
                    CheckBoxState::Unchecked => "u",
                    CheckBoxState::PartiallyChecked => "i",
                    CheckBoxState::Checked => "c",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.check_state = match v.as_str() {
                        "i" => CheckBoxState::PartiallyChecked,
                        "c" => CheckBoxState::Checked,
                        _ => CheckBoxState::Unchecked,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "disabled",
            param_switch(
                t,
                "cb-dis",
                app.check_disabled,
                cx.listener(|this, _, _, cx| {
                    this.check_disabled = !this.check_disabled;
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
            "CheckBox",
            "Tri-state Fluent checkbox supporting Unchecked, PartiallyChecked, Checked, and Disabled states.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-checkbox",
                title: "checkbox_state",
                qt_equiv: "CheckBox",
                summary: "Supports tri-state parent/child selection hierarchies.",
                props: &[
                    PropDoc::new("state", "CheckBoxState", "Unchecked", "Unchecked, PartiallyChecked, or Checked."),
                    PropDoc::new("disabled", "bool", "false", "Dims box and suppresses click handling."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Checked & indeterminate fill"),
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Unchecked interior"),
                ],
                style_notes: &["Renders an accent minus bar for `CheckBoxState::PartiallyChecked`."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
