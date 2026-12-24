use crate::common::theme::FluentTheme;
use gpui::*;
use std::sync::Arc;

type SliderCallback = Arc<dyn Fn(&f32, &mut Window, &mut App) + 'static>;
type RangeCallback = Arc<dyn Fn(&(f32, f32), &mut Window, &mut App) + 'static>;

#[derive(Clone)]
enum SliderDragKind {
    Horizontal(SliderCallback),
    Vertical(SliderCallback),
    Range {
        low: f32,
        high: f32,
        move_low: bool,
        on_change: RangeCallback,
    },
}

#[derive(Clone)]
struct ActiveSliderDrag {
    window: AnyWindowHandle,
    bounds: Arc<parking_lot::Mutex<Option<Bounds<Pixels>>>>,
    kind: SliderDragKind,
}

thread_local! {
    static ACTIVE_SLIDER_DRAG: std::cell::RefCell<Option<ActiveSliderDrag>> =
        const { std::cell::RefCell::new(None) };
}

fn slider_value_at(b: Option<Bounds<Pixels>>, x: Pixels) -> Option<f32> {
    let b = b?;
    let pad = 8.0_f32;
    let usable = (f32::from(b.size.width) - pad * 2.0).max(1.0);
    let rel = (f32::from(x - b.origin.x) - pad) / usable;
    Some(rel.clamp(0.0, 1.0))
}

fn vslider_value_at(b: Option<Bounds<Pixels>>, y: Pixels) -> Option<f32> {
    let b = b?;
    let pad = 8.0_f32;
    let usable = (f32::from(b.size.height) - pad * 2.0).max(1.0);
    let rel = 1.0 - ((f32::from(y - b.origin.y) - pad) / usable);
    Some(rel.clamp(0.0, 1.0))
}

/// Called from the root window's `on_mouse_move` so dragging horizontal, vertical, and dual-thumb
/// range sliders stays smooth even when the pointer drifts outside the narrow track.
pub fn handle_slider_drag_move(ev: &MouseMoveEvent, window: &mut Window, cx: &mut App) -> bool {
    let active = ACTIVE_SLIDER_DRAG.with(|c| c.borrow().clone());
    let Some(drag) = active else {
        return false;
    };
    if drag.window.window_id() != window.window_handle().window_id() {
        return false;
    }
    if ev.pressed_button != Some(MouseButton::Left) {
        ACTIVE_SLIDER_DRAG.with(|c| *c.borrow_mut() = None);
        return false;
    }
    let bounds = *drag.bounds.lock();
    match drag.kind {
        SliderDragKind::Horizontal(cb) => {
            if let Some(v) = slider_value_at(bounds, ev.position.x) {
                window.defer(cx, move |win, cx| {
                    cb(&v, win, cx);
                    win.refresh();
                });
            }
        }
        SliderDragKind::Vertical(cb) => {
            if let Some(v) = vslider_value_at(bounds, ev.position.y) {
                window.defer(cx, move |win, cx| {
                    cb(&v, win, cx);
                    win.refresh();
                });
            }
        }
        SliderDragKind::Range {
            low,
            high,
            move_low,
            on_change,
        } => {
            if let Some(v) = slider_value_at(bounds, ev.position.x) {
                let next = if move_low {
                    (v.min(high), high)
                } else {
                    (low, v.max(low))
                };
                window.defer(cx, move |win, cx| {
                    on_change(&next, win, cx);
                    win.refresh();
                });
            }
        }
    }
    true
}

/// Ends any active Fluent slider drag on mouse release. Returns `true` if a drag ended.
pub fn end_slider_drag() -> bool {
    ACTIVE_SLIDER_DRAG.with(|c| c.borrow_mut().take().is_some())
}

pub(crate) fn start_horizontal_drag(
    window: AnyWindowHandle,
    bounds: Arc<parking_lot::Mutex<Option<Bounds<Pixels>>>>,
    on_change: SliderCallback,
) {
    ACTIVE_SLIDER_DRAG.with(|c| {
        *c.borrow_mut() = Some(ActiveSliderDrag {
            window,
            bounds,
            kind: SliderDragKind::Horizontal(on_change),
        });
    });
}

/// Slider axis orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SliderOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Interactive horizontal slider supporting click-anywhere AND smooth root-captured dragging.
/// Wire `handle_slider_drag_move` on your root `on_mouse_move` and `end_slider_drag` on
/// `on_mouse_up(MouseButton::Left, ...)` for continuous dragging.
pub fn fluent_slider(
    id: impl Into<ElementId>,
    t: FluentTheme,
    value_0_1: f32,
    on_change: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    fluent_slider_with_style(id, t, value_0_1, false, on_change)
}

/// Horizontal slider supporting an optional hollow thumb ring style.
pub fn fluent_slider_with_style(
    id: impl Into<ElementId>,
    t: FluentTheme,
    value_0_1: f32,
    hollow_handle: bool,
    on_change: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let clamped = value_0_1.clamp(0.0, 1.0);
    let bounds_slot = Arc::new(parking_lot::Mutex::new(None::<Bounds<Pixels>>));
    let b_paint = Arc::clone(&bounds_slot);
    let b_down = Arc::clone(&bounds_slot);
    let b_drag = Arc::clone(&bounds_slot);
    let cb: SliderCallback = Arc::new(on_change);
    let cb_drag = Arc::clone(&cb);

    let rail_bg = if t.is_dark {
        rgba(0xffffff26)
    } else {
        rgba(0x00000026)
    };
    let thumb_outer = if hollow_handle {
        t.accent
    } else if t.is_dark {
        rgb(0x3a3a3d)
    } else {
        rgb(0xffffff)
    };
    let thumb_inner = if hollow_handle { t.bg_card } else { t.accent };
    let thumb_border = if hollow_handle {
        t.accent
    } else if t.is_dark {
        rgba(0xffffff38)
    } else {
        rgba(0x00000028)
    };

    div()
        .id(id)
        .relative()
        .w_full()
        .flex_1()
        .min_w(px(48.0))
        .h(px(24.0))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
            cx.stop_propagation();
            ACTIVE_SLIDER_DRAG.with(|c| {
                *c.borrow_mut() = Some(ActiveSliderDrag {
                    window: win.window_handle(),
                    bounds: Arc::clone(&b_drag),
                    kind: SliderDragKind::Horizontal(Arc::clone(&cb_drag)),
                });
            });
            if let Some(v) = slider_value_at(*b_down.lock(), ev.position.x) {
                cb(&v, win, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _win, _cx| {
                    *b_paint.lock() = Some(bounds);
                    bounds
                },
                move |bounds, _, window, _cx| {
                    let pad = 8.0_f32;
                    let usable = (f32::from(bounds.size.width) - pad * 2.0).max(1.0);
                    let cy = bounds.origin.y + bounds.size.height * 0.5;
                    let track_h = 4.0_f32;
                    let fill_w = usable * clamped;

                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(bounds.origin.x + px(pad), cy - px(track_h * 0.5)),
                                size(px(usable), px(track_h)),
                            ),
                            rail_bg,
                        )
                        .corner_radii(Corners::all(px(2.0))),
                    );
                    if fill_w > 0.5 {
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(bounds.origin.x + px(pad), cy - px(track_h * 0.5)),
                                    size(px(fill_w), px(track_h)),
                                ),
                                t.accent,
                            )
                            .corner_radii(Corners::all(px(2.0))),
                        );
                    }
                    let thumb_cx = bounds.origin.x + px(pad + fill_w);
                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(thumb_cx - px(8.0), cy - px(8.0)),
                            size(px(16.0), px(16.0)),
                        ),
                        corner_radii: Corners::all(px(8.0)),
                        background: thumb_outer.into(),
                        border_widths: Edges::all(px(1.0)),
                        border_color: thumb_border.into(),
                        border_style: BorderStyle::Solid,
                    });
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(thumb_cx - px(4.0), cy - px(4.0)),
                                size(px(8.0), px(8.0)),
                            ),
                            thumb_inner,
                        )
                        .corner_radii(Corners::all(px(4.0))),
                    );
                },
            )
            .size_full(),
        )
}

/// Dual-thumb horizontal range slider supporting both click and smooth drag (`low`, `high` in `0.0..=1.0`).
pub fn range_slider(
    id: impl Into<ElementId>,
    t: FluentTheme,
    low_0_1: f32,
    high_0_1: f32,
    on_change: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let lo = low_0_1.clamp(0.0, 1.0).min(high_0_1.clamp(0.0, 1.0));
    let hi = high_0_1.clamp(0.0, 1.0).max(lo);
    let bounds_slot = Arc::new(parking_lot::Mutex::new(None::<Bounds<Pixels>>));
    let b_paint = Arc::clone(&bounds_slot);
    let b_down = Arc::clone(&bounds_slot);
    let b_drag = Arc::clone(&bounds_slot);
    let cb: RangeCallback = Arc::new(on_change);
    let cb_drag = Arc::clone(&cb);
    let rail_bg = if t.is_dark {
        rgba(0xffffff26)
    } else {
        rgba(0x00000026)
    };
    let thumb_outer = if t.is_dark {
        rgb(0x3a3a3d)
    } else {
        rgb(0xffffff)
    };
    let thumb_border = if t.is_dark {
        rgba(0xffffff38)
    } else {
        rgba(0x00000028)
    };

    div()
        .id(id)
        .relative()
        .w_full()
        .flex_1()
        .min_w(px(140.0))
        .h(px(24.0))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
            cx.stop_propagation();
            if let Some(v) = slider_value_at(*b_down.lock(), ev.position.x) {
                let move_low = (v - lo).abs() <= (v - hi).abs();
                ACTIVE_SLIDER_DRAG.with(|c| {
                    *c.borrow_mut() = Some(ActiveSliderDrag {
                        window: win.window_handle(),
                        bounds: Arc::clone(&b_drag),
                        kind: SliderDragKind::Range {
                            low: lo,
                            high: hi,
                            move_low,
                            on_change: Arc::clone(&cb_drag),
                        },
                    });
                });
                let next = if move_low {
                    (v.min(hi), hi)
                } else {
                    (lo, v.max(lo))
                };
                cb(&next, win, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _win, _cx| {
                    *b_paint.lock() = Some(bounds);
                },
                move |bounds, _, window, _cx| {
                    let pad = 8.0_f32;
                    let usable = (f32::from(bounds.size.width) - pad * 2.0).max(1.0);
                    let cy = bounds.origin.y + bounds.size.height * 0.5;
                    let track_h = 4.0_f32;
                    let lo_x = pad + usable * lo;
                    let hi_x = pad + usable * hi;
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(bounds.origin.x + px(pad), cy - px(track_h * 0.5)),
                                size(px(usable), px(track_h)),
                            ),
                            rail_bg,
                        )
                        .corner_radii(Corners::all(px(2.0))),
                    );
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(bounds.origin.x + px(lo_x), cy - px(track_h * 0.5)),
                                size(px((hi_x - lo_x).max(1.0)), px(track_h)),
                            ),
                            t.accent,
                        )
                        .corner_radii(Corners::all(px(2.0))),
                    );
                    for tx in [lo_x, hi_x] {
                        let tcx = bounds.origin.x + px(tx);
                        window.paint_quad(PaintQuad {
                            bounds: Bounds::new(
                                point(tcx - px(8.0), cy - px(8.0)),
                                size(px(16.0), px(16.0)),
                            ),
                            corner_radii: Corners::all(px(8.0)),
                            background: thumb_outer.into(),
                            border_widths: Edges::all(px(1.0)),
                            border_color: thumb_border.into(),
                            border_style: BorderStyle::Solid,
                        });
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(tcx - px(4.0), cy - px(4.0)),
                                    size(px(8.0), px(8.0)),
                                ),
                                t.accent,
                            )
                            .corner_radii(Corners::all(px(4.0))),
                        );
                    }
                },
            )
            .size_full(),
        )
}

/// Vertical slider supporting bottom-to-top `0.0..=1.0` values with smooth drag support.
pub fn vertical_slider(
    id: impl Into<ElementId>,
    t: FluentTheme,
    value_0_1: f32,
    height_px: f32,
    hollow_handle: bool,
    on_change: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let clamped = value_0_1.clamp(0.0, 1.0);
    let bounds_slot = Arc::new(parking_lot::Mutex::new(None::<Bounds<Pixels>>));
    let b_paint = Arc::clone(&bounds_slot);
    let b_down = Arc::clone(&bounds_slot);
    let b_drag = Arc::clone(&bounds_slot);
    let cb: SliderCallback = Arc::new(on_change);
    let cb_drag = Arc::clone(&cb);
    let rail_bg = if t.is_dark {
        rgba(0xffffff26)
    } else {
        rgba(0x00000026)
    };
    let thumb_outer = if hollow_handle {
        t.accent
    } else if t.is_dark {
        rgb(0x3a3a3d)
    } else {
        rgb(0xffffff)
    };
    let thumb_inner = if hollow_handle { t.bg_card } else { t.accent };
    let thumb_border = if hollow_handle {
        t.accent
    } else if t.is_dark {
        rgba(0xffffff38)
    } else {
        rgba(0x00000028)
    };
    div()
        .id(id)
        .relative()
        .w(px(24.0))
        .h(px(height_px.max(48.0)))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
            cx.stop_propagation();
            ACTIVE_SLIDER_DRAG.with(|c| {
                *c.borrow_mut() = Some(ActiveSliderDrag {
                    window: win.window_handle(),
                    bounds: Arc::clone(&b_drag),
                    kind: SliderDragKind::Vertical(Arc::clone(&cb_drag)),
                });
            });
            if let Some(v) = vslider_value_at(*b_down.lock(), ev.position.y) {
                cb(&v, win, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _w, _cx| {
                    *b_paint.lock() = Some(bounds);
                },
                move |bounds, _, window, _cx| {
                    let pad = 8.0_f32;
                    let usable = (f32::from(bounds.size.height) - pad * 2.0).max(1.0);
                    let cx_pos = bounds.origin.x + bounds.size.width * 0.5;
                    let track_w = 4.0_f32;
                    let fill_h = usable * clamped;
                    let thumb_y = bounds.origin.y + px(pad + usable * (1.0 - clamped));

                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(cx_pos - px(track_w * 0.5), bounds.origin.y + px(pad)),
                                size(px(track_w), px(usable)),
                            ),
                            rail_bg,
                        )
                        .corner_radii(Corners::all(px(2.0))),
                    );
                    if fill_h > 0.5 {
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(cx_pos - px(track_w * 0.5), thumb_y),
                                    size(px(track_w), px(fill_h)),
                                ),
                                t.accent,
                            )
                            .corner_radii(Corners::all(px(2.0))),
                        );
                    }
                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(
                            point(cx_pos - px(8.0), thumb_y - px(8.0)),
                            size(px(16.0), px(16.0)),
                        ),
                        corner_radii: Corners::all(px(8.0)),
                        background: thumb_outer.into(),
                        border_widths: Edges::all(px(1.0)),
                        border_color: thumb_border.into(),
                        border_style: BorderStyle::Solid,
                    });
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(cx_pos - px(4.0), thumb_y - px(4.0)),
                                size(px(8.0), px(8.0)),
                            ),
                            thumb_inner,
                        )
                        .corner_radii(Corners::all(px(4.0))),
                    );
                },
            )
            .size_full(),
        )
}
