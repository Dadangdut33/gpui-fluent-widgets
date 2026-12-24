use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_shortcut_picker_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"shortcut_picker(
    t,
    "app-shortcut",
    "{}",
    {},
    cx.listener(|this, _, win, cx| {{
        this.recording = !this.recording;
        win.focus(&this.focus_handle, cx);
        cx.notify();
    }}),
)"#,
        app.shortcut, app.shortcut_recording
    );

    let typical_code = r#"// Capture the next key combination in your root view's on_key_down handler:
if self.shortcut_recording {
    let mut parts = Vec::new();
    if ev.keystroke.modifiers.control { parts.push("Ctrl".to_string()); }
    if ev.keystroke.modifiers.alt { parts.push("Alt".to_string()); }
    if ev.keystroke.modifiers.shift { parts.push("Shift".to_string()); }
    let key = ev.keystroke.key.to_uppercase();
    if !matches!(key.as_str(), "CONTROL" | "SHIFT" | "ALT") {
        parts.push(key);
        self.shortcut = parts.join("+");
        self.shortcut_recording = false;
        cx.stop_propagation();
        cx.notify();
    }
}"#;

    let preview = div()
        .w(px(360.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(shortcut_picker(
            t,
            "demo-sc-picker",
            &app.shortcut,
            app.shortcut_recording,
            cx.listener(|this, _, win, cx| {
                this.shortcut_recording = !this.shortcut_recording;
                win.focus(&this.focus_handle, cx);
                cx.notify();
            }),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(badge(
                    rgba_with_alpha(t.accent, 0.14),
                    t.accent,
                    if app.shortcut_recording {
                        "Listening — press any key combo...".to_string()
                    } else {
                        format!("Bound shortcut: {}", app.shortcut)
                    },
                ))
                .child(push_button(
                    t,
                    "sc-reset",
                    "Reset Default",
                    ButtonVariant::Standard,
                    cx.listener(|this, _, _, cx| {
                        this.shortcut = "Ctrl+Shift+P".into();
                        this.shortcut_recording = false;
                        cx.notify();
                    }),
                )),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "INPUTS",
            "ShortcutPicker",
            "Interactive keyboard shortcut recorder with live modifier detection (`Ctrl`, `Alt`, `Shift` + key).",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-shortcut-picker",
                title: "shortcut_picker",
                qt_equiv: "ShortcutPicker",
                summary: "Click to enter recording mode, press any combination like `Ctrl+Shift+K`, and bind it immediately.",
                props: &[
                    PropDoc::new("shortcut", "&str", "\"Ctrl+Shift+P\"", "Formatted shortcut string rendered inside the badge."),
                    PropDoc::new("recording", "bool", "false", "Highlights the border and waits for the next non-modifier keystroke."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Shortcut box background"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active recording ring"),
                ],
                style_notes: &["Focus the view's `FocusHandle` when entering recording mode so `on_key_down` receives keystrokes immediately."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
