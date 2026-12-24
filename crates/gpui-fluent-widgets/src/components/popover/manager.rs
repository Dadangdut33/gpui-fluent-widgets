use super::anchor::{PopoverPlacement, PopupAnchorRegistry};
use super::options::{PopupWindowOptions, compute_popup_screen_bounds};
#[cfg(target_os = "windows")]
use super::win32;
use super::window_host::{ActivePopupState, PopupDismissFn, PopupWindowRoot};
use gpui::*;
use parking_lot::Mutex;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Manages an active popup window (`WindowKind::PopUp`) for a parent view.
///
/// Features:
/// - Renders outside parent scroll containers, cards, and window edges without clipping
/// - Auto-sizes tightly to content dimensions so native shadows align cleanly
/// - Optional dynamic `follow_window` repositioning when the parent window moves or resizes
/// - Safe to call [`Self::close`] from inside popup click handlers without re-entrant borrow errors
pub struct PopupWindowManager {
    pub anchors: PopupAnchorRegistry,
    state: Arc<Mutex<ActivePopupState>>,
}

impl Default for PopupWindowManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PopupWindowManager {
    pub fn new() -> Self {
        Self {
            anchors: PopupAnchorRegistry::new(),
            state: Arc::new(Mutex::new(ActivePopupState {
                generation: 0,
                key: None,
                window: None,
                focused_popup: false,
                follow_window: false,
                popup_is_active: false,
                #[cfg(target_os = "windows")]
                popup_hwnd: 0,
                opened_at: Instant::now(),
                placement: PopoverPlacement::BottomStart,
                gap_px: 4.0,
                current_size: size(px(240.0), px(220.0)),
                last_parent_bounds: None,
                last_dismissed: None,
            })),
        }
    }

    pub fn active_key(&self) -> Option<String> {
        self.state.lock().key.clone()
    }

    pub fn is_open(&self, key: &str) -> bool {
        self.state.lock().key.as_deref() == Some(key)
    }

    pub fn has_open(&self) -> bool {
        self.state.lock().key.is_some()
    }

    /// Returns `true` when an active popup is open in non-focus-stealing mode (e.g. Autocomplete,
    /// TagsInput, MultiSelect) so parent views can dismiss it cleanly on outside clicks.
    pub fn has_non_focused_open(&self) -> bool {
        let st = self.state.lock();
        st.key.is_some() && !st.focused_popup
    }

    /// Returns `true` if `key` was just closed by blur within the last 220ms.
    pub fn was_just_dismissed(&self, key: &str) -> bool {
        self.state
            .lock()
            .last_dismissed
            .as_ref()
            .is_some_and(|(k, t)| k == key && t.elapsed() < Duration::from_millis(220))
    }

    /// Handles parent window move/resize events.
    ///
    /// - Ignores activation-only `bounds_changed` notifications when bounds did not change.
    /// - When `follow_window` is `true`, dynamically moves the popup window to stay anchored to
    ///   its trigger element.
    /// - When `follow_window` is `false` (default), dismisses the popup cleanly on move/resize.
    pub fn handle_parent_bounds_changed(&mut self, parent_window: &Window, cx: &mut App) -> bool {
        let current_bounds = parent_window.bounds();
        enum Action {
            None,
            Close,
            Reposition {
                popup: AnyWindowHandle,
                key: String,
                placement: PopoverPlacement,
                gap_px: f32,
                size: Size<Pixels>,
            },
        }

        let action = {
            let mut st = self.state.lock();
            if st.key.is_none() {
                st.last_parent_bounds = Some(current_bounds);
                Action::None
            } else if let Some(prev) = st.last_parent_bounds {
                let moved_or_resized =
                    (f32::from(prev.origin.x) - f32::from(current_bounds.origin.x)).abs() > 1.0
                        || (f32::from(prev.origin.y) - f32::from(current_bounds.origin.y)).abs()
                            > 1.0
                        || (f32::from(prev.size.width) - f32::from(current_bounds.size.width))
                            .abs()
                            > 1.0
                        || (f32::from(prev.size.height) - f32::from(current_bounds.size.height))
                            .abs()
                            > 1.0;
                if !moved_or_resized {
                    Action::None
                } else {
                    st.last_parent_bounds = Some(current_bounds);
                    if st.follow_window
                        && let (Some(popup), Some(key)) = (st.window, st.key.clone())
                    {
                        Action::Reposition {
                            popup,
                            key,
                            placement: st.placement,
                            gap_px: st.gap_px,
                            size: st.current_size,
                        }
                    } else {
                        Action::Close
                    }
                }
            } else {
                st.last_parent_bounds = Some(current_bounds);
                Action::None
            }
        };

        match action {
            Action::None => false,
            Action::Close => {
                self.close(cx);
                true
            }
            Action::Reposition {
                popup,
                key,
                placement,
                gap_px,
                size: popup_size,
            } => {
                if let Some(trigger_bounds) = self.anchors.get(&key) {
                    let screen = compute_popup_screen_bounds(
                        parent_window,
                        trigger_bounds,
                        placement,
                        gap_px,
                        popup_size,
                        cx,
                    );
                    let scale = parent_window.scale_factor();
                    let phys_x = (f32::from(screen.origin.x) * scale).round() as i32;
                    let phys_y = (f32::from(screen.origin.y) * scale).round() as i32;
                    cx.defer(move |cx| {
                        let _ = popup.update(cx, |_, win, _| {
                            #[cfg(target_os = "windows")]
                            win32::move_window_to_physical(win, phys_x, phys_y);
                            #[cfg(not(target_os = "windows"))]
                            {
                                let _ = (win, phys_x, phys_y);
                            }
                        });
                    });
                }
                false
            }
        }
    }

    /// Closes non-focusing popups (e.g. autocomplete dropdowns) if the parent window loses focus
    /// to another application, while keeping them alive when the user clicks inside the popup
    /// itself or during the initial window creation window.
    pub fn handle_parent_deactivated(&mut self, cx: &mut App) -> bool {
        let should_close = {
            let st = self.state.lock();
            if st.key.is_none()
                || st.focused_popup
                || st.follow_window
                || st.opened_at.elapsed() < Duration::from_millis(260)
                || st.popup_is_active
            {
                false
            } else {
                #[cfg(target_os = "windows")]
                let popup_fg = win32::is_hwnd_foreground(st.popup_hwnd);
                #[cfg(not(target_os = "windows"))]
                let popup_fg = false;
                !popup_fg
            }
        };
        if should_close {
            self.close(cx);
        }
        should_close
    }

    /// Closes the currently open popup window if any.
    ///
    /// Safe to invoke from inside a click or keyboard handler running on the popup window itself:
    /// window destruction is deferred so it never collides with GPUI's active window borrow.
    pub fn close(&mut self, cx: &mut App) {
        let handle = {
            let mut st = self.state.lock();
            st.generation = st.generation.wrapping_add(1);
            st.focused_popup = false;
            st.follow_window = false;
            st.popup_is_active = false;
            #[cfg(target_os = "windows")]
            {
                st.popup_hwnd = 0;
            }
            if let Some(key) = st.key.take() {
                st.last_dismissed = Some((key, Instant::now()));
            }
            st.window.take()
        };
        if let Some(handle) = handle {
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, _| {
                    window.remove_window();
                });
            });
        }
    }

    /// Resizes the currently open popup window if any.
    pub fn resize_active(&self, new_size: Size<Pixels>, cx: &mut App) {
        let handle = {
            let mut st = self.state.lock();
            st.current_size = new_size;
            st.window
        };
        if let Some(handle) = handle {
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, _| {
                    window.resize(new_size);
                });
            });
        }
    }

    /// Marks the popup state closed after the popup window dismissed itself (e.g., on blur or Esc).
    pub fn mark_closed(&mut self, key: &str) {
        let mut st = self.state.lock();
        if st.key.as_deref() == Some(key) {
            st.key = None;
            st.window = None;
            st.follow_window = false;
            st.last_dismissed = Some((key.to_string(), Instant::now()));
        }
    }

    /// Opens a popup window anchored to the trigger previously registered with
    /// [`popover_anchor`](super::popover_anchor).
    #[allow(clippy::too_many_arguments)]
    pub fn open<V: 'static>(
        &mut self,
        anchor_key: impl Into<String>,
        parent_window: &Window,
        owner: Entity<V>,
        options: PopupWindowOptions,
        initial_focus: Option<FocusHandle>,
        render_content: impl Fn(&mut V, &mut Window, &mut Context<V>) -> AnyElement + 'static,
        on_dismiss: impl Fn(&mut V, &mut Context<V>) + 'static,
        cx: &mut App,
    ) {
        let key = anchor_key.into();
        self.close(cx);

        let parent_bounds = parent_window.bounds();
        let pad = if options.transparent {
            options.transparent_padding_px.max(0.0)
        } else {
            0.0
        };
        let effective_gap = options.gap_px - pad;
        let effective_size = size(
            options.size.width + px(pad * 2.0),
            options.size.height + px(pad * 2.0),
        );

        let generation = {
            let mut st = self.state.lock();
            st.generation = st.generation.wrapping_add(1);
            st.key = Some(key.clone());
            st.window = None;
            st.focused_popup = options.focus;
            st.follow_window = options.follow_window;
            st.popup_is_active = false;
            #[cfg(target_os = "windows")]
            {
                st.popup_hwnd = 0;
            }
            st.opened_at = Instant::now();
            st.placement = options.placement;
            st.gap_px = effective_gap;
            st.current_size = effective_size;
            st.last_parent_bounds = Some(parent_bounds);
            st.last_dismissed = None;
            st.generation
        };

        let trigger_bounds = self.anchors.get(&key).unwrap_or_else(|| {
            let sz = parent_window.bounds().size;
            Bounds::new(
                point(sz.width * 0.5, sz.height * 0.35),
                size(px(120.0), px(30.0)),
            )
        });

        let screen_bounds = compute_popup_screen_bounds(
            parent_window,
            trigger_bounds,
            options.placement,
            effective_gap,
            effective_size,
            cx,
        );

        let display_id = parent_window.display(cx).map(|d| d.id());
        let owner_for_render = owner.clone();
        let owner_for_observe = owner.clone();
        let owner_for_dismiss = owner.clone();
        let key_for_dismiss = key.clone();
        let state_for_dismiss = Arc::clone(&self.state);
        let state_for_root = Arc::clone(&self.state);
        let state_for_task = Arc::clone(&self.state);
        let on_dismiss = Arc::new(on_dismiss);
        let dismiss_on_blur = options.dismiss_on_blur && !options.follow_window;

        #[cfg(target_os = "windows")]
        let window_background = if options.transparent {
            WindowBackgroundAppearance::Transparent
        } else {
            WindowBackgroundAppearance::Opaque
        };
        #[cfg(not(target_os = "windows"))]
        let window_background = WindowBackgroundAppearance::Transparent;

        let win_opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(screen_bounds)),
            titlebar: None,
            focus: options.focus,
            show: true,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            display_id,
            window_background,
            ..Default::default()
        };

        let open_task = cx.open_window(win_opts, move |win, cx| {
            cx.new(|cx: &mut Context<PopupWindowRoot>| {
                let focus_handle = cx.focus_handle();
                #[cfg(target_os = "windows")]
                {
                    if options.transparent {
                        win32::disable_dwm_frame_shadow(win);
                    }
                    let hwnd = win32::hwnd_of(win);
                    let mut st = state_for_root.lock();
                    if st.generation == generation {
                        st.popup_hwnd = hwnd;
                        st.popup_is_active = win.is_window_active();
                    }
                }
                if let Some(target_focus) = initial_focus {
                    win.focus(&target_focus, cx);
                } else if options.focus {
                    win.focus(&focus_handle, cx);
                }

                let mut subs = Vec::new();
                // Use `observe_in` + `win.refresh()` so non-focused popup windows (Autocomplete /
                // TagsInput / MultiSelect) repaint and re-size immediately when the owner's list
                // changes without waiting for a mouse hover event!
                subs.push(cx.observe_in(
                    &owner_for_observe,
                    win,
                    |this: &mut PopupWindowRoot, _owner, win, cx| {
                        *this.last_resized_to.borrow_mut() = None;
                        cx.notify();
                        win.refresh();
                    },
                ));

                let st_act = Arc::clone(&state_for_root);
                subs.push(cx.observe_window_activation(
                    win,
                    move |this: &mut PopupWindowRoot, win, cx| {
                        let active = win.is_window_active();
                        {
                            let mut st = st_act.lock();
                            if st.generation == generation {
                                st.popup_is_active = active;
                            }
                        }
                        if active {
                            this.was_ever_active = true;
                        } else if dismiss_on_blur
                            && this.was_ever_active
                            && this.opened_at.elapsed() > Duration::from_millis(120)
                        {
                            this.close_self(win, cx);
                        }
                    },
                ));

                let initial_active = win.is_window_active();

                let dismiss_cb = Arc::clone(&on_dismiss);
                let owner_d = owner_for_dismiss.clone();
                let key_d = key_for_dismiss.clone();
                let st_d = Arc::clone(&state_for_dismiss);
                let dismiss_fn: PopupDismissFn = Box::new(move |cx: &mut App| {
                    {
                        let mut st = st_d.lock();
                        if st.generation == generation && st.key.as_deref() == Some(key_d.as_str())
                        {
                            st.key = None;
                            st.window = None;
                            st.follow_window = false;
                            st.last_dismissed = Some((key_d.clone(), Instant::now()));
                        }
                    }
                    owner_d.update(cx, |v, cx| {
                        dismiss_cb(v, cx);
                    });
                });

                PopupWindowRoot {
                    render_fn: Box::new(move |w, cx| {
                        owner_for_render.update(cx, |v, cx| render_content(v, w, cx))
                    }),
                    on_dismiss: Some(dismiss_fn),
                    focus_handle,
                    focused_popup: options.focus,
                    motion: options.motion,
                    auto_size: options.auto_size,
                    fit_content_width: options.fit_content_width,
                    max_size: options.max_size,
                    surface_bg: if options.transparent {
                        None
                    } else {
                        options.surface_bg
                    },
                    transparent_padding_px: pad,
                    shared_state: state_for_root,
                    generation,
                    last_resized_to: Rc::new(RefCell::new(None)),
                    opened_at: Instant::now(),
                    was_ever_active: initial_active,
                    closed: false,
                    _subs: subs,
                }
            })
        });

        cx.spawn(async move |cx| {
            if let Ok(handle) = open_task.await {
                let any_handle: AnyWindowHandle = handle.into();
                let still_current = {
                    let mut st = state_for_task.lock();
                    if st.generation == generation {
                        st.window = Some(any_handle);
                        true
                    } else {
                        false
                    }
                };
                if !still_current {
                    cx.update(|cx| {
                        let _ = any_handle.update(cx, |_, win, _| {
                            win.remove_window();
                        });
                    });
                }
            }
        })
        .detach();
    }
}
