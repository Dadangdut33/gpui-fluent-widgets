use super::demo_box;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 7. Space page
pub(crate) fn render_space_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"// Vertical spacing
div()
    .flex().flex_col()
    .child(first_block)
    .child(space_h(SpacingSize::{:?}))
    .child(second_block);

// Horizontal spacing
div()
    .flex().items_center()
    .child(left_block)
    .child(space_w(SpacingSize::{:?}))
    .child(right_block);"#,
        app.space_h_size, app.space_w_size
    );

    let typical_code = r#"div()
    .flex().flex_col()
    .child(section_header)
    .child(space_h(SpacingSize::Md))
    .child(section_body)"#;

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .flex_col()
                .child(demo_box(t, "Top block"))
                .child(space_h(app.space_h_size).bg(rgba_with_alpha(t.warning, 0.25)))
                .child(demo_box(t, "Bottom block (separated by Space h)")),
        )
        .child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .child(demo_box(t, "Left"))
                .child(
                    space_w(app.space_w_size)
                        .h(px(28.0))
                        .bg(rgba_with_alpha(t.warning, 0.25)),
                )
                .child(demo_box(t, "Right (separated by Space w)")),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "h (vertical)",
            Some(format!("{:?}", app.space_h_size).into()),
            param_segment(
                t,
                "sp-h",
                &[
                    ("xs", "XS"),
                    ("sm", "SM"),
                    ("md", "MD"),
                    ("lg", "LG"),
                    ("xl", "XL"),
                ],
                match app.space_h_size {
                    SpacingSize::Xs => "xs",
                    SpacingSize::Sm => "sm",
                    SpacingSize::Lg => "lg",
                    SpacingSize::Xl => "xl",
                    _ => "md",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.space_h_size = match v.as_str() {
                        "xs" => SpacingSize::Xs,
                        "sm" => SpacingSize::Sm,
                        "lg" => SpacingSize::Lg,
                        "xl" => SpacingSize::Xl,
                        _ => SpacingSize::Md,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "w (horizontal)",
            Some(format!("{:?}", app.space_w_size).into()),
            param_segment(
                t,
                "sp-w",
                &[
                    ("xs", "XS"),
                    ("sm", "SM"),
                    ("md", "MD"),
                    ("lg", "LG"),
                    ("xl", "XL"),
                ],
                match app.space_w_size {
                    SpacingSize::Xs => "xs",
                    SpacingSize::Sm => "sm",
                    SpacingSize::Lg => "lg",
                    SpacingSize::Xl => "xl",
                    _ => "md",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.space_w_size = match v.as_str() {
                        "xs" => SpacingSize::Xs,
                        "sm" => SpacingSize::Sm,
                        "lg" => SpacingSize::Lg,
                        "xl" => SpacingSize::Xl,
                        _ => SpacingSize::Md,
                    };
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
            "Space",
            "Explicit horizontal or vertical spacing helper backed by `SpacingSize` tokens.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-space",
                title: "Space / space_w() / space_h()",
                qt_equiv: "FluentSpace",
                summary: "Injects exact non-shrinking blank spacing between sibling elements.",
                props: &[
                    PropDoc::new("w", "SpacingSize", "None", "Horizontal width spacing."),
                    PropDoc::new("h", "SpacingSize", "None", "Vertical height spacing."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.warning", t.warning, "Spacer visualization tint in demo")],
                style_notes: &["Highlighted in amber in the preview so you can clearly observe the exact spacer dimensions."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
