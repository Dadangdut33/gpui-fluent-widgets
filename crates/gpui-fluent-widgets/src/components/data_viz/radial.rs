use super::ChartPoint;
use crate::common::theme::FluentTheme;
use crate::components::status::paint_smooth_arc;
use gpui::*;

/// Circular donut/ring breakdown chart (`ChartWidget` pie/donut variant).
pub fn donut_chart(
    t: FluentTheme,
    title: impl Into<SharedString>,
    segments: &[ChartPoint],
    diameter_px: f32,
) -> Div {
    let total: f32 = segments
        .iter()
        .map(|s| s.value.max(0.0))
        .sum::<f32>()
        .max(1.0);
    let palette = [
        t.accent,
        t.success,
        t.warning,
        t.danger,
        rgb(0x8b5cf6),
        rgb(0xf97316),
    ];
    let colors: Vec<(f32, Rgba)> = segments
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (
                s.value.max(0.0) / total,
                s.color.unwrap_or(palette[i % palette.len()]),
            )
        })
        .collect();
    let mut legend = div().flex().flex_col().gap(px(6.0)).min_w(px(0.0));
    for (i, seg) in segments.iter().enumerate() {
        let col = colors[i].1;
        legend = legend.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(px(11.0))
                .text_color(t.text_secondary)
                .child(
                    div()
                        .w(px(8.0))
                        .h(px(8.0))
                        .rounded(px(999.0))
                        .bg(col)
                        .flex_shrink_0(),
                )
                .child(format!("{} ({:.0}%)", seg.label, colors[i].0 * 100.0)),
        );
    }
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
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(
                    canvas(
                        move |_b, _w, _cx| {},
                        move |bounds, _, window, _cx| {
                            let cx = f32::from(bounds.center().x);
                            let cy = f32::from(bounds.center().y);
                            let stroke = (diameter_px * 0.16).clamp(8.0, 18.0);
                            let r = (f32::from(bounds.size.width)
                                .min(f32::from(bounds.size.height))
                                - stroke)
                                * 0.5;
                            let gap_rad = if colors.len() > 1 { 0.025_f32 } else { 0.0 };
                            let mut start_ang = -std::f32::consts::FRAC_PI_2;
                            for (share, col) in &colors {
                                let slice_rad = (*share * std::f32::consts::TAU).max(0.0);
                                let draw_sweep = (slice_rad - gap_rad).max(0.004);
                                if slice_rad > 0.002 {
                                    paint_smooth_arc(
                                        window,
                                        cx,
                                        cy,
                                        r,
                                        start_ang + gap_rad * 0.5,
                                        draw_sweep,
                                        stroke,
                                        LineCap::Butt,
                                        *col,
                                    );
                                }
                                start_ang += slice_rad;
                            }
                        },
                    )
                    .w(px(diameter_px))
                    .h(px(diameter_px))
                    .flex_shrink_0(),
                )
                .child(legend),
        )
}

/// Semicircular KPI gauge (`ChartWidget` gauge variant).
pub fn gauge_chart(
    t: FluentTheme,
    title: impl Into<SharedString>,
    value_0_1: f32,
    display_value: impl Into<SharedString>,
    size_px: f32,
) -> Div {
    let pct = value_0_1.clamp(0.0, 1.0);
    let track = t.bg_control;
    let accent = t.accent;
    let w = size_px.max(110.0);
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
        .gap(px(8.0))
        .child(
            div()
                .w_full()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .relative()
                .w(px(w))
                .h(px(w * 0.60))
                .child(
                    canvas(
                        move |_b, _w, _cx| {},
                        move |bounds, _, window, _cx| {
                            let cx = f32::from(bounds.center().x);
                            let cy = f32::from(bounds.origin.y + bounds.size.height) - 10.0;
                            let stroke = 9.0f32;
                            let r = (f32::from(bounds.size.width) * 0.5 - stroke)
                                .min(f32::from(bounds.size.height) - stroke - 8.0)
                                .max(12.0);
                            // Full smooth semicircular background track
                            paint_smooth_arc(
                                window,
                                cx,
                                cy,
                                r,
                                std::f32::consts::PI,
                                std::f32::consts::PI,
                                stroke,
                                LineCap::Round,
                                track,
                            );
                            // Smooth accent value arc
                            if pct > 0.001 {
                                paint_smooth_arc(
                                    window,
                                    cx,
                                    cy,
                                    r,
                                    std::f32::consts::PI,
                                    pct * std::f32::consts::PI,
                                    stroke,
                                    LineCap::Round,
                                    accent,
                                );
                            }
                        },
                    )
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .bottom(px(2.0))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .text_base()
                        .font_weight(FontWeight::BOLD)
                        .text_color(t.text_primary)
                        .child(display_value.into()),
                ),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(t.text_muted)
                .child(format!("{:.0}% of target", pct * 100.0)),
        )
}

/// Horizontal proportional bar summary / pie substitute (`ChartWidget` breakdown).
pub fn segmented_breakdown_bar(
    t: FluentTheme,
    title: impl Into<SharedString>,
    segments: &[ChartPoint],
) -> Div {
    let total: f32 = segments
        .iter()
        .map(|s| s.value.max(0.0))
        .sum::<f32>()
        .max(1.0);
    let palette = [
        t.accent,
        t.success,
        t.warning,
        t.danger,
        rgb(0x8b5cf6),
        rgb(0xf97316),
    ];
    let mut bar = div()
        .w_full()
        .h(px(10.0))
        .rounded(px(999.0))
        .overflow_hidden()
        .bg(t.bg_control)
        .flex();
    let mut legend = div().flex().flex_wrap().gap(px(12.0));
    for (i, seg) in segments.iter().enumerate() {
        let col = seg.color.unwrap_or(palette[i % palette.len()]);
        let frac = (seg.value.max(0.0) / total).clamp(0.0, 1.0);
        bar = bar.child(div().h_full().w(relative(frac)).bg(col));
        legend = legend.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_size(px(11.0))
                .text_color(t.text_secondary)
                .child(div().w(px(8.0)).h(px(8.0)).rounded(px(999.0)).bg(col))
                .child(format!("{} ({:.0}%)", seg.label, frac * 100.0)),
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
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(title.into()),
        )
        .child(bar)
        .child(legend)
}
