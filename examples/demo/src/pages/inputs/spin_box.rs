use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch, variant_section,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_spin_box_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"let spin = cx.new(|cx| {{
    FluentSpinBox::new({:.2}, -100.0, 1000.0, {}, t, cx)
        .with_decimals({})
        .with_wheel_mode(SpinWheelMode::{:?})
        .with_keyboard_input({})
        .with_comma_decimal(true)
        .with_compact({})
}});"#,
        app.double_val,
        app.spin_step,
        app.spin_decimals,
        app.spin_wheel_mode,
        app.spin_keyboard_input,
        app.spin_compact
    );

    let typical_code = r#"// Subscribe to SpinBoxEvent::Changed and SpinBoxEvent::Submitted:
let qty = cx.new(|cx| {
    FluentSpinBox::new(1.5, 0.0, 100.0, 0.5, t, cx)
        .with_decimals(2)
        .with_wheel_mode(SpinWheelMode::WhenFocused)
        .with_keyboard_input(true)
        .with_comma_decimal(true) // accepts both "12.5" and "12,5"
});
cx.subscribe(&qty, |this, _, ev: &SpinBoxEvent, cx| {
    if let SpinBoxEvent::Changed(val) = ev {
        this.quantity = *val;
        cx.notify();
    }
});"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Interactive FluentSpinBox (Keyboard, Wheel & Decimal/Comma)",
            format!("Value: {:.*}", app.spin_decimals, app.double_val),
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(app.spin_box_entity.clone())
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child("Click and type numbers (supports both `.` and `,` decimal separators like `12,5`), use Up/Down arrows, or scroll the mouse wheel."),
                ),
        ))
        .child(variant_section(
            t,
            "Integer SpinBox with Suffix & Compact Mode",
            format!("Integer value: {} px", app.spin_val),
            group_layout()
                .gap(SpacingSize::Md)
                .child(app.spin_int_entity.clone())
                .child(spin_box(
                    t,
                    "demo-sb-cmp",
                    app.spin_val,
                    0,
                    500,
                    app.spin_step.max(1.0).round() as i64,
                    true,
                    cx.listener(|this, v: &i64, _, cx| {
                        this.spin_val = *v;
                        let fv = *v as f64;
                        this.spin_int_entity.update(cx, |s, cx| s.set_value(fv, cx));
                        cx.notify();
                    }),
                ))
                .build(),
        ))
        .child(variant_section(
            t,
            "Quick Presets Popup",
            "Jump directly to common numeric presets",
            popover_anchor(
                &app.popups.anchors,
                ActivePopover::SpinPresets.anchor_key(),
                push_button(
                    t,
                    "sb-presets-btn",
                    "Presets Popup",
                    ButtonVariant::Standard,
                    cx.listener(|this, _, win, cx| {
                        this.toggle_popover(ActivePopover::SpinPresets, win, cx);
                    }),
                ),
            ),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "mouse_wheel",
            Some(app.spin_wheel_mode.label().into()),
            param_segment(
                t,
                "sb-whl",
                &[("never", "Off"), ("focus", "Focused"), ("always", "Always")],
                match app.spin_wheel_mode {
                    SpinWheelMode::Never => "never",
                    SpinWheelMode::WhenFocused => "focus",
                    SpinWheelMode::Always => "always",
                },
                cx.listener(|this, v: &String, _, cx| {
                    let mode = match v.as_str() {
                        "never" => SpinWheelMode::Never,
                        "always" => SpinWheelMode::Always,
                        _ => SpinWheelMode::WhenFocused,
                    };
                    this.spin_wheel_mode = mode;
                    this.spin_box_entity
                        .update(cx, |s, cx| s.set_wheel_mode(mode, cx));
                    this.spin_int_entity
                        .update(cx, |s, cx| s.set_wheel_mode(mode, cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "keyboard_input",
            param_switch(
                t,
                "sb-kbd",
                app.spin_keyboard_input,
                cx.listener(|this, _, _, cx| {
                    this.spin_keyboard_input = !this.spin_keyboard_input;
                    let allow = this.spin_keyboard_input;
                    this.spin_box_entity
                        .update(cx, |s, cx| s.set_allow_keyboard_input(allow, cx));
                    this.spin_int_entity
                        .update(cx, |s, cx| s.set_allow_keyboard_input(allow, cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "decimals",
            Some(format!("{} digits", app.spin_decimals).into()),
            param_segment(
                t,
                "sb-dec",
                &[("0", "0"), ("1", "1"), ("2", "2")],
                &app.spin_decimals.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    let d = v.parse().unwrap_or(2);
                    this.spin_decimals = d;
                    this.spin_box_entity
                        .update(cx, |s, cx| s.set_decimals(d, cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "step",
            Some(format!("{}", app.spin_step).into()),
            param_segment(
                t,
                "sb-step",
                &[("0.5", "0.5"), ("1", "1"), ("5", "5"), ("10", "10")],
                if (app.spin_step - 0.5).abs() < 0.01 {
                    "0.5"
                } else if (app.spin_step - 5.0).abs() < 0.01 {
                    "5"
                } else if (app.spin_step - 10.0).abs() < 0.01 {
                    "10"
                } else {
                    "1"
                },
                cx.listener(|this, v: &String, _, cx| {
                    let st = v.parse::<f64>().unwrap_or(1.0);
                    this.spin_step = st;
                    this.spin_box_entity.update(cx, |s, cx| s.set_step(st, cx));
                    this.spin_int_entity
                        .update(cx, |s, cx| s.set_step(st.max(1.0), cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "compact",
            param_switch(
                t,
                "sb-cmp",
                app.spin_compact,
                cx.listener(|this, _, _, cx| {
                    this.spin_compact = !this.spin_compact;
                    let c = this.spin_compact;
                    this.spin_box_entity
                        .update(cx, |s, cx| s.set_compact(c, cx));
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
            "SpinBox",
            "Interactive numeric stepper supporting configurable mouse wheel scrolling, numeric-only keyboard entry, decimals with `.` or `,` separators, and quick presets.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-spinbox",
                title: "FluentSpinBox / spin_box / double_spin_box",
                qt_equiv: "SpinBox / CompactSpinBox / DoubleSpinBox",
                summary: "Clamped numeric stepper with keyboard filtering, comma/dot decimal parsing, and configurable wheel behavior.",
                props: &[
                    PropDoc::new("wheel_mode", "SpinWheelMode", "WhenFocused", "Never, WhenFocused, or Always mouse wheel stepping."),
                    PropDoc::new("allow_keyboard_input", "bool", "true", "Permits direct numeric typing (`0-9`, `-`, `.`, `,`) while ignoring letters."),
                    PropDoc::new("allow_comma_decimal", "bool", "true", "Normalizes comma `,` decimal input (e.g. `12,5`) to `12.5` automatically."),
                    PropDoc::new("decimals", "usize", "0", "Number of decimal places (0 for integer mode)."),
                    PropDoc::new("min / max / step", "f64", "—", "Numeric bounds and increment step."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Numeric input shell"),
                    StyleTokenDoc::color("t.accent", t.accent, "Focused bottom indicator bar"),
                ],
                style_notes: &[
                    "Switch `mouse_wheel` to `Always` to scroll the value without focusing first, or `Off` to disable wheel stepping completely.",
                    "Disable `keyboard_input` to lock entry to the `+`/`-` stepper buttons and Up/Down arrows.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
