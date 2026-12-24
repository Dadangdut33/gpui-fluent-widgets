use super::demo_box;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_slider, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 9. 12-Column Grid page
pub(crate) fn render_grid_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"Grid::new()
    .columns(12)
    .gutter({:.1})
    .grow({})
    .justify(GridJustify::{:?})
    .align(GridAlign::{:?})
    .col(GridCol::new(cell_1).span_cols({}))
    .col(GridCol::new(cell_2).span_cols(4))
    .col(GridCol::new(cell_3).span_cols(4).offset({}))
    .build(viewport_width)"#,
        app.grid_gutter,
        app.grid_grow,
        app.grid_justify,
        app.grid_align,
        app.grid_col1_span,
        app.grid_col4_offset
    );

    let typical_code = r#"Grid::new()
    .columns(12)
    .gutter(12.0)
    .col(GridCol::new(sidebar_widget).span_cols(4))
    .col(GridCol::new(main_content).span_cols(8))
    .build(viewport_width)"#;

    let preview = Grid::new()
        .columns(12)
        .gutter(app.grid_gutter)
        .grow(app.grid_grow)
        .justify(app.grid_justify)
        .align(app.grid_align)
        .col(
            GridCol::new(demo_box(t, &format!("span={}", app.grid_col1_span)))
                .span_cols(app.grid_col1_span),
        )
        .col(GridCol::new(demo_box(t, "span=4").py(px(18.0))).span_cols(4))
        .col(
            GridCol::new(demo_box(
                t,
                &format!("span=4 offset={}", app.grid_col4_offset),
            ))
            .span_cols(4)
            .offset(app.grid_col4_offset),
        )
        .col(GridCol::new(demo_box(t, "span=4")).span_cols(4))
        .build(1024.0);

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "col 1 span",
            Some(format!("{} / 12", app.grid_col1_span).into()),
            param_segment(
                t,
                "g-sp1",
                &[("3", "3"), ("4", "4"), ("6", "6"), ("8", "8")],
                &app.grid_col1_span.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.grid_col1_span = v.parse().unwrap_or(4);
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "col 3 offset",
            Some(format!("+{}", app.grid_col4_offset).into()),
            param_segment(
                t,
                "g-off",
                &[("0", "0"), ("2", "2"), ("4", "4")],
                &app.grid_col4_offset.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.grid_col4_offset = v.parse().unwrap_or(0);
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "grow",
            param_switch(
                t,
                "g-grow",
                app.grid_grow,
                cx.listener(|this, _, _, cx| {
                    this.grid_grow = !this.grid_grow;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "gutter",
            param_slider(
                t,
                "g-gut",
                app.grid_gutter,
                0.0,
                24.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.grid_gutter = *v;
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
            "Grid",
            "12-column flexbox grid supporting span, offset, auto, grow, justify, and align.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-grid",
                title: "Grid & GridCol",
                qt_equiv: "FluentGrid",
                summary: "Fractional column system with exact gutter math and wrapping rows.",
                props: &[
                    PropDoc::new("columns", "u16", "12", "Total column divisions per row."),
                    PropDoc::new("gutter", "f32", "12.0", "Gap between columns and rows."),
                    PropDoc::new("grow", "bool", "false", "Allows incomplete trailing rows to grow into remaining width."),
                    PropDoc::new("GridCol::span_cols / offset", "u16", "—", "Column span and leading offset count."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.accent", t.accent, "Column preview cards")],
                style_notes: &["Supports `GridSpan::Auto` and `GridSpan::Content` alongside fixed integer spans."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
