use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_message_box_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = r#"if self.dialog_open {
    root = root.child(mask_dialog_overlay(
        t,
        message_box(
            t,
            "Confirm Action",
            "Underlying controls are fully blocked until you respond.",
            "Confirm",
            "Cancel",
            on_yes,
            on_cancel,
        ),
    ));
}"#
    .to_string();

    let typical_code = r#"// Custom form modal using message_box_base inside mask_dialog_overlay:
mask_dialog_overlay(
    t,
    message_box_base(
        t,
        "Rename Workspace",
        form_body,
        vec![
            push_button(t, "cancel", "Cancel", ButtonVariant::Standard, on_cancel).into_any_element(),
            push_button(t, "ok", "Rename", ButtonVariant::Primary, on_confirm).into_any_element(),
        ],
    ),
)"#;

    let preview = group_layout()
        .gap(SpacingSize::Sm)
        .child(push_button(
            t,
            "mb-open-confirm",
            "Open MessageBox",
            ButtonVariant::Primary,
            cx.listener(|this, _, _, cx| {
                this.msg_dialog_open = true;
                cx.notify();
            }),
        ))
        .child(push_button(
            t,
            "mb-open-folder",
            "Open FolderListDialog",
            ButtonVariant::Standard,
            cx.listener(|this, _, _, cx| {
                this.folder_dialog_open = true;
                cx.notify();
            }),
        ))
        .build();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "OVERLAYS",
            "MessageBox",
            "Blocking modal dialogs protected by `.occlude()` so clicks never bleed through to background controls.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "ov-message-box",
                title: "mask_dialog_overlay + message_box",
                qt_equiv: "MessageBox / MaskDialogBase",
                summary: "Centered Fluent dialog with dim scrim and full pointer occlusion.",
                props: &[
                    PropDoc::new("title / content", "SharedString", "—", "Header title and body text."),
                    PropDoc::new("yes_label / cancel_label", "SharedString", "—", "Primary and secondary footer actions."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_card", t.bg_card, "Dialog body fill"),
                    StyleTokenDoc::color("t.bg_window", t.bg_window, "Dialog footer strip"),
                ],
                style_notes: &["Use `message_box_base` to render custom forms or `navigation_dialog` for tabbed modal flows."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
