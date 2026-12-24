use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 12. SETTING CARDS PAGE
// ===========================================================================
pub(crate) fn render_setting_cards_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// Watched folders ({} configured, expanded: {})
folder_list_setting_card(
    t, "watched", "folder", "Watched Folders",
    "Click 'Add folder' to open the native folder chooser",
    {}, &self.folders, on_toggle, on_add_folder, on_remove_folder,
)"#,
        app.folders.len(),
        app.folder_card_open,
        app.folder_card_open
    );

    let typical_code = r#"stack()
    .gap(SpacingSize::Sm)
    .child(setting_card(t, "sliders", "Hardware Acceleration", "Enable GPU compositing", switch_control))
    .child(folder_list_setting_card(
        t, "folders", "folder", "Watched Directories", "Auto-indexed folders",
        self.expanded, &self.folders, on_toggle, on_add, on_remove,
    ))
    .build()"#;

    let preview = stack()
        .gap(SpacingSize::Sm)
        .child(setting_card(
            t,
            "sliders",
            "Hardware Acceleration",
            format!(
                "Use GPU compositing for smooth animations matched to your display ({})",
                t.motion.max_fps.label()
            ),
            switch_button(
                t,
                "sc-hw",
                app.switch_on,
                "",
                "",
                IndicatorPosition::Left,
                cx.listener(|this, _, _, cx| {
                    this.switch_on = !this.switch_on;
                    cx.notify();
                }),
            ),
        ))
        .child(folder_list_setting_card(
            t,
            "demo-flsc",
            "folder",
            "Watched Folders",
            "Click 'Add folder' to open your platform folder browser dialog",
            app.folder_card_open,
            &app.folders,
            cx.listener(|this, _, _, cx| {
                this.folder_card_open = !this.folder_card_open;
                cx.notify();
            }),
            cx.listener(|this, _, _, cx| {
                this.add_watched_folder_native(cx);
            }),
            cx.listener(|this, idx: &usize, _, cx| {
                if *idx < this.folders.len() {
                    this.folders.remove(*idx);
                    cx.notify();
                }
            }),
        ))
        .build();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "SETTINGS",
            "SettingCards",
            "Windows 11 Settings-style rows, expandable setting cards, and native Watched Folder list cards.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "st-settings",
                title: "setting_card & folder_list_setting_card",
                qt_equiv: "SettingCard / ExpandSettingCard / FolderListSettingCard",
                summary: "Clean icon + title + description + trailing control rows matching Windows 11 Settings.",
                props: &[
                    PropDoc::new("folders", "&[String]", "—", "List of watched folder paths."),
                    PropDoc::new("expanded", "bool", "true", "Expands or collapses the folder list drawer."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.bg_card", t.bg_card, "Card surface")],
                style_notes: &["Clicking `Add folder` invokes `cx.prompt_for_paths` with `directories: true`."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
