use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_radio_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let options = ["Balanced (Default)", "High Performance", "Power Saver"];
    let code = format!(
        r#"radio_button(
    t, "radio-0", selected == 0, "Balanced (Default)",
    cx.listener(|this, _, _, cx| {{ this.selected = 0; cx.notify(); }}),
) // active index = {}"#,
        app.radio_idx
    );

    let typical_code = r#"let mut group = stack().gap(SpacingSize::Sm);
for (idx, label) in ["Balanced", "Performance", "Eco"].iter().enumerate() {
    group = group.child(radio_button(
        t,
        SharedString::from(format!("mode-{idx}")),
        self.mode_idx == idx,
        *label,
        cx.listener(move |this, _, _, cx| { this.mode_idx = idx; cx.notify(); }),
    ));
}"#;

    let mut preview = stack().gap(SpacingSize::Sm);
    for (idx, lbl) in options.iter().enumerate() {
        preview = preview.child(radio_button(
            t,
            SharedString::from(format!("demo-rad-{idx}")),
            app.radio_idx == idx,
            *lbl,
            cx.listener(move |this, _, _, cx| {
                this.radio_idx = idx;
                cx.notify();
            }),
        ));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "INPUTS",
            "RadioButton",
            "Mutually exclusive Windows 11 radio option with animated inner accent ring.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-radio",
                title: "radio_button",
                qt_equiv: "RadioButton",
                summary: "Crisp circular Fluent radio button for single-choice settings groups.",
                props: &[
                    PropDoc::new(
                        "checked",
                        "bool",
                        "false",
                        "Whether this option is currently active.",
                    ),
                    PropDoc::new(
                        "label",
                        "SharedString",
                        "—",
                        "Text shown alongside the radio indicator.",
                    ),
                ],
                style_tokens: &[StyleTokenDoc::color(
                    "t.accent",
                    t.accent,
                    "Selected outer ring",
                )],
                style_notes: &[
                    "Compose multiple `radio_button` calls inside a `Stack` or `Group`.",
                ],
                code,
                typical_code,
            },
            preview.build(),
            None,
        ))
}
