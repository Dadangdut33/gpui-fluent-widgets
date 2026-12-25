use super::demo_box;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 6. Stack page
pub(crate) fn render_stack_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"stack()
    .align(LayoutAlign::{:?})
    .justify(LayoutJustify::{:?})
    .gap(SpacingSize::{:?})
    .child(item_1)
    .child(item_2)
    .child(item_3)
    .build()"#,
        app.stack_align, app.stack_justify, app.stack_gap
    );

    let typical_code = r#"// Vertical settings form column:
stack()
    .gap(SpacingSize::Md)
    .child(username_field)
    .child(email_field)
    .child(submit_button)
    .build()"#;

    let preview = stack()
        .align(app.stack_align)
        .justify(app.stack_justify)
        .gap(app.stack_gap)
        .child(demo_box(t, "1"))
        .child(demo_box(t, "2"))
        .child(demo_box(t, "3"))
        .build()
        .h(px(195.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle);

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "align",
            Some(format!("{:?}", app.stack_align).into()),
            param_segment(
                t,
                "stk-aln",
                &[
                    ("str", "Stretch"),
                    ("start", "Start"),
                    ("ctr", "Center"),
                    ("end", "End"),
                ],
                match app.stack_align {
                    LayoutAlign::Start => "start",
                    LayoutAlign::Center => "ctr",
                    LayoutAlign::End => "end",
                    _ => "str",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.stack_align = match v.as_str() {
                        "start" => LayoutAlign::Start,
                        "ctr" => LayoutAlign::Center,
                        "end" => LayoutAlign::End,
                        _ => LayoutAlign::Stretch,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "justify",
            Some(format!("{:?}", app.stack_justify).into()),
            param_segment(
                t,
                "stk-just",
                &[
                    ("start", "Start"),
                    ("ctr", "Center"),
                    ("btw", "Between"),
                    ("end", "End"),
                ],
                match app.stack_justify {
                    LayoutJustify::Center => "ctr",
                    LayoutJustify::SpaceBetween => "btw",
                    LayoutJustify::End => "end",
                    _ => "start",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.stack_justify = match v.as_str() {
                        "ctr" => LayoutJustify::Center,
                        "btw" => LayoutJustify::SpaceBetween,
                        "end" => LayoutJustify::End,
                        _ => LayoutJustify::Start,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "gap",
            Some(format!("{:?}", app.stack_gap).into()),
            param_segment(
                t,
                "stk-gap",
                &[
                    ("xs", "XS"),
                    ("sm", "SM"),
                    ("md", "MD"),
                    ("lg", "LG"),
                    ("xl", "XL"),
                ],
                match app.stack_gap {
                    SpacingSize::Xs => "xs",
                    SpacingSize::Sm => "sm",
                    SpacingSize::Lg => "lg",
                    SpacingSize::Xl => "xl",
                    _ => "md",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.stack_gap = match v.as_str() {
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
            "Stack",
            "Vertical flexbox column with consistent spacing and alignment controls.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-stack",
                title: "Stack / stack()",
                qt_equiv: "FluentStack",
                summary: "Stacks child elements vertically with theme spacing.",
                props: &[
                    PropDoc::new("gap", "SpacingSize", "Md", "Vertical gap between children."),
                    PropDoc::new("align", "LayoutAlign", "Stretch", "Horizontal alignment across the stack."),
                    PropDoc::new("justify", "LayoutJustify", "Start", "Vertical distribution when container has fixed height."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.bg_card", t.bg_card, "Surface backdrop")],
                style_notes: &["Defaults to `LayoutAlign::Stretch` so child form controls span the full width automatically."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
