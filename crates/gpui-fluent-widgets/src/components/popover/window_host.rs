use super::anchor::PopoverPlacement;
#[cfg(target_os = "windows")]
use super::win32;
use crate::common::anim::{FluentMotion, fluent_fade_in};
use crate::components::scrollbar::{end_scrollbar_drag, handle_scrollbar_drag_move};
use crate::components::slider::{end_slider_drag, handle_slider_drag_move};
use gpui::*;
use parking_lot::Mutex;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

pub(super) type PopupRenderFn = Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;
pub(super) type PopupDismissFn = Box<dyn Fn(&mut App) + 'static>;

pub(super) struct ActivePopupState {
    pub(super) generation: u64,
    pub(super) key: Option<String>,
    pub(super) window: Option<AnyWindowHandle>,
    pub(super) focused_popup: bool,
    pub(super) follow_window: bool,
    pub(super) popup_is_active: bool,
    #[cfg(target_os = "windows")]
    pub(super) popup_hwnd: isize,
    pub(super) opened_at: Instant,
    pub(super) placement: PopoverPlacement,
    pub(super) gap_px: f32,
    pub(super) current_size: Size<Pixels>,
    pub(super) last_parent_bounds: Option<Bounds<Pixels>>,
    pub(super) last_dismissed: Option<(String, Instant)>,
}

pub(super) struct PopupWindowRoot {
    pub(super) render_fn: PopupRenderFn,
    pub(super) on_dismiss: Option<PopupDismissFn>,
    pub(super) focus_handle: FocusHandle,
    pub(super) focused_popup: bool,
    pub(super) motion: FluentMotion,
    pub(super) auto_size: bool,
    pub(super) fit_content_width: bool,
    pub(super) max_size: Size<Pixels>,
    pub(super) surface_bg: Option<Rgba>,
    pub(super) transparent_padding_px: f32,
    pub(super) shared_state: Arc<Mutex<ActivePopupState>>,
    pub(super) generation: u64,
    pub(super) last_resized_to: Rc<RefCell<Option<Size<Pixels>>>>,
    pub(super) opened_at: Instant,
    pub(super) was_ever_active: bool,
    pub(super) closed: bool,
    pub(super) _subs: Vec<Subscription>,
}

impl PopupWindowRoot {
    pub(super) fn close_self(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.closed {
            return;
        }
        self.closed = true;
        if let Some(cb) = self.on_dismiss.take() {
            cb(cx);
        }
        window.remove_window();
    }
}

impl Focusable for PopupWindowRoot {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for PopupWindowRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = (self.render_fn)(window, cx);
        let auto_size = self.auto_size;
        let fit_w = self.fit_content_width;
        let max_w = f32::from(self.max_size.width).max(80.0);
        let max_h = f32::from(self.max_size.height).max(40.0);
        let last_resized = Rc::clone(&self.last_resized_to);
        let shared = Arc::clone(&self.shared_state);
        let gen_id = self.generation;
        let focused_popup = self.focused_popup;

        let content_shell = if auto_size {
            // Place the measurement canvas *before* content so it never intercepts clicks
            // or hover hit-testing on buttons, close icons, or option rows inside the popup!
            let meas_canvas = canvas(
                move |bounds, win, cx| {
                    let raw_w = f32::from(bounds.size.width);
                    let raw_h = f32::from(bounds.size.height);
                    if raw_w < 12.0 || raw_h < 12.0 {
                        return;
                    }
                    let vp = win.viewport_size();
                    let cur_w = f32::from(vp.width);
                    let cur_h = f32::from(vp.height);
                    let meas_w = raw_w.ceil().clamp(40.0, max_w);
                    let meas_h = raw_h.ceil().clamp(28.0, max_h);
                    let target_w = if fit_w { meas_w } else { cur_w };
                    let target_h = meas_h;
                    let already_requested = last_resized.borrow().is_some_and(|prev| {
                        (f32::from(prev.width) - target_w).abs() <= 1.0
                            && (f32::from(prev.height) - target_h).abs() <= 1.0
                    });
                    if !already_requested
                        && ((target_w - cur_w).abs() > 1.0 || (target_h - cur_h).abs() > 1.0)
                    {
                        let next = size(px(target_w), px(target_h));
                        *last_resized.borrow_mut() = Some(next);
                        {
                            let mut st = shared.lock();
                            if st.generation == gen_id {
                                st.current_size = next;
                            }
                        }
                        #[cfg(target_os = "windows")]
                        if !focused_popup {
                            let hwnd = win32::hwnd_of(win);
                            let scale = win.scale_factor();
                            let win_handle = win.window_handle();
                            cx.spawn(async move |cx| {
                                win32::resize_hwnd_noactivate(hwnd, scale, next);
                                cx.update(|cx| {
                                    let _ = win_handle.update(cx, |_, w, _| {
                                        w.refresh();
                                    });
                                });
                            })
                            .detach();
                        } else {
                            win.defer(cx, move |w, _| {
                                w.resize(next);
                                w.refresh();
                            });
                        }
                        #[cfg(not(target_os = "windows"))]
                        {
                            let _ = focused_popup;
                            win.defer(cx, move |w, _| {
                                w.resize(next);
                                w.refresh();
                            });
                        }
                    }
                },
                |_bounds, _, _win, _cx| {},
            )
            .absolute()
            .inset_0();

            // Always `flex_shrink_0` so Taffy measures the content's true natural height
            // even when growing back up from a previously shrunk popup height!
            let mut inner = div().relative().flex_shrink_0();
            if !fit_w {
                inner = inner.w_full();
            }
            if self.transparent_padding_px > 0.0 {
                inner = inner.p(px(self.transparent_padding_px));
            }
            inner.child(meas_canvas).child(content)
        } else {
            div().size_full().child(content)
        };

        let layout_box = if fit_w {
            div()
                .size_full()
                .flex()
                .items_start()
                .child(content_shell)
        } else {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(content_shell)
        };

        let animated = fluent_fade_in(self.motion, "fluent-popup-win-enter", 110.0, layout_box);

        let root_bg = self.surface_bg.unwrap_or(rgba(0x00000000));
        div()
            .id("fluent-popup-window-root")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(root_bg)
            .overflow_hidden()
            .on_mouse_move(cx.listener(|_this, ev: &MouseMoveEvent, win, cx| {
                let s = handle_scrollbar_drag_move(ev, win);
                let sl = handle_slider_drag_move(ev, win, cx);
                if s || sl {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|_, _, _, _| {
                    end_scrollbar_drag();
                    end_slider_drag();
                }),
            )
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, win, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.close_self(win, cx);
                }
            }))
            .child(animated)
    }
}
