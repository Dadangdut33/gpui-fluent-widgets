use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
    variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_text_input_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// Resizable multiline FluentTextInput (drag bottom grip)
let notes = cx.new(|cx| {{
    FluentTextInput::new_multiline_resizable(
        "Line 1\nLine 2", "Write notes...",
        92.0, 60.0, 260.0, false, cx
    )
    .with_resizable({})
    .with_theme(t)
}});"#,
        app.notes_resizable
    );

    let typical_code = r#"let search = cx.new(|cx| {
    FluentTextInput::new("", "Search...", false, cx)
        .with_bare(true)
        .with_theme(t)
});
cx.subscribe(&search, |this, _, ev: &TextInputEvent, cx| {
    if let TextInputEvent::Submit(query) = ev {
        this.run_search(query, cx);
    }
});"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Search Line Edit",
            "Leading search icon with one-click clear action",
            div().w(px(360.0)).max_w_full().child(search_line_edit(
                t,
                "ti-srch",
                !app.search_input.read(cx).value().is_empty(),
                app.search_input.clone(),
                cx.listener(|this, _, _, cx| {
                    this.search_input.update(cx, |i, cx| i.set_value("", cx));
                    cx.notify();
                }),
            )),
        ))
        .child(variant_section(
            t,
            "Password Line Edit",
            "Masked bullets with inline eye reveal toggle",
            div().w(px(360.0)).max_w_full().child(password_line_edit(
                t,
                "ti-pwd",
                app.password_revealed,
                app.password_input.clone(),
                cx.listener(|this, _, _, cx| {
                    this.password_revealed = !this.password_revealed;
                    let masked = !this.password_revealed;
                    this.password_input
                        .update(cx, |i, cx| i.set_masked(masked, cx));
                    cx.notify();
                }),
            )),
        ))
        .child(variant_section(
            t,
            "Multiline Resizable Textarea",
            if app.notes_resizable {
                "Drag the bottom grip to resize vertically"
            } else {
                "Resize grip disabled"
            },
            div()
                .w(px(420.0))
                .max_w_full()
                .child(app.notes_input.clone()),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "resizable",
            param_switch(
                t,
                "ti-res",
                app.notes_resizable,
                cx.listener(|this, _, _, cx| {
                    this.notes_resizable = !this.notes_resizable;
                    let r = this.notes_resizable;
                    this.notes_input.update(cx, |i, cx| i.set_resizable(r, cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "reveal_password",
            param_switch(
                t,
                "ti-rev",
                app.password_revealed,
                cx.listener(|this, _, _, cx| {
                    this.password_revealed = !this.password_revealed;
                    let masked = !this.password_revealed;
                    this.password_input
                        .update(cx, |i, cx| i.set_masked(masked, cx));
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
            "TextInput",
            "Native GPUI shaped text input supporting Search, Password reveal, Undo/Redo, clipboard, and optional drag-to-resize multiline textareas.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-text-input",
                title: "FluentTextInput",
                qt_equiv: "LineEdit / SearchLineEdit / PasswordLineEdit / PlainTextEdit",
                summary: "Full pixel-accurate caret, click/drag/double-click/triple-click selection, Ctrl+Z/Y, and resizable grip.",
                props: &[
                    PropDoc::new("masked", "bool", "false", "Masks characters with bullets for passwords."),
                    PropDoc::new("resizable", "bool", "false", "Adds an interactive bottom resize grip on multiline textareas."),
                    PropDoc::new("bare", "bool", "false", "Omits outer border when embedded inside composite inputs."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Input surface"),
                    StyleTokenDoc::color("t.accent", t.accent, "Focused outline & selection tint"),
                ],
                style_notes: &["Hook `handle_textbox_resize_move` and `end_textbox_resize` in your root window for smooth textarea resizing."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
