use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_tab_bar_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"// Open tabs: {} • Active: "{}"
tab_bar(
    t, "editor-tabs", &self.tabs, "{}",
    on_select, on_close, Some(Box::new(on_add)),
)"#,
        app.tabs.len(),
        app.active_tab,
        app.active_tab
    );

    let typical_code = r#"let tabs = vec![
    TabItem { id: "t1".into(), title: "main.rs".into(), icon: Some("code"), closable: true },
    TabItem { id: "t2".into(), title: "lib.rs".into(), icon: Some("code"), closable: true },
];
tab_bar(t, "docs", &tabs, &self.active_tab, on_select, on_close, Some(Box::new(on_add)))"#;

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(tab_bar(
            t,
            "demo-tabs",
            &app.tabs,
            &app.active_tab,
            cx.listener(|this, id: &String, _, cx| {
                this.active_tab = id.clone();
                cx.notify();
            }),
            cx.listener(|this, id: &String, _, cx| {
                if this.tabs.len() > 1 {
                    this.tabs.retain(|tb| &tb.id != id);
                    if &this.active_tab == id
                        && let Some(first) = this.tabs.first()
                    {
                        this.active_tab = first.id.clone();
                    }
                    cx.notify();
                }
            }),
            Some(Box::new(cx.listener(|this, _, _, cx| {
                let n = this.next_tab_num;
                this.next_tab_num += 1;
                let id = format!("tab-{n}");
                this.tabs.push(TabItem {
                    id: id.clone(),
                    title: format!("Document {n}.rs"),
                    icon: Some("code"),
                    closable: true,
                });
                this.active_tab = id;
                cx.notify();
            }))),
        ))
        .child(
            div()
                .p(px(12.0))
                .rounded(px(6.0))
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .text_xs()
                .text_color(t.text_secondary)
                .child(format!("Active tab id: {}", app.active_tab)),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "NAVIGATION",
            "TabBar",
            "Closable browser/editor-style document tab strip with `+` add button.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "nav-tabbar",
                title: "tab_bar",
                qt_equiv: "TabBar / TabItem",
                summary: "Supports leading icons, per-tab close buttons, and adding new tabs live.",
                props: &[
                    PropDoc::new("tabs", "&[TabItem]", "—", "List of open tab descriptors."),
                    PropDoc::new(
                        "on_add",
                        "Option<ClickHandler>",
                        "None",
                        "Shows the trailing `+` button when supplied.",
                    ),
                ],
                style_tokens: &[StyleTokenDoc::color(
                    "t.bg_card",
                    t.bg_card,
                    "Active tab surface",
                )],
                style_notes: &["Try clicking `+` to open new tabs and `×` to close them."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
