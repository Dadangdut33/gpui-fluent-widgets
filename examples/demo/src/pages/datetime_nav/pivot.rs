use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_pivot_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let mut items = vec![
        PivotItem::new("code", "Rust Code"),
        PivotItem::new("params", "Parameters"),
        PivotItem::new("styling", "Styling & Tokens"),
        PivotItem::new("changelog", "Changelog").disabled(app.pivot_disable_last),
    ];
    if app.pivot_show_icons {
        items[0] = items[0].clone().with_icon("code");
        items[1] = items[1].clone().with_icon("sliders");
        items[2] = items[2].clone().with_icon("palette");
        items[3] = items[3].clone().with_icon("history");
    }
    if app.pivot_show_badges {
        items[0] = items[0].clone().with_badge("2");
        items[1] = items[1].clone().with_badge("6");
    }

    let code = format!(
        r#"let items = vec![
    PivotItem::new("code", "Rust Code"){}{},
    PivotItem::new("params", "Parameters"){}{},
    PivotItem::new("styling", "Styling & Tokens"){},
    PivotItem::new("changelog", "Changelog").disabled({}),
];

pivot_bar(t, "section-pivot", &items, "{}", on_select)"#,
        if app.pivot_show_icons {
            ".with_icon(\"code\")"
        } else {
            ""
        },
        if app.pivot_show_badges {
            ".with_badge(\"2\")"
        } else {
            ""
        },
        if app.pivot_show_icons {
            ".with_icon(\"sliders\")"
        } else {
            ""
        },
        if app.pivot_show_badges {
            ".with_badge(\"6\")"
        } else {
            ""
        },
        if app.pivot_show_icons {
            ".with_icon(\"palette\")"
        } else {
            ""
        },
        app.pivot_disable_last,
        app.pivot_active_id,
    );

    let typical_code = r#"let tabs = [
    PivotItem::new("overview", "Overview").with_icon("home"),
    PivotItem::new("metrics", "Metrics").with_icon("chart").with_badge("Live"),
    PivotItem::new("settings", "Settings").with_icon("settings"),
];

pivot_bar(
    t,
    "page-pivot",
    &tabs,
    &self.active_tab,
    cx.listener(|this, id: &String, _, cx| {
        this.active_tab = id.clone();
        cx.notify();
    }),
)"#;

    let panel_copy = match app.pivot_active_id.as_str() {
        "params" => {
            "Parameters panel — notice how the bottom accent underline glides smoothly and morphs its width to fit each tab using `t.motion.spring`."
        }
        "styling" => {
            "Styling & Tokens panel — this exact `pivot_bar` component powers the underlined `Rust Code | Parameters | Styling & Tokens` tabs across every page in this docs app."
        }
        "changelog" => {
            "Changelog panel — toggle `disable_last` in Properties to test disabled tab styling."
        }
        _ => {
            "Rust Code panel — click across tabs to watch the Fluent spring-animated bottom underline slide seamlessly between items."
        }
    };

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(pivot_bar(
            t,
            "demo-pivot-showcase",
            &items,
            &app.pivot_active_id,
            cx.listener(|this, id: &String, _, cx| {
                this.pivot_active_id = id.clone();
                cx.notify();
            }),
        ))
        .child(animated_stacked_widget(
            t,
            SharedString::from(format!("pivot-panel-{}", app.pivot_active_id)),
            StackedTransition::Opacity,
            div()
                .w_full()
                .p(px(14.0))
                .rounded(px(6.0))
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .text_xs()
                .text_color(t.text_secondary)
                .child(panel_copy),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "show_icons",
            param_switch(
                t,
                "pv-ic",
                app.pivot_show_icons,
                cx.listener(|this, _, _, cx| {
                    this.pivot_show_icons = !this.pivot_show_icons;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "show_badges",
            param_switch(
                t,
                "pv-bdg",
                app.pivot_show_badges,
                cx.listener(|this, _, _, cx| {
                    this.pivot_show_badges = !this.pivot_show_badges;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "disable_last",
            param_switch(
                t,
                "pv-dis",
                app.pivot_disable_last,
                cx.listener(|this, _, _, cx| {
                    this.pivot_disable_last = !this.pivot_disable_last;
                    if this.pivot_disable_last && this.pivot_active_id == "changelog" {
                        this.pivot_active_id = "code".into();
                    }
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
            "Pivot",
            "Underlined tabbed navigation bar with a spring-animated sliding accent indicator, optional icons, count badges, and disabled states.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "nav-pivot",
                title: "pivot_bar & PivotItem",
                qt_equiv: "Pivot / PivotItem",
                summary: "The underlined Fluent tab bar (also used for the doc tabs below!) with continuous spring-gliding X & width indicator animation.",
                props: &[
                    PropDoc::new("items", "&[PivotItem]", "—", "Tab descriptors supporting `.with_icon(...)`, `.with_badge(...)`, and `.disabled(bool)`."),
                    PropDoc::new("active_id", "&str", "—", "Currently selected tab id whose measured bounds drive the animated underline."),
                    PropDoc::new("with_bottom_border", "bool", "true", "Toggles the 1px divider baseline beneath the tab strip."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Sliding underline indicator & active icon"),
                    StyleTokenDoc::color("t.border_subtle", t.border_subtle, "Baseline horizontal divider"),
                    StyleTokenDoc::motion("t.motion", "Spring physics for indicator glide & width morph"),
                ],
                style_notes: &["Pair with `animated_stacked_widget` below the bar for synchronized underline glide + panel transition."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
