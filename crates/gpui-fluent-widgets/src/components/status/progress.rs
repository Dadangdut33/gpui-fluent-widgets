use crate::common::anim::FluentAnimationType;
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Determinate horizontal progress bar (`ProgressBar`).
pub fn progress_bar(t: FluentTheme, fraction: f32, height_px: f32, paused: bool) -> Div {
    let pct = fraction.clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(height_px))
        .rounded(px(height_px))
        .bg(t.bg_control)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(pct))
                .rounded(px(height_px))
                .bg(if paused { t.warning } else { t.accent }),
        )
}

/// Indeterminate horizontal sliding progress bar (`IndeterminateProgressBar`).
/// Pass `phase` in `0.0..1.0` for manual phase control, or use [`indeterminate_progress_bar_animated`]
/// for built-in self-animating start/stop control.
pub fn indeterminate_progress_bar(t: FluentTheme, phase: f32, height_px: f32) -> Div {
    let start = ((phase.fract() + 1.0).fract()) * 0.68;
    div()
        .relative()
        .w_full()
        .h(px(height_px))
        .rounded(px(height_px))
        .bg(t.bg_control)
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(relative(start))
                .w(relative(0.32))
                .rounded(px(height_px))
                .bg(t.accent),
        )
}

/// Self-animating indeterminate horizontal progress bar with start/stop control (`IndeterminateProgressBar`).
pub fn indeterminate_progress_bar_animated(
    t: FluentTheme,
    id: impl Into<ElementId>,
    running: bool,
    height_px: f32,
) -> Div {
    let track = div()
        .relative()
        .w_full()
        .h(px(height_px))
        .rounded(px(height_px))
        .bg(t.bg_control)
        .overflow_hidden();
    if !running {
        return track;
    }
    let bar = div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(relative(0.32))
        .rounded(px(height_px))
        .bg(t.accent)
        .with_animation(
            id,
            t.motion
                .repeat_animation(1400.0, FluentAnimationType::PointToPoint),
            |d, p| {
                // Sweep smoothly from -32% across to 100%
                let left = -0.32 + p * 1.32;
                d.left(relative(left))
            },
        );
    track.child(bar)
}

/// Draws a smooth, GPU-tessellated, anti-aliased circular arc using GPUI's native `PathBuilder`.
///
/// Subdivides sweeps into chunks `<= 90°` so full 360° rings and partial arcs never degenerate
/// and render without polygonal/beaded artifacts at any radius or DPI.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_smooth_arc(
    window: &mut Window,
    cx: f32,
    cy: f32,
    radius: f32,
    start_angle: f32,
    sweep_angle: f32,
    stroke_px: f32,
    line_cap: LineCap,
    color: Rgba,
) {
    if radius <= 0.5 || stroke_px <= 0.25 || sweep_angle.abs() < 0.002 {
        return;
    }
    let full_circle = sweep_angle.abs() >= std::f32::consts::TAU - 0.002;
    let total_sweep = if full_circle {
        std::f32::consts::TAU
    } else {
        sweep_angle
    };
    let segments = ((total_sweep.abs() / std::f32::consts::FRAC_PI_2).ceil() as usize).max(1);
    let step = total_sweep / segments as f32;
    let cw = total_sweep > 0.0;

    let mut builder = PathBuilder::stroke(px(stroke_px)).with_style(PathStyle::Stroke(
        StrokeOptions {
            line_width: stroke_px,
            line_cap: if full_circle { LineCap::Butt } else { line_cap },
            line_join: LineJoin::Round,
            miter_limit: 4.0,
        },
    ));

    let p0 = point(
        px(cx + start_angle.cos() * radius),
        px(cy + start_angle.sin() * radius),
    );
    builder.move_to(p0);
    for i in 1..=segments {
        let ang = start_angle + step * i as f32;
        let pt = point(px(cx + ang.cos() * radius), px(cy + ang.sin() * radius));
        builder.arc_to(point(px(radius), px(radius)), px(0.0), false, cw, pt);
    }
    if full_circle {
        builder.close();
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Circular progress ring drawn with smooth anti-aliased vector arcs (`ProgressRing`).
pub fn progress_ring(t: FluentTheme, fraction: f32, size_px: f32, stroke_px: f32) -> Div {
    let pct = fraction.clamp(0.0, 1.0);
    let track_color = t.bg_control;
    let fill_color = t.accent;
    let label = format!("{}%", (pct * 100.0).round() as i32);
    div()
        .relative()
        .w(px(size_px))
        .h(px(size_px))
        .flex()
        .items_center()
        .justify_center()
        .child(
            canvas(
                move |_bounds, _window, _cx| {},
                move |bounds, _, window, _cx| {
                    let cx = f32::from(bounds.center().x);
                    let cy = f32::from(bounds.center().y);
                    let stroke = stroke_px.max(1.8);
                    let r = (f32::from(bounds.size.width).min(f32::from(bounds.size.height))
                        - stroke)
                        * 0.5;
                    if r <= 1.0 {
                        return;
                    }
                    paint_smooth_arc(
                        window,
                        cx,
                        cy,
                        r,
                        -std::f32::consts::FRAC_PI_2,
                        std::f32::consts::TAU,
                        stroke,
                        LineCap::Butt,
                        track_color,
                    );
                    if pct > 0.001 {
                        paint_smooth_arc(
                            window,
                            cx,
                            cy,
                            r,
                            -std::f32::consts::FRAC_PI_2,
                            pct * std::f32::consts::TAU,
                            stroke,
                            LineCap::Round,
                            fill_color,
                        );
                    }
                },
            )
            .size_full(),
        )
        .when(size_px >= 42.0, |d| {
            d.child(
                div()
                    .absolute()
                    .text_size(px((size_px * 0.22).max(10.0)))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_primary)
                    .child(label),
            )
        })
}

/// Indeterminate spinning progress ring drawn with smooth anti-aliased vector arcs (`IndeterminateProgressRing`).
/// Pass `phase` in `0.0..1.0`, or use [`indeterminate_progress_ring_animated`] for built-in
/// self-animating start/stop control.
pub fn indeterminate_progress_ring(
    t: FluentTheme,
    phase: f32,
    size_px: f32,
    stroke_px: f32,
) -> Div {
    let head = ((phase.fract() + 1.0).fract()) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    let track_color = t.bg_control;
    let fill_color = t.accent;
    div().w(px(size_px)).h(px(size_px)).child(
        canvas(
            move |_bounds, _window, _cx| {},
            move |bounds, _, window, _cx| {
                let cx = f32::from(bounds.center().x);
                let cy = f32::from(bounds.center().y);
                let stroke = stroke_px.max(1.8);
                let r = (f32::from(bounds.size.width).min(f32::from(bounds.size.height)) - stroke)
                    * 0.5;
                if r <= 1.0 {
                    return;
                }
                paint_smooth_arc(
                    window,
                    cx,
                    cy,
                    r,
                    -std::f32::consts::FRAC_PI_2,
                    std::f32::consts::TAU,
                    stroke,
                    LineCap::Butt,
                    track_color,
                );
                paint_smooth_arc(
                    window,
                    cx,
                    cy,
                    r,
                    head,
                    1.9,
                    stroke,
                    LineCap::Round,
                    fill_color,
                );
            },
        )
        .size_full(),
    )
}

/// Self-animating indeterminate spinning progress ring with start/stop control (`IndeterminateProgressRing`).
pub fn indeterminate_progress_ring_animated(
    t: FluentTheme,
    id: impl Into<ElementId>,
    running: bool,
    size_px: f32,
    stroke_px: f32,
) -> Div {
    if !running {
        return progress_ring(t, 0.0, size_px, stroke_px);
    }
    div().w(px(size_px)).h(px(size_px)).child(
        div()
            .size_full()
            .with_animation(
                id,
                Animation::new(std::time::Duration::from_millis(1150)).repeat(),
                move |d, phase| d.child(indeterminate_progress_ring(t, phase, size_px, stroke_px)),
            ),
    )
}

/// Download progress card with title, pill percentage, progress bar, and detail caption.
pub fn fluent_download_progress_card(
    t: FluentTheme,
    title: impl Into<SharedString>,
    pill: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    fraction: f32,
    paused: bool,
) -> Div {
    let pct = fraction.clamp(0.0, 1.0);
    let accent_c = if paused { t.warning } else { t.accent };
    let accent_bg = if paused {
        rgba(0xfacc1522)
    } else {
        rgba_with_alpha(t.accent, 0.14)
    };
    div()
        .w_full()
        .p(px(10.0))
        .rounded(px(6.0))
        .bg(t.bg_control)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .min_w(px(0.0))
                        .flex_1()
                        .child(fluent_icon("download", 13.0, accent_c))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .truncate()
                                .child(title.into()),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .px(px(7.0))
                        .py(px(1.5))
                        .rounded(px(999.0))
                        .bg(accent_bg)
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(accent_c)
                        .child(pill.into()),
                ),
        )
        .child(progress_bar(t, pct, 5.0, paused))
        .child(
            div()
                .text_size(px(10.5))
                .text_color(t.text_muted)
                .truncate()
                .child(detail.into()),
        )
}
