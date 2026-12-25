use super::demo_box;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 5. Group page
pub(crate) fn render_group_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"group_layout()
    .justify(LayoutJustify::{:?})
    .gap(SpacingSize::{:?})
    .grow({})
    .prevent_grow_overflow(true)
    .child(btn_1)
    .child(btn_2)
    .child(btn_3)
    .build()"#,
        app.group_justify, app.group_gap, app.group_grow
    );

    let typical_code = r#"// Dialog footer action strip:
group_layout()
    .justify(LayoutJustify::End)
    .gap(SpacingSize::Sm)
    .child(push_button(t, "cancel", "Cancel", ButtonVariant::Standard, on_cancel))
    .child(push_button(t, "save", "Save Changes", ButtonVariant::Primary, on_save))
    .build()"#;

    let preview = group_layout()
        .justify(app.group_justify)
        .gap(app.group_gap)
        .grow(app.group_grow)
        .child(demo_box(t, "First"))
        .child(demo_box(t, "Second"))
        .child(demo_box(t, "Third"))
        .build()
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
            "justify",
            Some(format!("{:?}", app.group_justify).into()),
            param_segment(
                t,
                "grp-just",
                &[
                    ("start", "Start"),
                    ("ctr", "Center"),
                    ("btw", "Between"),
                    ("end", "End"),
                ],
                match app.group_justify {
                    LayoutJustify::Center => "ctr",
                    LayoutJustify::SpaceBetween => "btw",
                    LayoutJustify::End => "end",
                    _ => "start",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.group_justify = match v.as_str() {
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
            Some(format!("{:?}", app.group_gap).into()),
            param_segment(
                t,
                "grp-gap",
                &[
                    ("xs", "XS"),
                    ("sm", "SM"),
                    ("md", "MD"),
                    ("lg", "LG"),
                    ("xl", "XL"),
                ],
                match app.group_gap {
                    SpacingSize::Xs => "xs",
                    SpacingSize::Sm => "sm",
                    SpacingSize::Lg => "lg",
                    SpacingSize::Xl => "xl",
                    _ => "md",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.group_gap = match v.as_str() {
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
        .child(param_row(
            t,
            "grow",
            param_switch(
                t,
                "grp-grow",
                app.group_grow,
                cx.listener(|this, _, _, cx| {
                    this.group_grow = !this.group_grow;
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
            "Group",
            "Compose horizontal rows of buttons, badges, or form actions with consistent gap and optional equal-width grow.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-group",
                title: "Group / group_layout()",
                qt_equiv: "FluentGroup",
                summary: "Horizontal flex row centering items vertically with optional equal-width distribution.",
                props: &[
                    PropDoc::new("gap", "SpacingSize", "Md", "Horizontal and wrap spacing between items."),
                    PropDoc::new("justify", "LayoutJustify", "Start", "Controls horizontal distribution."),
                    PropDoc::new("grow", "bool", "false", "Forces every child into equal `flex_1()` columns."),
                    PropDoc::new("prevent_grow_overflow", "bool", "true", "Applies `min_w(0)` + `overflow_hidden` to grown children."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.border_subtle", t.border_subtle, "Container framing")],
                style_notes: &["Ideal for dialog footers, action toolbars, and form button strips."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
