use super::demo_box;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 3. Center page
pub(crate) fn render_center_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"Center::new()
    .inline({})
    .h(px(120.0))
    .child(badge(t.accent, t.accent_text, "Centered content"))
    .build()"#,
        app.center_inline
    );

    let typical_code = r#"// Center an empty-state placeholder inside any card:
Center::new()
    .h(px(180.0))
    .child(
        stack()
            .align(LayoutAlign::Center)
            .gap(SpacingSize::Sm)
            .child(fluent_icon("inbox", 24.0, t.text_muted))
            .child("No items yet")
            .build(),
    )
    .build()"#;

    let box_el = Center::new()
        .inline(app.center_inline)
        .h(px(120.0))
        .child(demo_box(t, "Centered horizontally & vertically"))
        .build()
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_control)
        .px(px(16.0));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "inline",
            param_switch(
                t,
                "ctr-inline",
                app.center_inline,
                cx.listener(|this, _, _, cx| {
                    this.center_inline = !this.center_inline;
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
            "LAYOUT",
            "Center",
            "Centers any child element horizontally and vertically within its box.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-center",
                title: "Center / center()",
                qt_equiv: "FluentCenter",
                summary: "Block or inline centering flex container.",
                props: &[
                    PropDoc::new("inline", "bool", "false", "When true, sizes tightly to content instead of filling full width."),
                    PropDoc::new("w / h", "Pixels", "auto", "Optional explicit width or height."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.accent", t.accent, "Highlighted demo child")],
                style_notes: &["Chain any GPUI `Styled` modifier onto `.build()` (background, border, radius, padding)."],
                code,
                typical_code,
            },
            div().flex().items_start().child(box_el),
            Some(controls),
        ))
}
