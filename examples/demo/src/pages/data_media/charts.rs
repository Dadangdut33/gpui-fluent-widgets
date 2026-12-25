use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_slider,
    variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 10. CHARTS PAGE
// ===========================================================================
pub(crate) fn render_charts_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let sc = app.chart_scale;
    let pt = |label: &str, value: f32, color: Option<Rgba>| ChartPoint {
        label: label.into(),
        value,
        color,
    };
    let bar_pts = vec![
        pt("Mon", 42.0 * sc, None),
        pt("Tue", 68.0 * sc, None),
        pt("Wed", 55.0 * sc, None),
        pt("Thu", 89.0 * sc, None),
        pt("Fri", 74.0 * sc, None),
    ];
    let line_vals: Vec<f32> = bar_pts.iter().map(|p| p.value).collect();
    let donut_pts = vec![
        pt("DirectX 11", 52.0, Some(t.accent)),
        pt("Metal", 28.0, Some(t.success)),
        pt("Vulkan", 20.0, Some(t.warning)),
    ];
    let code = format!(
        r#"// 1. Bar & Line Charts (height: {:.0}px, scale: {:.2}x)
bar_chart(t, "Weekly Throughput", &points, {:.0});
line_chart(t, "Trend Curve", values, {:.0});

// 2. Radial Gauge & Donut Charts
gauge_chart(t, "GPU Frame Budget", {:.2}, "{:.0}%", 124.0);
donut_chart(t, "Engine Share", &slices, 124.0);"#,
        app.chart_height,
        sc,
        app.chart_height,
        app.chart_height,
        (0.68 * sc).clamp(0.05, 1.0),
        (68.0 * sc).min(100.0)
    );

    let typical_code = r#"let points = vec![
    ChartPoint { label: "Q1".into(), value: 48.0, color: None },
    ChartPoint { label: "Q2".into(), value: 72.0, color: None },
    ChartPoint { label: "Q3".into(), value: 65.0, color: None },
    ChartPoint { label: "Q4".into(), value: 94.0, color: None },
];
bar_chart(t, "Quarterly Revenue", &points, 160.0)"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Cartesian Charts (Bar & Line)",
            "Canvas-rendered categorical bar and smooth polyline series",
            SimpleGrid::new()
                .cols(2)
                .spacing(12.0)
                .child(bar_chart(
                    t,
                    "Weekly Throughput",
                    &bar_pts,
                    app.chart_height,
                ))
                .child(line_chart(t, "Trend Curve", line_vals, app.chart_height))
                .build(1024.0),
        ))
        .child(variant_section(
            t,
            "Radial Charts (Gauge & Donut)",
            "Proportional arc gauge and multi-slice breakdown",
            SimpleGrid::new()
                .cols(2)
                .spacing(12.0)
                .child(gauge_chart(
                    t,
                    "GPU Frame Budget",
                    (0.68 * sc).clamp(0.05, 1.0),
                    format!("{:.0}%", (68.0 * sc).min(100.0)),
                    124.0,
                ))
                .child(donut_chart(t, "Engine Share", &donut_pts, 124.0))
                .build(1024.0),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "data_scale",
            param_slider(
                t,
                "ch-sc",
                app.chart_scale,
                0.4,
                1.8,
                cx.listener(|this, v: &f32, _, cx| {
                    this.chart_scale = *v;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "height_px",
            param_slider(
                t,
                "ch-h",
                app.chart_height,
                110.0,
                220.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.chart_height = *v;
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
            "MEDIA & CHARTS",
            "Charts",
            "Native GPUI canvas-rendered Bar, Line, Gauge, and Donut charts.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "md-charts",
                title: "bar_chart / line_chart / gauge_chart / donut_chart",
                qt_equiv: "DataViz Charts",
                summary: "Zero external chart dependencies — crisp vector geometry painted directly via GPUI canvas.",
                props: &[
                    PropDoc::new("points", "&[ChartPoint]", "—", "Labeled numeric values with optional custom slice color."),
                    PropDoc::new("height_px", "f32", "150.0", "Plot area height."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Primary series color"),
                    StyleTokenDoc::color("t.success", t.success, "Secondary slice"),
                ],
                style_notes: &["Drag `data_scale` to watch all 4 charts rescale in real time."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
