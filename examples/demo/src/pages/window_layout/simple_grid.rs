use super::demo_box;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_slider,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 8. SimpleGrid page
pub(crate) fn render_simple_grid_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"SimpleGrid::new()
    .cols({})
    .spacing({:.1})
    .vertical_spacing({:.1})
    .children(items)
    .build(viewport_width)"#,
        app.simple_grid_cols, app.simple_grid_spacing, app.simple_grid_vspacing
    );

    let typical_code = r#"SimpleGrid::new()
    .cols_responsive(ResponsiveValue::new(1).sm(2).md(3).lg(4))
    .spacing(12.0)
    .children(dashboard_cards)
    .build(f32::from(window.bounds().size.width))"#;

    let cells: Vec<AnyElement> = (1..=6)
        .map(|n| demo_box(t, &format!("Cell {n}")).into_any_element())
        .collect();

    let preview = SimpleGrid::new()
        .cols(app.simple_grid_cols)
        .spacing(app.simple_grid_spacing)
        .vertical_spacing(app.simple_grid_vspacing)
        .children(cells)
        .build(1024.0);

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "cols",
            Some(format!("{} cols", app.simple_grid_cols).into()),
            param_segment(
                t,
                "sg-cols",
                &[("2", "2"), ("3", "3"), ("4", "4"), ("6", "6")],
                &app.simple_grid_cols.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.simple_grid_cols = v.parse().unwrap_or(3);
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "spacing",
            param_slider(
                t,
                "sg-sp",
                app.simple_grid_spacing,
                0.0,
                28.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.simple_grid_spacing = *v;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "v_spacing",
            param_slider(
                t,
                "sg-vsp",
                app.simple_grid_vspacing,
                0.0,
                28.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.simple_grid_vspacing = *v;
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
            "SimpleGrid",
            "Equal-width multi-column grid with independent horizontal and vertical spacing.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-simple-grid",
                title: "SimpleGrid",
                qt_equiv: "FluentSimpleGrid",
                summary: "Automatically splits children into equal-width rows and pads trailing slots to keep exact alignment.",
                props: &[
                    PropDoc::new("cols", "usize", "3", "Number of equal-width columns per row."),
                    PropDoc::new("spacing", "f32", "12.0", "Horizontal column gap in pixels."),
                    PropDoc::new("vertical_spacing", "f32", "12.0", "Vertical row gap in pixels."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.accent", t.accent, "Demo cell accent")],
                style_notes: &["Pass `ResponsiveValue` breakpoints to adapt columns automatically as the window resizes."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
