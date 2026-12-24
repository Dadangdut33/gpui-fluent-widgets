use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_round_menu_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"let actions = vec![
    MenuAction::item("copy", "Copy").with_icon("copy").with_shortcut("Ctrl+C"),
    MenuAction::item("wrap", "Word wrap").checkable({}, MenuIndicatorType::Check),
    MenuAction::item("compact", "Compact").checkable({}, MenuIndicatorType::Radio),
    MenuAction::item("export", "Export").with_icon("export").with_children(vec![
        MenuAction::item("exp-csv", "Export CSV"),
        MenuAction::item("exp-json", "Export JSON"),
    ]),
];

round_menu_with_submenus(t, "rm", &actions, open_submenu.as_deref(), on_select)"#,
        app.menu_wrap_checked,
        app.menu_radio_choice == "compact"
    );

    let typical_code = r#"popover_anchor(
    &self.popups.anchors,
    "ctx-menu",
    dropdown_push_button(t, "actions", "Actions", false, cx.listener(|this, _, win, cx| {
        this.toggle_menu(win, cx);
    })),
);"#;

    let preview = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::RoundMenu.anchor_key(),
            dropdown_push_button(
                t,
                "rm-demo-trig",
                "Open RoundMenu",
                false,
                cx.listener(|this, _, win, cx| {
                    this.toggle_popover(ActivePopover::RoundMenu, win, cx);
                }),
            ),
        ))
        .child(badge(
            t.bg_control,
            t.text_secondary,
            format!(
                "wrap: {} • density: {}",
                app.menu_wrap_checked, app.menu_radio_choice
            ),
        ));

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "OVERLAYS",
            "RoundMenu",
            "Rounded Fluent context menu supporting icons, shortcuts, check/radio indicators, separators, and unified cascading submenus.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "ov-round-menu",
                title: "round_menu & round_menu_with_submenus",
                qt_equiv: "RoundMenu / CheckableMenu / SubMenuItemWidget",
                summary: "Opens inside a tightly auto-sized floating popup window whose shadow hugs the rounded card cleanly.",
                props: &[
                    PropDoc::new("actions", "&[MenuAction]", "—", "List of items, icons, shortcuts, indicators, and nested submenu children."),
                    PropDoc::new("open_submenu_id", "Option<&str>", "None", "Active submenu branch expanded beside the root menu."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Menu card surface"),
                    StyleTokenDoc::color("t.accent", t.accent, "Checkmark & radio indicator dot"),
                ],
                style_notes: &["Click `Export >` inside the menu to see the popup resize smoothly to host the submenu column."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
