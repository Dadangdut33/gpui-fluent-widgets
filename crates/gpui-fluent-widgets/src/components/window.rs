use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::{FluentTheme, WindowBackdrop};
use gpui::prelude::FluentBuilder;
use gpui::*;

#[derive(Clone, Copy, PartialEq, Eq)]
struct AppliedBackdropState {
    backdrop: WindowBackdrop,
    is_dark: bool,
}

thread_local! {
    static APPLIED_BACKDROPS: std::cell::RefCell<std::collections::HashMap<WindowId, AppliedBackdropState>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Applies the active [`FluentTheme::backdrop`] material (Windows 11 Mica / Mica Alt / Acrylic,
/// macOS Vibrancy, Linux Wayland/KWin blur) to `window` and syncs Windows 11 DWM immersive dark
/// mode with `t.is_dark` so toggling light/dark themes updates Mica tint immediately.
///
/// Safe to call inside `Render::render`: transitions are cached per window so unchanged frames
/// perform zero OS/DWM calls. On Windows 11, changing between `SetWindowCompositionAttribute`
/// modes (`Acrylic` / `Transparent`) and `DWMWA_SYSTEMBACKDROP_TYPE` modes (`Mica` / `MicaAlt`)
/// cleanly resets both composition pipelines first so no stale accent policy or DWM backdrop
/// lingers across transitions.
pub fn apply_window_backdrop(window: &Window, t: FluentTheme) {
    let win_id = window.window_handle().window_id();
    let desired = AppliedBackdropState {
        backdrop: t.backdrop,
        is_dark: t.is_dark,
    };
    let prev = APPLIED_BACKDROPS.with(|cache| cache.borrow().get(&win_id).copied());
    if prev == Some(desired) {
        return;
    }

    let backdrop_changed = prev.is_none_or(|p| p.backdrop != desired.backdrop);
    let dark_changed = prev.is_none_or(|p| p.is_dark != desired.is_dark);

    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
        const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
        const DWMSBT_NONE: u32 = 1;
        const SWP_NOSIZE: u32 = 0x0001;
        const SWP_NOMOVE: u32 = 0x0002;
        const SWP_NOZORDER: u32 = 0x0004;
        const SWP_NOACTIVATE: u32 = 0x0010;
        const SWP_FRAMECHANGED: u32 = 0x0020;

        #[link(name = "dwmapi")]
        unsafe extern "system" {
            fn DwmSetWindowAttribute(
                hwnd: isize,
                dw_attribute: u32,
                pv_attribute: *const std::ffi::c_void,
                cb_attribute: u32,
            ) -> i32;
            fn DwmFlush() -> i32;
        }
        #[link(name = "user32")]
        unsafe extern "system" {
            fn SetWindowPos(
                hwnd: isize,
                hwnd_insert_after: isize,
                x: i32,
                y: i32,
                cx: i32,
                cy: i32,
                u_flags: u32,
            ) -> i32;
        }

        let hwnd = HasWindowHandle::window_handle(window)
            .ok()
            .and_then(|h| match h.as_raw() {
                RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
                _ => None,
            });

        if dark_changed && let Some(hwnd) = hwnd {
            let dark: i32 = i32::from(t.is_dark);
            unsafe {
                DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    (&raw const dark).cast(),
                    std::mem::size_of::<i32>() as u32,
                );
            }
        }

        if backdrop_changed {
            // Clear BOTH Windows backdrop APIs cleanly before applying the new material:
            // 1. Reset DWMWA_SYSTEMBACKDROP_TYPE to DWMSBT_NONE so Mica/MicaAlt doesn't linger
            //    behind Acrylic, Transparent, or Opaque.
            // 2. Reset SetWindowCompositionAttribute to ACCENT_DISABLED (via GPUI's Opaque path)
            //    so Acrylic/Transparent doesn't clash with Mica/MicaAlt.
            if let Some(hwnd) = hwnd {
                let none = DWMSBT_NONE;
                unsafe {
                    DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_SYSTEMBACKDROP_TYPE,
                        (&raw const none).cast(),
                        std::mem::size_of::<u32>() as u32,
                    );
                }
            }
            window.set_background_appearance(WindowBackgroundAppearance::Opaque);

            if t.backdrop != WindowBackdrop::Opaque {
                // Let DWM commit the cleared composition state before activating the new backdrop.
                unsafe {
                    DwmFlush();
                }
                window.set_background_appearance(t.backdrop.to_gpui_appearance());
            }
        }

        if (backdrop_changed || dark_changed)
            && let Some(hwnd) = hwnd
        {
            unsafe {
                SetWindowPos(
                    hwnd,
                    0,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = dark_changed;
        if backdrop_changed {
            window.set_background_appearance(t.backdrop.to_gpui_appearance());
        }
    }

    APPLIED_BACKDROPS.with(|cache| {
        cache.borrow_mut().insert(win_id, desired);
    });
}

/// Builds GPUI [`WindowOptions`] configured for a custom client-drawn frameless Fluent window.
///
/// - On Windows: removes the native OS title bar (`appears_transparent = true`) while preserving
///   Windows 11 rounded corners, drop shadow, edge resizing, Aero Snap, and Snap Layouts.
/// - On macOS: extends the client canvas seamlessly behind transparent traffic lights.
pub fn fluent_frameless_window_options(
    title: impl Into<SharedString>,
    window_bounds: WindowBounds,
    min_size: Option<Size<Pixels>>,
) -> WindowOptions {
    fluent_frameless_window_options_with_backdrop(
        title,
        window_bounds,
        min_size,
        WindowBackdrop::Opaque,
    )
}

/// Builds GPUI [`WindowOptions`] for a frameless Fluent window initialized directly with a native
/// [`WindowBackdrop`] material (such as Windows 11 Mica / Mica Alt / Acrylic or macOS Vibrancy).
pub fn fluent_frameless_window_options_with_backdrop(
    title: impl Into<SharedString>,
    window_bounds: WindowBounds,
    min_size: Option<Size<Pixels>>,
    backdrop: WindowBackdrop,
) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(window_bounds),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(12.0), px(12.0))),
        }),
        window_background: backdrop.to_gpui_appearance(),
        is_movable: true,
        is_resizable: true,
        is_minimizable: true,
        window_min_size: min_size.or(Some(size(px(720.0), px(480.0)))),
        ..Default::default()
    }
}

/// Configuration for [`fluent_frameless_title_bar`].
#[derive(Debug, Clone)]
pub struct FluentTitleBarConfig {
    pub icon: Option<&'static str>,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub show_back: bool,
    pub can_go_back: bool,
    pub show_window_controls: bool,
    pub height_px: f32,
}

impl FluentTitleBarConfig {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            icon: None,
            title: title.into(),
            subtitle: None,
            show_back: false,
            can_go_back: false,
            show_window_controls: true,
            height_px: 36.0,
        }
    }

    pub fn with_icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_back_button(mut self, show: bool, enabled: bool) -> Self {
        self.show_back = show;
        self.can_go_back = enabled;
        self
    }

    pub fn with_window_controls(mut self, show: bool) -> Self {
        self.show_window_controls = show;
        self
    }

    pub fn with_height(mut self, height_px: f32) -> Self {
        self.height_px = height_px.max(30.0);
        self
    }
}

fn caption_minimize_glyph(color: Rgba) -> impl IntoElement {
    canvas(
        |_b, _w, _cx| {},
        move |bounds, _, window, _cx| {
            let cx = f32::from(bounds.center().x);
            let cy = f32::from(bounds.center().y);
            window.paint_quad(fill(
                Bounds::new(point(px(cx - 5.0), px(cy)), size(px(10.0), px(1.0))),
                color,
            ));
        },
    )
    .w(px(12.0))
    .h(px(12.0))
}

fn caption_maximize_glyph(color: Rgba, maximized: bool) -> impl IntoElement {
    canvas(
        |_b, _w, _cx| {},
        move |bounds, _, window, _cx| {
            let cx = f32::from(bounds.center().x);
            let cy = f32::from(bounds.center().y);
            if maximized {
                // Overlapping restore double-square glyph (Windows 11 Fluent)
                window.paint_quad(PaintQuad {
                    bounds: Bounds::new(point(px(cx - 5.0), px(cy - 3.0)), size(px(8.0), px(8.0))),
                    corner_radii: Corners::all(px(1.0)),
                    background: rgba(0x00000000).into(),
                    border_widths: Edges::all(px(1.0)),
                    border_color: color.into(),
                    border_style: BorderStyle::Solid,
                });
                let mut back = PathBuilder::stroke(px(1.0));
                back.move_to(point(px(cx - 2.5), px(cy - 5.0)));
                back.line_to(point(px(cx + 5.0), px(cy - 5.0)));
                back.line_to(point(px(cx + 5.0), px(cy + 2.5)));
                if let Ok(path) = back.build() {
                    window.paint_path(path, color);
                }
            } else {
                window.paint_quad(PaintQuad {
                    bounds: Bounds::new(
                        point(px(cx - 5.0), px(cy - 5.0)),
                        size(px(10.0), px(10.0)),
                    ),
                    corner_radii: Corners::all(px(1.0)),
                    background: rgba(0x00000000).into(),
                    border_widths: Edges::all(px(1.0)),
                    border_color: color.into(),
                    border_style: BorderStyle::Solid,
                });
            }
        },
    )
    .w(px(12.0))
    .h(px(12.0))
}

/// Custom client-drawn Windows 11 / QFluentWidgets frameless title bar (`FluentTitleBar` / `MSFluentTitleBar`).
///
/// Features:
/// - Native OS window dragging & double-click maximize via `WindowControlArea::Drag`
/// - Native OS caption buttons (`WindowControlArea::Min`, `Max` with Windows 11 Snap Layouts, `Close`)
/// - Optional navigation back button, app icon, title, subtitle, and custom interactive trailing slot
pub fn fluent_frameless_title_bar(
    t: FluentTheme,
    is_maximized: bool,
    config: FluentTitleBarConfig,
    on_back: Option<crate::common::tooltip::ClickHandler>,
    trailing: Option<AnyElement>,
) -> Div {
    let left_pad = if cfg!(target_os = "macos") { 76.0 } else { 8.0 };
    let close_hover = rgb(0xc42b1c);
    let ctrl_hover = if t.is_dark {
        rgba(0xffffff14)
    } else {
        rgba(0x00000010)
    };
    let fg = t.text_primary;

    let caption_buttons = config.show_window_controls && !cfg!(target_os = "macos");

    div()
        .w_full()
        .h(px(config.height_px))
        .bg(t.chrome_bg())
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .h_full()
                .pl(px(left_pad))
                .gap(px(6.0))
                .when(config.show_back, |d| {
                    let enabled = config.can_go_back;
                    let mut back_btn = div()
                        .id("ftb-back")
                        .w(px(34.0))
                        .h(px(28.0))
                        .rounded(px(5.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(enabled, |b| {
                            b.cursor_pointer()
                                .hover(move |s| s.bg(ctrl_hover))
                                .child(fluent_icon("arrow-left", 14.0, t.text_primary))
                        })
                        .when(!enabled, |b| {
                            b.opacity(0.38)
                                .child(fluent_icon("arrow-left", 14.0, t.text_muted))
                        });
                    if enabled && let Some(cb) = on_back {
                        back_btn = back_btn.on_click(move |ev, win, cx| cb(ev, win, cx));
                    }
                    d.child(back_btn)
                })
                .child(
                    div()
                        .h_full()
                        .px(px(4.0))
                        .window_control_area(WindowControlArea::Drag)
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .when_some(config.icon, |d, ic| {
                            d.child(fluent_icon(ic, 15.0, t.accent))
                        })
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(config.title),
                        )
                        .when_some(config.subtitle, |d, sub| {
                            d.child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.text_muted)
                                    .child(sub),
                            )
                        }),
                ),
        )
        // Flexible native window drag handle spanning the empty middle region
        .child(
            div()
                .flex_1()
                .h_full()
                .min_w(px(24.0))
                .window_control_area(WindowControlArea::Drag),
        )
        .when_some(trailing, |d, tr| {
            d.child(
                div()
                    .h_full()
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(tr),
            )
        })
        .when(caption_buttons, |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .h_full()
                    .child(
                        div()
                            .id("ftb-min")
                            .w(px(46.0))
                            .h_full()
                            .window_control_area(WindowControlArea::Min)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(ctrl_hover))
                            .child(caption_minimize_glyph(fg))
                            .when(!cfg!(target_os = "windows"), |b| {
                                b.on_click(|_, win, _| win.minimize_window())
                            }),
                    )
                    .child(
                        div()
                            .id("ftb-max")
                            .w(px(46.0))
                            .h_full()
                            .window_control_area(WindowControlArea::Max)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(ctrl_hover))
                            .child(caption_maximize_glyph(fg, is_maximized))
                            .when(!cfg!(target_os = "windows"), |b| {
                                b.on_click(|_, win, _| win.zoom_window())
                            }),
                    )
                    .child(
                        div()
                            .id("ftb-close")
                            .group("ftb-close-grp")
                            .w(px(46.0))
                            .h_full()
                            .window_control_area(WindowControlArea::Close)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(close_hover))
                            .child(
                                svg()
                                    .path("icons/x.svg")
                                    .size(px(13.0))
                                    .text_color(fg)
                                    .group_hover("ftb-close-grp", |s| s.text_color(rgb(0xffffff))),
                            )
                            .when(!cfg!(target_os = "windows"), |b| {
                                b.on_click(|_, win, _| win.remove_window())
                            }),
                    ),
            )
        })
}

/// Complete client-drawn frameless Fluent application window shell matching QFluentWidgets
/// `FluentWindow` / `MSFluentWindow`.
///
/// Combines a seamless title bar in `t.bg_window`, an optional side navigation rail flush with the
/// title bar, an inset rounded `t.bg_canvas` content pane, and an optional bottom status bar.
pub fn fluent_frameless_window(
    t: FluentTheme,
    is_maximized: bool,
    title_bar: impl IntoElement,
    sidebar: Option<AnyElement>,
    content: impl IntoElement,
    status_bar: Option<AnyElement>,
) -> Div {
    let has_sidebar = sidebar.is_some();
    let frame_border = if t.is_dark {
        rgba_with_alpha(rgb(0xffffff), 0.10)
    } else {
        rgba_with_alpha(rgb(0x000000), 0.12)
    };

    div()
        .size_full()
        .bg(t.chrome_bg())
        .text_color(t.text_primary)
        .when(!is_maximized, |d| d.border_1().border_color(frame_border))
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(title_bar)
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .flex()
                .flex_row()
                .when_some(sidebar, |d, sb| d.child(sb))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .h_full()
                        .bg(t.canvas_bg())
                        .when(has_sidebar, |d| {
                            d.rounded_tl(px(8.0))
                                .border_t_1()
                                .border_l_1()
                                .border_color(t.border_subtle)
                        })
                        .when(!has_sidebar, |d| {
                            d.border_t_1().border_color(t.border_subtle)
                        })
                        .overflow_hidden()
                        .child(content),
                ),
        )
        .when_some(status_bar, |d, bar| {
            d.child(
                div()
                    .w_full()
                    .h(px(26.0))
                    .px(px(12.0))
                    .bg(t.chrome_bg())
                    .border_t_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(11.0))
                    .text_color(t.text_muted)
                    .child(bar),
            )
        })
}

/// Standard frameless window title bar (`FluentTitleBar` / `MSFluentTitleBar` / `SplitTitleBar`).
pub fn fluent_title_bar(
    t: FluentTheme,
    icon: Option<&'static str>,
    title: impl Into<SharedString>,
    trailing: Option<AnyElement>,
) -> Div {
    div()
        .w_full()
        .h(px(36.0))
        .px(px(12.0))
        .bg(t.bg_window)
        .border_b_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .window_control_area(WindowControlArea::Drag)
                .when_some(icon, |d, ic| d.child(fluent_icon(ic, 15.0, t.accent)))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(title.into()),
                ),
        )
        .child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        )
        .children(trailing)
}

/// Startup splash screen card (`SplashScreen`).
pub fn splash_screen(
    t: FluentTheme,
    icon: &'static str,
    app_name: impl Into<SharedString>,
    status_text: impl Into<SharedString>,
) -> Div {
    div()
        .size_full()
        .bg(t.bg_window)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(14.0))
        .child(fluent_icon(icon, 52.0, t.accent))
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(app_name.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(t.text_muted)
                .child(status_text.into()),
        )
}

/// Standard caption title bar with wired Minimize / Maximize / Close buttons (`FluentTitleBarButton`).
pub fn fluent_title_bar_with_controls(
    t: FluentTheme,
    icon: Option<&'static str>,
    title: impl Into<SharedString>,
    trailing: Option<AnyElement>,
) -> Div {
    let mut cfg = FluentTitleBarConfig::new(title);
    if let Some(ic) = icon {
        cfg = cfg.with_icon(ic);
    }
    fluent_frameless_title_bar(t, false, cfg, None, trailing)
        .border_b_1()
        .border_color(t.border_subtle)
}

/// Window frame container pairing `fluent_title_bar_with_controls` with a flexible body slot (`FramelessWindow`).
pub fn fluent_window_frame(
    t: FluentTheme,
    icon: Option<&'static str>,
    title: impl Into<SharedString>,
    body: impl IntoElement,
) -> Div {
    fluent_frameless_window(
        t,
        false,
        fluent_title_bar_with_controls(t, icon, title, None),
        None,
        body,
        None,
    )
}
