use super::ChartPoint;
use crate::common::color::rgba_with_alpha;
use crate::common::theme::FluentTheme;
use gpui::*;

/// Pure GPUI bar chart (`ChartWidget` bar variant — zero WebView required).
pub fn bar_chart(
    t: FluentTheme,
    title: impl Into<SharedString>,
    points: &[ChartPoint],
    height_px: f32,
) -> Div {
    let max_val = points
        .iter()
        .map(|p| p.value)
        .fold(0.0f32, f32::max)
        .max(1.0);
    let chart_h = height_px.max(80.0);
    let max_bar_h = (chart_h - 38.0).max(24.0);
    let mut bars = div()
        .w_full()
        .h(px(chart_h))
        .pt(px(4.0))
        .border_b_1()
        .border_color(t.border_subtle)
        .flex()
        .items_end()
        .gap(px(10.0));
    for p in points {
        let frac = (p.value / max_val).clamp(0.05, 1.0);
        let bar_h = (frac * max_bar_h).max(6.0);
        let col = p.color.unwrap_or(t.accent);
        bars = bars.child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .flex()
                .flex_col()
                .justify_end()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(t.text_muted)
                        .child(format!("{:.0}", p.value)),
                )
                .child(
                    div()
                        .w_full()
                        .max_w(px(40.0))
                        .h(px(bar_h))
                        .rounded_t(px(4.0))
                        .bg(col)
                        .hover(move |s| s.opacity(0.85)),
                )
                .child(
                    div()
                        .pb(px(4.0))
                        .text_size(px(10.5))
                        .text_color(t.text_secondary)
                        .truncate()
                        .child(p.label.clone()),
                ),
        );
    }
    div()
        .w_full()
        .p(px(14.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(t.text_muted)
                        .child(format!("Max: {:.0}", max_val)),
                ),
        )
        .child(bars)
}

/// Pure GPUI canvas line/area chart (`ChartWidget` line variant).
pub fn line_chart(
    t: FluentTheme,
    title: impl Into<SharedString>,
    values: Vec<f32>,
    height_px: f32,
) -> Div {
    let line_color = t.accent;
    let grid_color = t.border_subtle;
    let fill_color = rgba_with_alpha(t.accent, 0.18);
    let max_v = values.iter().copied().fold(0.0f32, f32::max).max(1.0);
    let min_v = values
        .iter()
        .copied()
        .fold(f32::INFINITY, f32::min)
        .min(0.0);
    let span_v = (max_v - min_v).max(1.0);

    div()
        .w_full()
        .p(px(14.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(t.text_muted)
                        .child(format!("Range: {:.1} – {:.1}", min_v, max_v)),
                ),
        )
        .child(
            canvas(
                move |_bounds, _w, _cx| {},
                move |bounds, _, window, _cx| {
                    let bx = f32::from(bounds.origin.x);
                    let by = f32::from(bounds.origin.y);
                    let bw = f32::from(bounds.size.width).max(1.0);
                    let bh = f32::from(bounds.size.height).max(1.0);
                    let pad_x = 8.0_f32;
                    let pad_y = 8.0_f32;
                    let plot_w = (bw - pad_x * 2.0).max(1.0);
                    let plot_h = (bh - pad_y * 2.0).max(1.0);

                    for g in 0..=3 {
                        let gy = by + pad_y + (g as f32 / 3.0) * plot_h;
                        window.paint_quad(fill(
                            Bounds::new(point(px(bx), px(gy)), size(px(bw), px(1.0))),
                            grid_color,
                        ));
                    }
                    if values.len() < 2 {
                        return;
                    }
                    let n = values.len();
                    let col_w = plot_w / (n - 1) as f32;
                    let pts: Vec<Point<Pixels>> = values
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            let x = bx + pad_x + i as f32 * col_w;
                            let norm = ((v - min_v) / span_v).clamp(0.0, 1.0);
                            let y = by + pad_y + (1.0 - norm) * plot_h;
                            point(px(x), px(y))
                        })
                        .collect();

                    // Filled area polygon beneath the line
                    let mut area = PathBuilder::fill();
                    let base_y = px(by + pad_y + plot_h);
                    area.move_to(point(pts[0].x, base_y));
                    for pt in &pts {
                        area.line_to(*pt);
                    }
                    area.line_to(point(pts[pts.len() - 1].x, base_y));
                    area.close();
                    if let Ok(path) = area.build() {
                        window.paint_path(path, fill_color);
                    }

                    // Crisp stroked line
                    let mut stroke = PathBuilder::stroke(px(2.0));
                    for (i, pt) in pts.iter().enumerate() {
                        if i == 0 {
                            stroke.move_to(*pt);
                        } else {
                            stroke.line_to(*pt);
                        }
                    }
                    if let Ok(path) = stroke.build() {
                        window.paint_path(path, line_color);
                    }

                    // Vertex markers
                    for pt in &pts {
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(pt.x - px(3.5), pt.y - px(3.5)),
                                    size(px(7.0), px(7.0)),
                                ),
                                line_color,
                            )
                            .corner_radii(Corners::all(px(3.5))),
                        );
                    }
                },
            )
            .w_full()
            .h(px(height_px.max(72.0))),
        )
}
