use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_breadcrumb_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let crumbs = [
        "Workspace",
        "crates",
        "gpui-fluent-widgets",
        "src",
        "components",
    ];
    let code = format!(
        r#"breadcrumb_bar_elided(
    t, "crumbs", &items, {},
    on_select,
    on_overflow,
)"#,
        app.crumb_max_visible
    );

    let typical_code = r#"let trail = ["Home", "Projects", "FluentUI", "Components"];
breadcrumb_bar_elided(
    t, "nav-crumbs", &trail, 4,
    cx.listener(|this, idx: &usize, _, cx| { this.navigate_depth(*idx, cx); }),
    cx.listener(|this, _, _, cx| { this.expand_trail(cx); }),
)"#;

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(breadcrumb_bar_elided(
            t,
            "demo-crumbs",
            &crumbs,
            app.crumb_max_visible,
            cx.listener(|this, idx: &usize, _, cx| {
                let labels = [
                    "Workspace",
                    "crates",
                    "gpui-fluent-widgets",
                    "src",
                    "components",
                ];
                if let Some(lbl) = labels.get(*idx) {
                    this.crumb_active = (*lbl).to_string();
                    cx.notify();
                }
            }),
            cx.listener(|this, _, _, cx| {
                this.crumb_max_visible = 5;
                cx.notify();
            }),
        ))
        .child(badge(
            t.bg_control,
            t.text_secondary,
            format!("Clicked segment: {}", app.crumb_active),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "max_visible",
            Some(format!("{} items", app.crumb_max_visible).into()),
            param_segment(
                t,
                "bc-mv",
                &[("2", "2"), ("3", "3"), ("5", "All")],
                &app.crumb_max_visible.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.crumb_max_visible = v.parse().unwrap_or(4);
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
            "NAVIGATION",
            "BreadcrumbBar",
            "Hierarchical path navigation trail with automatic ellipsis collapse for deep paths.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "nav-breadcrumb",
                title: "breadcrumb_bar_elided",
                qt_equiv: "BreadcrumbBar",
                summary: "Displays clickable ancestor segments separated by Fluent chevrons.",
                props: &[
                    PropDoc::new("items", "&[&str]", "—", "Ordered path segment labels."),
                    PropDoc::new(
                        "max_visible",
                        "usize",
                        "4",
                        "Collapses middle entries into `...` when exceeded.",
                    ),
                ],
                style_tokens: &[StyleTokenDoc::color(
                    "t.text_primary",
                    t.text_primary,
                    "Active trailing segment",
                )],
                style_notes: &[
                    "Lower `max_visible` to `2` or `3` to see automatic middle collapsing.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
