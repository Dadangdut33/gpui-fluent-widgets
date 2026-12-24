use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_file_picker_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// 1. File Picker
file_picker_row(t, "pick-file", "{}", "Choose File...", on_pick_file);

// 2. Folder Picker
folder_picker_row(t, "pick-folder", "{}", "Choose Folder...", on_pick_folder);"#,
        app.file_path.replace('\\', "\\\\"),
        app.folder_path.replace('\\', "\\\\")
    );

    let typical_code = r#"// Launch the native platform file or folder chooser dialog via GPUI prompt_for_paths:
let rx = cx.prompt_for_paths(PathPromptOptions {
    files: true,
    directories: false,
    multiple: false,
    prompt: Some("Select a file".into()),
});
cx.spawn(async move |this, cx| {
    if let Ok(Ok(Some(paths))) = rx.await && let Some(p) = paths.first() {
        let _ = this.update(cx, |app, cx| {
            app.file_path = p.display().to_string();
            cx.notify();
        });
    }
}).detach();"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "File Picker",
            "Opens the native platform file browser dialog",
            file_picker_row(
                t,
                "fp-file",
                &app.file_path,
                "Choose File...",
                cx.listener(|this, _, _, cx| {
                    this.pick_native_file(cx);
                }),
            ),
        ))
        .child(variant_section(
            t,
            "Folder Picker",
            "Opens the native platform directory chooser dialog",
            folder_picker_row(
                t,
                "fp-folder",
                &app.folder_path,
                "Choose Folder...",
                cx.listener(|this, _, _, cx| {
                    this.pick_native_folder(cx);
                }),
            ),
        ));

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "INPUTS",
            "File & Folder Pickers",
            "Dedicated FilePicker and FolderPicker rows wired to GPUI's native file & directory chooser dialogs (`cx.prompt_for_paths`).",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-file-picker",
                title: "file_picker_row / folder_picker_row",
                qt_equiv: "FilePicker / FolderPicker",
                summary: "Separate File and Folder picker controls that open your platform's native Explorer / Finder dialog.",
                props: &[
                    PropDoc::new("path", "&str", "—", "Current path rendered inside the read-only Fluent display box."),
                    PropDoc::new("button_label", "&str", "—", "Action button caption triggering the native dialog."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Path readout fill"),
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Browse trigger button"),
                ],
                style_notes: &["Set `files: true, directories: false` for files, or `files: false, directories: true` for folders."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
