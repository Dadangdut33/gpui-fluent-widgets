use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_switch_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"switch_button(
    t, "autosave", {}, "Enabled", "Disabled",
    IndicatorPosition::{:?},
    cx.listener(|this, _, _, cx| {{ this.enabled = !this.enabled; cx.notify(); }}),
)"#,
        app.switch_on, app.switch_pos
    );

    let typical_code = r#"setting_card(
    t,
    "zap",
    "Auto-save workspace",
    "Save open documents automatically every 30 seconds",
    switch_button(t, "sw-auto", self.autosave, "On", "Off", IndicatorPosition::Right, on_toggle),
)"#;

    let preview = switch_button(
        t,
        "demo-sw",
        app.switch_on,
        "Enabled",
        "Disabled",
        app.switch_pos,
        cx.listener(|this, _, _, cx| {
            this.switch_on = !this.switch_on;
            cx.notify();
        }),
    );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "checked",
            param_switch(
                t,
                "sw-chk",
                app.switch_on,
                cx.listener(|this, _, _, cx| {
                    this.switch_on = !this.switch_on;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "indicator_pos",
            Some(format!("{:?}", app.switch_pos).into()),
            param_segment(
                t,
                "sw-pos",
                &[("l", "Left"), ("r", "Right")],
                if app.switch_pos == IndicatorPosition::Left {
                    "l"
                } else {
                    "r"
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.switch_pos = if v == "r" {
                        IndicatorPosition::Right
                    } else {
                        IndicatorPosition::Left
                    };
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
            "SwitchButton",
            "Spring-animated Windows 11 toggle switch honoring `t.motion`.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-switch",
                title: "switch_button",
                qt_equiv: "SwitchButton",
                summary: "Physics-driven knob slide transition with left or right label alignment.",
                props: &[
                    PropDoc::new("checked", "bool", "false", "Toggle state."),
                    PropDoc::new("position", "IndicatorPosition", "Left", "Places the track before or after the label."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Active track background"),
                    StyleTokenDoc::motion("t.motion", "Spring physics knob slide"),
                ],
                style_notes: &["Automatically reduces motion when `t.motion` is set to `AnimationPreset::Off`."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
