use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
    variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_segmented_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"segmented_widget(
    t, "seg",
    &[("all", "All", Some("grid")), ("active", "Active", Some("zap")), ("archived", "Archived", Some("folder"))],
    "{}",
    on_select,
);

segmented_tool_widget(t, "segt", &[("list", "list"), ("grid", "grid"), ("code", "code")], "{}", {}, on_tool);"#,
        app.seg_id, app.seg_tool_id, app.seg_tool_pill
    );

    let typical_code = r#"segmented_widget(
    t,
    "view-pivot",
    &[("overview", "Overview", None), ("files", "Files", None), ("activity", "Activity", None)],
    &self.active_section,
    cx.listener(|this, id: &String, _, cx| { this.active_section = id.clone(); cx.notify(); }),
)"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "SegmentedWidget",
            "Labeled tabs with optional leading icons and accent underline",
            segmented_widget(
                t,
                "demo-seg",
                &[
                    ("all", "All", Some("grid")),
                    ("active", "Active", Some("zap")),
                    ("archived", "Archived", Some("folder")),
                ],
                &app.seg_id,
                cx.listener(|this, id: &String, _, cx| {
                    this.seg_id = id.clone();
                    cx.notify();
                }),
            ),
        ))
        .child(variant_section(
            t,
            "SegmentedToolWidget",
            "Compact icon-only toolbar switcher with optional pill shape",
            segmented_tool_widget(
                t,
                "demo-segt",
                &[("list", "list"), ("grid", "grid"), ("code", "code")],
                &app.seg_tool_id,
                app.seg_tool_pill,
                cx.listener(|this, id: &String, _, cx| {
                    this.seg_tool_id = id.clone();
                    cx.notify();
                }),
            ),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "tool pill",
            param_switch(
                t,
                "seg-pill",
                app.seg_tool_pill,
                cx.listener(|this, _, _, cx| {
                    this.seg_tool_pill = !this.seg_tool_pill;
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
            "SegmentedWidget",
            "Animated Fluent pivot / segmented control with icon-only tool variant.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "nav-segmented",
                title: "segmented_widget & segmented_tool_widget",
                qt_equiv: "SegmentedWidget / Pivot / SegmentedToolWidget",
                summary: "Switches mutually exclusive views with animated bottom accent indicator.",
                props: &[
                    PropDoc::new(
                        "items",
                        "&[(&str, &str, Option<&str>)]",
                        "—",
                        "Tuple of `(id, label, optional_icon)`.",
                    ),
                    PropDoc::new(
                        "pill",
                        "bool",
                        "false",
                        "Renders full rounded pill segments on tool variant.",
                    ),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Active indicator bar"),
                    StyleTokenDoc::motion("t.motion", "Indicator entrance transition"),
                ],
                style_notes: &[
                    "Pair directly with `animated_stacked_widget` for animated tab panels.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
