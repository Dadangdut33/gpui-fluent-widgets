use super::demo_box;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 4. Flex page
pub(crate) fn render_flex_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"flex_layout()
    .direction(FlexDir::{:?})
    .wrap(LayoutWrap::{:?})
    .justify(LayoutJustify::{:?})
    .align(LayoutAlign::{:?})
    .gap(SpacingSize::{:?})
    .child(item_1)
    .child(item_2)
    .child(item_3)
    .build()"#,
        app.flex_dir, app.flex_wrap, app.flex_justify, app.flex_align, app.flex_gap
    );

    let typical_code = r#"flex_layout()
    .direction(FlexDir::Row)
    .wrap(LayoutWrap::Wrap)
    .justify(LayoutJustify::SpaceBetween)
    .align(LayoutAlign::Center)
    .gap(SpacingSize::Md)
    .child(header_title)
    .child(toolbar_actions)
    .build()"#;

    let preview = flex_layout()
        .direction(app.flex_dir)
        .wrap(app.flex_wrap)
        .justify(app.flex_justify)
        .align(app.flex_align)
        .gap(app.flex_gap)
        .child(demo_box(t, "Item 1"))
        .child(demo_box(t, "Tall Item 2").py(px(18.0)))
        .child(demo_box(t, "Item 3"))
        .build()
        .min_h(px(130.0))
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
            "direction",
            Some(format!("{:?}", app.flex_dir).into()),
            param_segment(
                t,
                "flx-dir",
                &[("row", "Row"), ("col", "Col"), ("rrev", "RowRev")],
                match app.flex_dir {
                    FlexDir::Column => "col",
                    FlexDir::RowReverse => "rrev",
                    _ => "row",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.flex_dir = match v.as_str() {
                        "col" => FlexDir::Column,
                        "rrev" => FlexDir::RowReverse,
                        _ => FlexDir::Row,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "justify",
            Some(format!("{:?}", app.flex_justify).into()),
            param_segment(
                t,
                "flx-just",
                &[
                    ("start", "Start"),
                    ("ctr", "Center"),
                    ("btw", "Between"),
                    ("end", "End"),
                ],
                match app.flex_justify {
                    LayoutJustify::Center => "ctr",
                    LayoutJustify::SpaceBetween => "btw",
                    LayoutJustify::End => "end",
                    _ => "start",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.flex_justify = match v.as_str() {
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
            "align",
            Some(format!("{:?}", app.flex_align).into()),
            param_segment(
                t,
                "flx-aln",
                &[
                    ("start", "Start"),
                    ("ctr", "Center"),
                    ("end", "End"),
                    ("str", "Stretch"),
                ],
                match app.flex_align {
                    LayoutAlign::Center => "ctr",
                    LayoutAlign::End => "end",
                    LayoutAlign::Stretch => "str",
                    _ => "start",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.flex_align = match v.as_str() {
                        "ctr" => LayoutAlign::Center,
                        "end" => LayoutAlign::End,
                        "str" => LayoutAlign::Stretch,
                        _ => LayoutAlign::Start,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "gap",
            Some(format!("{:?}", app.flex_gap).into()),
            param_segment(
                t,
                "flx-gap",
                &[
                    ("xs", "XS"),
                    ("sm", "SM"),
                    ("md", "MD"),
                    ("lg", "LG"),
                    ("xl", "XL"),
                ],
                match app.flex_gap {
                    SpacingSize::Xs => "xs",
                    SpacingSize::Sm => "sm",
                    SpacingSize::Lg => "lg",
                    SpacingSize::Xl => "xl",
                    _ => "md",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.flex_gap = match v.as_str() {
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
            "Flex",
            "Low-level flexbox primitive with full control over direction, wrap, justify, align, gap, row_gap, and column_gap.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-flex",
                title: "Flex / flex_layout()",
                qt_equiv: "FluentFlex",
                summary: "Declarative builder around CSS/Taffy flexbox properties.",
                props: &[
                    PropDoc::new("direction", "FlexDir", "Row", "Row, Column, RowReverse, or ColumnReverse."),
                    PropDoc::new("wrap", "LayoutWrap", "Wrap", "Wrap, NoWrap, or WrapReverse."),
                    PropDoc::new("justify", "LayoutJustify", "Start", "Main-axis distribution."),
                    PropDoc::new("align", "LayoutAlign", "Start", "Cross-axis alignment."),
                    PropDoc::new("gap / row_gap / column_gap", "SpacingSize", "Md (12px)", "Theme scale spacing (`Xs`..`Xl` or `Px(f32)`)."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.bg_card", t.bg_card, "Surface backdrop")],
                style_notes: &["Use `row_gap` and `column_gap` independently when wrapping rows need different vertical separation."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
