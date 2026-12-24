use super::ChartPoint;
use crate::common::color::rgba_with_alpha;
use crate::common::theme::FluentTheme;
use gpui::*;

/// Pure GPUI scatter plot (`ChartWidget` scatter variant).
pub fn scatter_chart(
    t: FluentTheme,
    title: impl Into<SharedString>,
    points: &[(f32, f32)],
    height_px: f32,
) -> Div {
    let pts = points.to_vec();
    let dot_col = t.accent;
    let dot_glow = rgba_with_alpha(t.accent, 0.28);
    let grid_col = t.border_subtle;
    let max_x = pts.iter().map(|p| p.0).fold(1.0f32, f32::max).max(1.0);
    let max_y = pts.iter().map(|p| p.1).fold(1.0f32, f32::max).max(1.0);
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
                        .child(format!("{} samples", pts.len())),
                ),
        )
        .child(
            canvas(
                move |_b, _w, _cx| {},
                move |bounds, _, window, _cx| {
                    let bx = f32::from(bounds.origin.x);
                    let by = f32::from(bounds.origin.y);
                    let bw = f32::from(bounds.size.width).max(1.0);
                    let bh = f32::from(bounds.size.height).max(1.0);
                    let pad = 10.0_f32;
                    let plot_w = (bw - pad * 2.0).max(1.0);
                    let plot_h = (bh - pad * 2.0).max(1.0);

                    for g in 0..=3 {
                        let gy = by + pad + (g as f32 / 3.0) * plot_h;
                        window.paint_quad(fill(
                            Bounds::new(point(px(bx), px(gy)), size(px(bw), px(1.0))),
                            grid_col,
                        ));
                    }
                    if pts.is_empty() {
                        return;
                    }
                    for (vx, vy) in &pts {
                        let x = bx + pad + (vx / max_x).clamp(0.0, 1.0) * plot_w;
                        let y = by + pad + (1.0 - (vy / max_y).clamp(0.0, 1.0)) * plot_h;
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(px(x - 6.5), px(y - 6.5)),
                                    size(px(13.0), px(13.0)),
                                ),
                                dot_glow,
                            )
                            .corner_radii(Corners::all(px(6.5))),
                        );
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(px(x - 4.0), px(y - 4.0)),
                                    size(px(8.0), px(8.0)),
                                ),
                                dot_col,
                            )
                            .corner_radii(Corners::all(px(4.0))),
                        );
                    }
                },
            )
            .w_full()
            .h(px(height_px.max(72.0))),
        )
}

/// Pure GPUI radar polygon chart (`ChartWidget` radar variant).
pub fn radar_chart(
    t: FluentTheme,
    title: impl Into<SharedString>,
    axes: &[ChartPoint],
    diameter_px: f32,
) -> Div {
    let vals: Vec<f32> = axes.iter().map(|a| a.value.clamp(0.0, 1.0)).collect();
    let grid_col = t.border_subtle;
    let accent = t.accent;
    let fill_col = rgba_with_alpha(t.accent, 0.24);
    let labels = div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.0))
        .children(axes.iter().map(|a| {
            div()
                .text_size(px(10.5))
                .text_color(t.text_secondary)
                .child(format!(
                    "{}: {:.0}%",
                    a.label,
                    a.value.clamp(0.0, 1.0) * 100.0
                ))
        }));
    div()
        .w_full()
        .h_full()
        .p(px(14.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .w_full()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(title.into()),
        )
        .child(
            canvas(
                move |_b, _w, _cx| {},
                move |bounds, _, window, _cx| {
                    let n = vals.len();
                    if n < 3 {
                        return;
                    }
                    let cx = f32::from(bounds.center().x);
                    let cy = f32::from(bounds.center().y);
                    let radius = (f32::from(bounds.size.width).min(f32::from(bounds.size.height))
                        * 0.44)
                        .max(12.0);
                    // Concentric polygon grid rings
                    for ring in [0.33f32, 0.66, 1.0] {
                        let mut grid = PathBuilder::stroke(px(1.0));
                        for i in 0..=n {
                            let ang = -std::f32::consts::FRAC_PI_2
                                + (i % n) as f32 / n as f32 * std::f32::consts::TAU;
                            let pt = point(
                                px(cx + ang.cos() * radius * ring),
                                px(cy + ang.sin() * radius * ring),
                            );
                            if i == 0 {
                                grid.move_to(pt);
                            } else {
                                grid.line_to(pt);
                            }
                        }
                        if let Ok(path) = grid.build() {
                            window.paint_path(path, grid_col);
                        }
                    }
                    // Radial axis spokes
                    for i in 0..n {
                        let ang = -std::f32::consts::FRAC_PI_2
                            + i as f32 / n as f32 * std::f32::consts::TAU;
                        let mut spoke = PathBuilder::stroke(px(1.0));
                        spoke.move_to(point(px(cx), px(cy)));
                        spoke.line_to(point(
                            px(cx + ang.cos() * radius),
                            px(cy + ang.sin() * radius),
                        ));
                        if let Ok(path) = spoke.build() {
                            window.paint_path(path, grid_col);
                        }
                    }
                    let mut poly_fill = PathBuilder::fill();
                    let mut poly_stroke = PathBuilder::stroke(px(2.0));
                    let mut vpts = Vec::with_capacity(n);
                    for (i, v) in vals.iter().enumerate() {
                        let ang = -std::f32::consts::FRAC_PI_2
                            + i as f32 / n as f32 * std::f32::consts::TAU;
                        let pt = point(
                            px(cx + ang.cos() * radius * *v),
                            px(cy + ang.sin() * radius * *v),
                        );
                        vpts.push(pt);
                        if i == 0 {
                            poly_fill.move_to(pt);
                            poly_stroke.move_to(pt);
                        } else {
                            poly_fill.line_to(pt);
                            poly_stroke.line_to(pt);
                        }
                    }
                    poly_fill.close();
                    if let Ok(path) = poly_fill.build() {
                        window.paint_path(path, fill_col);
                    }
                    if let Some(first) = vpts.first() {
                        poly_stroke.line_to(*first);
                    }
                    if let Ok(path) = poly_stroke.build() {
                        window.paint_path(path, accent);
                    }
                    for pt in vpts {
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(pt.x - px(3.0), pt.y - px(3.0)),
                                    size(px(6.0), px(6.0)),
                                ),
                                accent,
                            )
                            .corner_radii(Corners::all(px(3.0))),
                        );
                    }
                },
            )
            .w(px(diameter_px))
            .h(px(diameter_px)),
        )
        .child(labels)
}
