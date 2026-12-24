use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_command_bar_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = r#"let items = vec![
    CommandItem { id: "new".into(), label: "New".into(), icon: "plus", primary: true },
    CommandItem { id: "save".into(), label: "Save".into(), icon: "save", primary: false },
    CommandItem { id: "share".into(), label: "Share".into(), icon: "share", primary: false },
    CommandItem { id: "refresh".into(), label: "Refresh".into(), icon: "refresh", primary: false },
];
command_bar(t, "cmd", &items, true, on_action)"#
        .to_string();

    let typical_code = r#"popover_anchor(
    &self.popups.anchors,
    "cmd-overflow",
    command_bar(t, "toolbar", &items, true, cx.listener(|this, id: &String, win, cx| {
        if id == "__more__" {
            this.toggle_overflow_menu(win, cx);
        } else {
            this.execute_command(id, cx);
        }
    })),
)"#;

    let items = vec![
        CommandItem {
            id: "new".into(),
            label: "New".into(),
            icon: "plus",
            primary: true,
        },
        CommandItem {
            id: "save".into(),
            label: "Save".into(),
            icon: "save",
            primary: false,
        },
        CommandItem {
            id: "share".into(),
            label: "Share".into(),
            icon: "share",
            primary: false,
        },
        CommandItem {
            id: "refresh".into(),
            label: "Refresh".into(),
            icon: "refresh",
            primary: false,
        },
    ];

    let preview = popover_anchor(
        &app.popups.anchors,
        ActivePopover::CmdOverflow.anchor_key(),
        command_bar(
            t,
            "demo-cmd",
            &items,
            true,
            cx.listener(|this, id: &String, win, cx| {
                if id == "__more__" {
                    this.toggle_popover(ActivePopover::CmdOverflow, win, cx);
                } else {
                    this.push_toast(
                        InfoBarSeverity::Info,
                        "CommandBar",
                        format!("Executed action: {id}"),
                        cx,
                    );
                }
            }),
        ),
    );

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "NAVIGATION",
            "CommandBar",
            "Horizontal Fluent toolbar strip with primary action highlight and floating overflow menu.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "nav-command-bar",
                title: "command_bar",
                qt_equiv: "CommandBar / CommandBarView",
                summary: "Compact toolbar uniting primary commands, secondary icons, and an ellipsis overflow trigger.",
                props: &[
                    PropDoc::new("items", "&[CommandItem]", "—", "Toolbar actions with icon & primary accent flag."),
                    PropDoc::new("show_overflow", "bool", "true", "Appends the trailing `...` button emitting `__more__`."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_card", t.bg_card, "Toolbar backdrop"),
                    StyleTokenDoc::color("t.accent", t.accent, "Primary command highlight"),
                ],
                style_notes: &["Click the trailing `...` button to open the anchored overflow menu."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
