use crate::common::anim::MaxFps;
use crate::common::smooth_scroll::{SmoothMode, SmoothScrollEngine};
use crate::common::theme::FluentTheme;
use gpui::*;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct ActiveScrollDrag {
    handle: ScrollHandle,
    vertical: bool,
    grab_offset: f32,
}

struct SmoothAxisRunner {
    engine_y: SmoothScrollEngine,
    engine_x: SmoothScrollEngine,
    handle: ScrollHandle,
    max_fps: MaxFps,
    animating: bool,
    last_tick: Instant,
}

thread_local! {
    static ACTIVE_SCROLL_DRAG: std::cell::RefCell<Option<ActiveScrollDrag>> =
        const { std::cell::RefCell::new(None) };
    static SMOOTH_RUNNERS: std::cell::RefCell<HashMap<String, SmoothAxisRunner>> =
        std::cell::RefCell::new(HashMap::new());
}

fn schedule_smooth_frame(key: String, window: &mut Window) {
    window.on_next_frame(move |win, _cx| {
        let (keep_going, did_step) = SMOOTH_RUNNERS.with(|map| {
            let mut map = map.borrow_mut();
            let Some(runner) = map.get_mut(&key) else {
                return (false, false);
            };
            if !runner.animating {
                return (false, false);
            }
            let now = Instant::now();
            let elapsed = now.saturating_duration_since(runner.last_tick);
            if let Some(min_iv) = runner.max_fps.custom_frame_interval()
                && elapsed < min_iv.saturating_sub(Duration::from_micros(500))
            {
                return (true, false);
            }
            let dt_ms = elapsed.as_secs_f32() * 1000.0;
            runner.last_tick = now;
            let dt_ratio = (dt_ms / 16.667).clamp(0.1, 3.0);

            let max_off = runner.handle.max_offset();
            let max_y = f32::from(max_off.y).max(0.0);
            let max_x = f32::from(max_off.x).max(0.0);
            runner.engine_y.target = runner.engine_y.target.clamp(0.0, max_y);
            runner.engine_x.target = runner.engine_x.target.clamp(0.0, max_x);

            let (next_y, moving_y) = runner.engine_y.step(dt_ratio);
            let (next_x, moving_x) = runner.engine_x.step(dt_ratio);
            runner.handle.set_offset(point(
                px(-next_x.clamp(0.0, max_x)),
                px(-next_y.clamp(0.0, max_y)),
            ));

            let still = moving_y || moving_x;
            if !still {
                runner.animating = false;
            }
            (still, true)
        });
        if did_step {
            win.refresh();
        }
        if keep_going {
            schedule_smooth_frame(key, win);
        }
    });
}

/// Cancels any in-flight smooth scroll easing on the given `handle` (e.g. when the user starts
/// dragging the scrollbar thumb manually).
pub fn cancel_smooth_scroll_for_handle(handle: &ScrollHandle) {
    SMOOTH_RUNNERS.with(|map| {
        for runner in map.borrow_mut().values_mut() {
            if runner.handle.bounds() == handle.bounds() {
                runner.animating = false;
                let off = runner.handle.offset();
                runner.engine_y.jump_to((-f32::from(off.y)).max(0.0));
                runner.engine_x.jump_to((-f32::from(off.x)).max(0.0));
            }
        }
    });
}

/// Unified scroll-wheel handler for any `ScrollHandle`-backed scrollable container.
///
/// Must be attached via `.on_scroll(...)` on the scrollable element (alongside `overflow_y_scroll`,
/// `overflow_x_scroll` + `restrict_scroll_to_axis`, or `uniform_list`).
///
/// Behavior:
/// 1. **Browser-style scroll priority & boundary pass-through:** Captures wheel events (via
///    `cx.stop_propagation()`) while the container still has scroll room in the scrolled direction.
///    Once the container reaches its top/bottom (or left/right) boundary, further scrolling in that
///    direction passes smoothly through to any enclosing scrollable page!
/// 2. **Shift + Wheel horizontal scrolling:** Holding `Shift` skips vertical Y-only containers
///    cleanly (undoing GPUI's default Y scroll) and redirects vertical wheel movement to X-axis
///    horizontal containers instead of hijacking plain vertical scroll.
/// 3. **Smooth scrolling:** When smooth scrolling is active (`t.scroll.resolved_smooth(override)`)
///    and input comes from discrete mouse-wheel notches (`!ev.delta.precise()`), eases the scroll
///    offset across vsync frames honoring `t.motion.max_fps`.
#[allow(clippy::too_many_arguments)]
pub fn handle_fluent_scroll_event(
    key: &str,
    handle: &ScrollHandle,
    ev: &ScrollEvent,
    window: &mut Window,
    cx: &mut App,
    t: FluentTheme,
    smooth_override: Option<bool>,
    allow_x: bool,
    allow_y: bool,
) {
    let max_off = handle.max_offset();
    let max_y = f32::from(max_off.y).max(0.0);
    let max_x = f32::from(max_off.x).max(0.0);
    let raw_delta = ev.delta.pixel_delta(window.line_height());
    let raw_dx = f32::from(raw_delta.x);
    let raw_dy = f32::from(raw_delta.y);

    // Recover the pre-event scroll offset before GPUI's built-in `paint_scroll_listener`
    // applied its synchronous Bubble-phase mutation on this element.
    let gpui_dx = if allow_x && raw_dx.abs() > 0.01 {
        raw_dx
    } else {
        0.0
    };
    let gpui_dy = if allow_y && raw_dy.abs() > 0.01 {
        raw_dy
    } else {
        0.0
    };
    let cur_off = handle.offset();
    let pre_y = (-(f32::from(cur_off.y) - gpui_dy)).clamp(0.0, max_y);
    let pre_x = (-(f32::from(cur_off.x) - gpui_dx)).clamp(0.0, max_x);

    // Holding Shift on a Y-only container skips vertical scrolling completely so an enclosing
    // horizontal scroller (e.g. DataTable X-axis) receives Shift+Wheel cleanly!
    if ev.modifiers.shift && allow_y && !allow_x && raw_dy.abs() > 0.01 {
        handle.set_offset(point(cur_off.x, px(-pre_y)));
        return;
    }

    let shift_x = ev.modifiers.shift && allow_x && raw_dy.abs() > 0.01;

    // Effective scroll deltas in positive scroll-coordinate space (increasing = down / right).
    let req_dy = if allow_y && !shift_x && raw_dy.abs() > 0.01 {
        -raw_dy
    } else {
        0.0
    };
    let req_dx = if shift_x {
        -raw_dy
    } else if allow_x && raw_dx.abs() > 0.01 {
        -raw_dx
    } else {
        0.0
    };

    // Determine effective current position (respecting smooth target if actively animating).
    let (eff_y, eff_x) = SMOOTH_RUNNERS.with(|map| {
        if let Some(r) = map.borrow().get(key)
            && r.animating
        {
            (
                r.engine_y.target.clamp(0.0, max_y),
                r.engine_x.target.clamp(0.0, max_x),
            )
        } else {
            (pre_y, pre_x)
        }
    });

    // Browser-style scroll chaining: only capture an axis if it can actually move further!
    let can_move_y = allow_y
        && max_y > 1.0
        && ((req_dy > 0.01 && eff_y < max_y - 0.5) || (req_dy < -0.01 && eff_y > 0.5));
    let can_move_x = allow_x
        && max_x > 1.0
        && ((req_dx > 0.01 && eff_x < max_x - 0.5) || (req_dx < -0.01 && eff_x > 0.5));

    if !can_move_y && !can_move_x {
        // Already at scroll boundary (or non-scrollable): clamp back any GPUI overshoot and
        // let the ScrollEvent bubble cleanly to the enclosing page scroll container!
        if gpui_dy.abs() > 0.01 || gpui_dx.abs() > 0.01 {
            handle.set_offset(point(px(-pre_x), px(-pre_y)));
        }
        return;
    }

    // Container has remaining scroll room in the requested direction -> prioritize it over outer page!
    cx.stop_propagation();

    // If Shift+Wheel triggered horizontal scroll on a dual-axis container, undo GPUI's Y delta.
    if shift_x && allow_y && gpui_dy.abs() > 0.01 {
        handle.set_offset(point(cur_off.x, px(-pre_y)));
    }

    let smooth_on = t.scroll.resolved_smooth(smooth_override) && !ev.delta.precise();

    if !smooth_on {
        if shift_x && can_move_x {
            let next_x = (pre_x + req_dx).clamp(0.0, max_x);
            let keep_y = if allow_y {
                pre_y
            } else {
                (-f32::from(cur_off.y)).clamp(0.0, max_y)
            };
            handle.set_offset(point(px(-next_x), px(-keep_y)));
            window.refresh();
        }
        return;
    }

    let step_dy = if can_move_y { req_dy } else { 0.0 };
    let step_dx = if can_move_x { req_dx } else { 0.0 };

    let mode = if t.scroll.mode == SmoothMode::NoSmooth {
        SmoothMode::Quadratic
    } else {
        t.scroll.mode
    };
    let max_fps = t.motion.max_fps;

    let should_start_loop = SMOOTH_RUNNERS.with(|map| {
        let mut map = map.borrow_mut();
        let runner = map
            .entry(key.to_string())
            .or_insert_with(|| SmoothAxisRunner {
                engine_y: SmoothScrollEngine {
                    mode,
                    damping: 0.22,
                    current: pre_y,
                    target: pre_y,
                },
                engine_x: SmoothScrollEngine {
                    mode,
                    damping: 0.22,
                    current: pre_x,
                    target: pre_x,
                },
                handle: handle.clone(),
                max_fps,
                animating: false,
                last_tick: Instant::now(),
            });
        runner.handle = handle.clone();
        runner.max_fps = max_fps;
        runner.engine_y.mode = mode;
        runner.engine_x.mode = mode;

        if !runner.animating || (pre_y - runner.engine_y.current).abs() > 3.5 {
            runner.engine_y.jump_to(pre_y);
        }
        if !runner.animating || (pre_x - runner.engine_x.current).abs() > 3.5 {
            runner.engine_x.jump_to(pre_x);
        }

        if step_dy.abs() > 0.01 {
            runner.engine_y.push_delta(step_dy, 0.0, max_y);
        }
        if step_dx.abs() > 0.01 {
            runner.engine_x.push_delta(step_dx, 0.0, max_x);
        }

        let (ny, my) = runner.engine_y.step(0.65);
        let (nx, mx) = runner.engine_x.step(0.65);
        handle.set_offset(point(px(-nx.clamp(0.0, max_x)), px(-ny.clamp(0.0, max_y))));

        let needs_anim = my || mx;
        if needs_anim && !runner.animating {
            runner.animating = true;
            runner.last_tick = Instant::now();
            true
        } else {
            false
        }
    });

    window.refresh();
    if should_start_loop {
        schedule_smooth_frame(key.to_string(), window);
    }
}

// Popup entrance animation can temporarily make the track smaller than the
// normal thumb minimum. Leave some travel even on these short tracks.
fn scroll_thumb(track: f32, fraction: f32, minimum: f32) -> f32 {
    let track = track.max(0.);
    (track * fraction).max(minimum.min(track * 0.8)).min(track)
}

#[cfg(test)]
#[::core::prelude::v1::test]
fn scroll_thumb_fits_short_popup_tracks() {
    for minimum in [24., 28.] {
        for track in [0., 1., 20., 24., 28., 100.] {
            let thumb = scroll_thumb(track, 0.1, minimum);
            assert!((0.0..=track).contains(&thumb));
            if track > 0. {
                assert!(thumb < track);
            }
        }
        assert_eq!(scroll_thumb(100., 0.1, minimum), minimum);
    }
}

fn apply_v_scroll_at(h: &ScrollHandle, ev_y: f32, grab_offset: Option<f32>) {
    let max_y = f32::from(h.max_offset().y);
    if max_y <= 1.0 {
        return;
    }
    let b = h.bounds();
    let view_h = f32::from(b.size.height).max(1.0);
    let track_h = (view_h - 16.0).max(20.0);
    let frac = (view_h / (view_h + max_y)).clamp(0.08, 1.0);
    let thumb_h = scroll_thumb(track_h, frac, 24.0);
    let usable = (track_h - thumb_h).max(1.0);
    let top_y = f32::from(b.origin.y) + 4.0;
    let target_thumb_y = if let Some(grab) = grab_offset {
        (ev_y - top_y - grab).clamp(0.0, usable)
    } else {
        (ev_y - top_y - thumb_h * 0.5).clamp(0.0, usable)
    };
    let next_y = (target_thumb_y / usable) * max_y;
    let cur = h.offset();
    h.set_offset(point(cur.x, px(-next_y)));
}

fn apply_h_scroll_at(h: &ScrollHandle, ev_x: f32, grab_offset: Option<f32>) {
    let max_x = f32::from(h.max_offset().x);
    if max_x <= 1.0 {
        return;
    }
    let b = h.bounds();
    let view_w = f32::from(b.size.width).max(1.0);
    let track_w = (view_w - 16.0).max(20.0);
    let frac = (view_w / (view_w + max_x)).clamp(0.08, 1.0);
    let thumb_w = scroll_thumb(track_w, frac, 28.0);
    let usable = (track_w - thumb_w).max(1.0);
    let left_x = f32::from(b.origin.x) + 4.0;
    let target_thumb_x = if let Some(grab) = grab_offset {
        (ev_x - left_x - grab).clamp(0.0, usable)
    } else {
        (ev_x - left_x - thumb_w * 0.5).clamp(0.0, usable)
    };
    let next_x = (target_thumb_x / usable) * max_x;
    let cur = h.offset();
    h.set_offset(point(px(-next_x), cur.y));
}

/// Called from the root window's `on_mouse_move` so dragging any Fluent scrollbar stays smooth
/// even when the cursor drifts outside the narrow scrollbar track.
pub fn handle_scrollbar_drag_move(ev: &MouseMoveEvent, window: &mut Window) -> bool {
    let active = ACTIVE_SCROLL_DRAG.with(|c| c.borrow().clone());
    let Some(drag) = active else {
        return false;
    };
    if ev.pressed_button != Some(MouseButton::Left) {
        ACTIVE_SCROLL_DRAG.with(|c| *c.borrow_mut() = None);
        return false;
    }
    if drag.vertical {
        apply_v_scroll_at(
            &drag.handle,
            f32::from(ev.position.y),
            Some(drag.grab_offset),
        );
    } else {
        apply_h_scroll_at(
            &drag.handle,
            f32::from(ev.position.x),
            Some(drag.grab_offset),
        );
    }
    window.refresh();
    true
}

/// Ends any active Fluent scrollbar thumb drag on mouse release.
pub fn end_scrollbar_drag() -> bool {
    ACTIVE_SCROLL_DRAG.with(|c| c.borrow_mut().take().is_some())
}

/// Visible Fluent vertical scrollbar overlay paired with a GPUI `ScrollHandle`.
/// Auto-hides when content fits vertically and supports both click-to-jump and thumb dragging.
pub fn fluent_v_scrollbar(t: FluentTheme, handle: &ScrollHandle) -> Div {
    let h_paint = handle.clone();
    let h_down = handle.clone();
    let thumb_col = if t.is_dark {
        rgba(0xffffff64)
    } else {
        rgba(0x00000050)
    };
    let track_col = if t.is_dark {
        rgba(0xffffff14)
    } else {
        rgba(0x00000014)
    };

    div()
        .absolute()
        .top(px(4.0))
        .bottom(px(12.0))
        .right(px(1.0))
        .w(px(12.0))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
            let max_y = f32::from(h_down.max_offset().y);
            if max_y <= 1.0 {
                return;
            }
            cx.stop_propagation();
            cancel_smooth_scroll_for_handle(&h_down);
            let b = h_down.bounds();
            let view_h = f32::from(b.size.height).max(1.0);
            let track_h = (view_h - 16.0).max(20.0);
            let frac = (view_h / (view_h + max_y)).clamp(0.08, 1.0);
            let thumb_h = scroll_thumb(track_h, frac, 24.0);
            let cur_y = (-f32::from(h_down.offset().y)).clamp(0.0, max_y);
            let usable = (track_h - thumb_h).max(1.0);
            let top_y = f32::from(b.origin.y) + 4.0;
            let thumb_top = top_y + (cur_y / max_y) * usable;
            let my = f32::from(ev.position.y);

            let grab = if my >= thumb_top && my <= thumb_top + thumb_h {
                my - thumb_top
            } else {
                apply_v_scroll_at(&h_down, my, None);
                thumb_h * 0.5
            };
            ACTIVE_SCROLL_DRAG.with(|c| {
                *c.borrow_mut() = Some(ActiveScrollDrag {
                    handle: h_down.clone(),
                    vertical: true,
                    grab_offset: grab,
                });
            });
            window.refresh();
        })
        .on_mouse_up(MouseButton::Left, |_, _, _| {
            end_scrollbar_drag();
        })
        .child(
            canvas(
                move |bounds, _window, _cx| bounds,
                move |bounds, _, window, _cx| {
                    let max_y = f32::from(h_paint.max_offset().y);
                    if max_y <= 1.0 {
                        return;
                    }
                    let view_h = f32::from(h_paint.bounds().size.height).max(1.0);
                    let track_h = f32::from(bounds.size.height).max(20.0);
                    let cur_y = (-f32::from(h_paint.offset().y)).clamp(0.0, max_y);
                    let frac = (view_h / (view_h + max_y)).clamp(0.08, 1.0);
                    let thumb_h = scroll_thumb(track_h, frac, 24.0);
                    let thumb_y = (cur_y / max_y) * (track_h - thumb_h);

                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(bounds.origin.x + px(3.0), bounds.origin.y),
                            size(px(6.0), bounds.size.height),
                        ),
                        corner_radii: Corners::all(px(3.0)),
                        background: track_col.into(),
                        border_widths: Edges::default(),
                        border_color: rgba(0x00000000).into(),
                        border_style: BorderStyle::Solid,
                    });
                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(bounds.origin.x + px(3.0), bounds.origin.y + px(thumb_y)),
                            size(px(6.0), px(thumb_h)),
                        ),
                        corner_radii: Corners::all(px(3.0)),
                        background: thumb_col.into(),
                        border_widths: Edges::default(),
                        border_color: rgba(0x00000000).into(),
                        border_style: BorderStyle::Solid,
                    });
                },
            )
            .size_full(),
        )
}

/// Visible Fluent horizontal scrollbar overlay paired with a GPUI `ScrollHandle`.
/// Auto-hides when content fits horizontally and supports both click-to-jump and thumb dragging.
pub fn fluent_h_scrollbar(t: FluentTheme, handle: &ScrollHandle) -> Div {
    let h_paint = handle.clone();
    let h_down = handle.clone();
    let thumb_col = if t.is_dark {
        rgba(0xffffff64)
    } else {
        rgba(0x00000050)
    };
    let track_col = if t.is_dark {
        rgba(0xffffff14)
    } else {
        rgba(0x00000014)
    };

    div()
        .absolute()
        .left(px(4.0))
        .right(px(12.0))
        .bottom(px(1.0))
        .h(px(12.0))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
            let max_x = f32::from(h_down.max_offset().x);
            if max_x <= 1.0 {
                return;
            }
            cx.stop_propagation();
            cancel_smooth_scroll_for_handle(&h_down);
            let b = h_down.bounds();
            let view_w = f32::from(b.size.width).max(1.0);
            let track_w = (view_w - 16.0).max(20.0);
            let frac = (view_w / (view_w + max_x)).clamp(0.08, 1.0);
            let thumb_w = scroll_thumb(track_w, frac, 28.0);
            let cur_x = (-f32::from(h_down.offset().x)).clamp(0.0, max_x);
            let usable = (track_w - thumb_w).max(1.0);
            let left_x = f32::from(b.origin.x) + 4.0;
            let thumb_left = left_x + (cur_x / max_x) * usable;
            let mx = f32::from(ev.position.x);

            let grab = if mx >= thumb_left && mx <= thumb_left + thumb_w {
                mx - thumb_left
            } else {
                apply_h_scroll_at(&h_down, mx, None);
                thumb_w * 0.5
            };
            ACTIVE_SCROLL_DRAG.with(|c| {
                *c.borrow_mut() = Some(ActiveScrollDrag {
                    handle: h_down.clone(),
                    vertical: false,
                    grab_offset: grab,
                });
            });
            window.refresh();
        })
        .on_mouse_up(MouseButton::Left, |_, _, _| {
            end_scrollbar_drag();
        })
        .child(
            canvas(
                move |bounds, _window, _cx| bounds,
                move |bounds, _, window, _cx| {
                    let max_x = f32::from(h_paint.max_offset().x);
                    if max_x <= 1.0 {
                        return;
                    }
                    let view_w = f32::from(h_paint.bounds().size.width).max(1.0);
                    let track_w = f32::from(bounds.size.width).max(20.0);
                    let cur_x = (-f32::from(h_paint.offset().x)).clamp(0.0, max_x);
                    let frac = (view_w / (view_w + max_x)).clamp(0.08, 1.0);
                    let thumb_w = scroll_thumb(track_w, frac, 28.0);
                    let thumb_x = (cur_x / max_x) * (track_w - thumb_w);

                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(bounds.origin.x, bounds.origin.y + px(3.0)),
                            size(bounds.size.width, px(6.0)),
                        ),
                        corner_radii: Corners::all(px(3.0)),
                        background: track_col.into(),
                        border_widths: Edges::default(),
                        border_color: rgba(0x00000000).into(),
                        border_style: BorderStyle::Solid,
                    });
                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(bounds.origin.x + px(thumb_x), bounds.origin.y + px(3.0)),
                            size(px(thumb_w), px(6.0)),
                        ),
                        corner_radii: Corners::all(px(3.0)),
                        background: thumb_col.into(),
                        border_widths: Edges::default(),
                        border_color: rgba(0x00000000).into(),
                        border_style: BorderStyle::Solid,
                    });
                },
            )
            .size_full(),
        )
}
