use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_pin_input_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let val = app.pin_input.read(cx).value().to_string();
    let code = format!(
        r#"let pin = cx.new(|cx| {{
    FluentPinInput::new({}, {}, cx)
        .with_alphanumeric({})
        .with_theme(t)
}});"#,
        app.pin_len, app.pin_masked, app.pin_alphanumeric
    );

    let typical_code = r#"let otp = cx.new(|cx| {
    FluentPinInput::new(6, false, cx)
        .with_alphanumeric(true) // accepts both digits 0-9 and letters A-Z
        .with_theme(t)
});
cx.subscribe(&otp, |this, _, ev: &PinInputEvent, cx| {
    if let PinInputEvent::Completed(code) = ev {
        this.verify_otp(code, cx);
    }
});"#;

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(app.pin_input.clone())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(badge(
                    t.bg_control,
                    t.text_secondary,
                    format!(
                        "Entered code: \"{}\"",
                        if val.is_empty() { "—" } else { &val }
                    ),
                ))
                .child(push_button(
                    t,
                    "pin-clr",
                    "Clear",
                    ButtonVariant::Standard,
                    cx.listener(|this, _, _, cx| {
                        this.pin_input.update(cx, |p, cx| p.clear(cx));
                        cx.notify();
                    }),
                )),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(if app.pin_alphanumeric {
                    "Alphanumeric mode ON: click a slot and type letters (A-Z) or digits (0-9), or paste with Ctrl+V."
                } else {
                    "Digits-only mode: enable `alphanumeric` in Properties to accept letters A-Z as well."
                }),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "length",
            Some(format!("{} slots", app.pin_len).into()),
            param_segment(
                t,
                "pin-len",
                &[("4", "4"), ("6", "6"), ("8", "8")],
                &app.pin_len.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    let len = v.parse().unwrap_or(6);
                    this.pin_len = len;
                    this.pin_input.update(cx, |p, cx| p.set_length(len, cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "alphanumeric",
            param_switch(
                t,
                "pin-an",
                app.pin_alphanumeric,
                cx.listener(|this, _, _, cx| {
                    this.pin_alphanumeric = !this.pin_alphanumeric;
                    let a = this.pin_alphanumeric;
                    this.pin_input
                        .update(cx, |p, cx| p.set_alphanumeric(a, cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "masked",
            param_switch(
                t,
                "pin-msk",
                app.pin_masked,
                cx.listener(|this, _, _, cx| {
                    this.pin_masked = !this.pin_masked;
                    let m = this.pin_masked;
                    this.pin_input.update(cx, |p, cx| p.set_masked(m, cx));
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
            "PinInput",
            "Keyboard-focusable OTP / PIN input supporting digits, letters (`alphanumeric`), Backspace, Left/Right navigation, and multi-character Ctrl+V paste.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-pin",
                title: "FluentPinInput",
                qt_equiv: "PinBox / FluentPinInput",
                summary: "Click any slot and type digits or letters directly on your keyboard, or paste an entire code.",
                props: &[
                    PropDoc::new("length", "usize", "6", "Number of OTP/PIN slots."),
                    PropDoc::new("alphanumeric", "bool", "false", "Allows letters A-Z / a-z in addition to digits 0-9."),
                    PropDoc::new("masked", "bool", "false", "Displays bullet dots instead of plaintext characters."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Individual slot fill"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active focused slot border"),
                ],
                style_notes: &["Emits `PinInputEvent::Changed(String)` and `PinInputEvent::Completed(String)` when all slots are filled."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
