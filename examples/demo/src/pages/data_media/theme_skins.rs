use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 13. THEME, SKINS, MOTION & GLOBAL TOAST SETTINGS PAGE
// ===========================================================================
pub(crate) fn render_theme_skins_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// Unified global theme + backdrop + motion + max FPS + scroll + toast configuration
let theme = FluentTheme::from_skin(FluentSkinSet::{:?}.skin())
    .with_backdrop(WindowBackdrop::{:?})
    .with_motion(FluentMotion::from_preset(AnimationPreset::{:?}).with_max_fps(MaxFps::{:?}))
    .with_scroll(FluentScrollConfig {{
        smooth: {},
        mode: SmoothMode::{:?},
    }})
    .with_toast(FluentToastConfig {{
        position: InfoBarPosition::{:?},
        duration_ms: {:?},
        show_progress: {},
    }});

// Apply native Windows 11 Mica / Acrylic, macOS Vibrancy, or Linux compositor blur:
apply_window_backdrop(window, theme);"#,
        app.skin,
        app.window_backdrop,
        app.motion_preset,
        app.max_fps,
        app.smooth_scroll_enabled,
        app.smooth_scroll_mode,
        app.toast_pos,
        app.toast_auto_close.then_some(app.toast_duration_ms),
        app.toast_show_progress
    );

    let typical_code = r#"// Observe system appearance changes and build a single Copy FluentTheme:
cx.observe_window_appearance(window, |this, win, cx| {
    this.system_is_dark = system_theme_mode(win) == ThemeMode::Dark;
    cx.notify();
});

let theme = FluentTheme::from_mode(resolved_mode)
    .with_accent(rgb(0x0078d4))
    .with_animation_preset(AnimationPreset::Standard)
    .with_toast_position(InfoBarPosition::TopRight);"#;

    let mode_id = match app.theme_mode {
        ThemeMode::System => "sys",
        ThemeMode::Dark => "dark",
        ThemeMode::Light => "light",
    };

    let toast_pos_id = match app.toast_pos {
        InfoBarPosition::TopLeft => "tl",
        InfoBarPosition::Top => "top",
        InfoBarPosition::BottomLeft => "bl",
        InfoBarPosition::Bottom => "bot",
        InfoBarPosition::BottomRight => "br",
        InfoBarPosition::TopRight => "tr",
    };

    let preview = stack()
        .gap(SpacingSize::Md)
        .child(setting_card(
            t,
            "sun",
            "Theme Mode (Follow System / Dark / Light)",
            format!(
                "System appearance: {} • Active theme: {}",
                if app.system_is_dark { "Dark" } else { "Light" },
                if t.is_dark { "Dark" } else { "Light" }
            ),
            exclusive_lite_filter(
                t,
                "th-mode",
                &[("sys", "Follow System"), ("dark", "Dark"), ("light", "Light")],
                mode_id,
                cx.listener(|this, v: &String, win, cx| {
                    this.theme_mode = match v.as_str() {
                        "dark" => ThemeMode::Dark,
                        "light" => ThemeMode::Light,
                        _ => ThemeMode::System,
                    };
                    let next_t = this.theme();
                    apply_window_backdrop(win, next_t);
                    this.sync_theme_to_inputs(cx);
                    cx.notify();
                }),
            ),
        ))
        .child(setting_card(
            t,
            "palette",
            "Built-in Skin Palette",
            "Switch skin sets across the entire application live",
            exclusive_lite_filter(
                t,
                "th-skin",
                &[
                    ("def", "Default"),
                    ("nord", "Nord"),
                    ("sol", "Solarized"),
                    ("oce", "Ocean/Celadon"),
                    ("gld", "Gold/Paper"),
                ],
                match app.skin {
                    FluentSkinSet::NordDark | FluentSkinSet::NordLight => "nord",
                    FluentSkinSet::SolarizedDark | FluentSkinSet::SolarizedLight => "sol",
                    FluentSkinSet::DeepOcean | FluentSkinSet::Celadon => "oce",
                    FluentSkinSet::DarkGold | FluentSkinSet::PaperInk => "gld",
                    _ => "def",
                },
                cx.listener(|this, v: &String, _, cx| {
                    let dark = this.effective_is_dark();
                    this.skin = match (v.as_str(), dark) {
                        ("nord", true) => FluentSkinSet::NordDark,
                        ("nord", false) => FluentSkinSet::NordLight,
                        ("sol", true) => FluentSkinSet::SolarizedDark,
                        ("sol", false) => FluentSkinSet::SolarizedLight,
                        ("oce", true) => FluentSkinSet::DeepOcean,
                        ("oce", false) => FluentSkinSet::Celadon,
                        ("gld", true) => FluentSkinSet::DarkGold,
                        ("gld", false) => FluentSkinSet::PaperInk,
                        (_, true) => FluentSkinSet::DefaultDark,
                        (_, false) => FluentSkinSet::DefaultLight,
                    };
                    this.sync_theme_to_inputs(cx);
                    cx.notify();
                }),
            ),
        ))
        .child(setting_card(
            t,
            "layers",
            "Window Backdrop Material (Mica / Acrylic / Vibrancy)",
            app.window_backdrop.platform_note(),
            exclusive_lite_filter(
                t,
                "th-bdrop",
                &[
                    ("opq", "Opaque"),
                    ("mica", "Mica"),
                    ("malt", "Mica Alt"),
                    ("acr", "Acrylic"),
                    ("trn", "Transparent"),
                ],
                match app.window_backdrop {
                    WindowBackdrop::Mica => "mica",
                    WindowBackdrop::MicaAlt => "malt",
                    WindowBackdrop::Acrylic => "acr",
                    WindowBackdrop::Transparent => "trn",
                    WindowBackdrop::Opaque => "opq",
                },
                cx.listener(|this, v: &String, win, cx| {
                    this.window_backdrop = match v.as_str() {
                        "mica" => WindowBackdrop::Mica,
                        "malt" => WindowBackdrop::MicaAlt,
                        "acr" => WindowBackdrop::Acrylic,
                        "trn" => WindowBackdrop::Transparent,
                        _ => WindowBackdrop::Opaque,
                    };
                    let next_t = this.theme();
                    apply_window_backdrop(win, next_t);
                    this.sync_theme_to_inputs(cx);
                    cx.notify();
                }),
            ),
        ))
        .child(setting_card(
            t,
            "sparkles",
            "Integrated Animation Preset (t.motion)",
            "Controls spring physics and easing durations globally across all components",
            exclusive_lite_filter(
                t,
                "th-mot",
                &[
                    ("std", "Standard"),
                    ("snp", "Snappy"),
                    ("smth", "Smooth"),
                    ("off", "Off"),
                ],
                match app.motion_preset {
                    AnimationPreset::Snappy => "snp",
                    AnimationPreset::Smooth => "smth",
                    AnimationPreset::Off => "off",
                    AnimationPreset::Standard => "std",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.motion_preset = match v.as_str() {
                        "snp" => AnimationPreset::Snappy,
                        "smth" => AnimationPreset::Smooth,
                        "off" => AnimationPreset::Off,
                        _ => AnimationPreset::Standard,
                    };
                    this.sync_theme_to_inputs(cx);
                    cx.notify();
                }),
            ),
        ))
        .child(setting_card(
            t,
            "gauge",
            "Global Max Frame Rate (t.motion.max_fps)",
            format!(
                "Active policy: {} • Detected monitor refresh rate: {} Hz (never locked to 120fps)",
                app.max_fps.label(),
                detect_monitor_refresh_hz()
            ),
            exclusive_lite_filter(
                t,
                "th-fps",
                &[
                    ("mon", "Follow Monitor"),
                    ("60", "60"),
                    ("120", "120"),
                    ("144", "144"),
                    ("240", "240"),
                    ("unc", "Uncapped"),
                ],
                match app.max_fps {
                    MaxFps::FollowMonitor => "mon",
                    MaxFps::Custom(60) => "60",
                    MaxFps::Custom(120) => "120",
                    MaxFps::Custom(144) => "144",
                    MaxFps::Custom(240) => "240",
                    MaxFps::Uncapped => "unc",
                    MaxFps::Custom(_) => "mon",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.max_fps = match v.as_str() {
                        "60" => MaxFps::Custom(60),
                        "120" => MaxFps::Custom(120),
                        "144" => MaxFps::Custom(144),
                        "240" => MaxFps::Custom(240),
                        "unc" => MaxFps::Uncapped,
                        _ => MaxFps::FollowMonitor,
                    };
                    this.sync_theme_to_inputs(cx);
                    cx.notify();
                }),
            ),
        ))
        .child(setting_card(
            t,
            "sliders",
            "Global Smooth Scrolling (t.scroll)",
            "Controls eased mouse-wheel scrolling globally across scroll areas, lists, tables, and sidebars (components can override individually)",
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(switch_button(
                    t,
                    "th-smscr-sw",
                    app.smooth_scroll_enabled,
                    "Smooth",
                    "Instant",
                    IndicatorPosition::Left,
                    cx.listener(|this, _, _, cx| {
                        this.smooth_scroll_enabled = !this.smooth_scroll_enabled;
                        this.sync_theme_to_inputs(cx);
                        cx.notify();
                    }),
                ))
                .child(exclusive_lite_filter(
                    t,
                    "th-smmode",
                    &[("quad", "Quadratic"), ("cos", "Cosine"), ("lin", "Linear")],
                    match app.smooth_scroll_mode {
                        SmoothMode::Cosine => "cos",
                        SmoothMode::Linear => "lin",
                        _ => "quad",
                    },
                    cx.listener(|this, v: &String, _, cx| {
                        this.smooth_scroll_mode = match v.as_str() {
                            "cos" => SmoothMode::Cosine,
                            "lin" => SmoothMode::Linear,
                            _ => SmoothMode::Quadratic,
                        };
                        this.sync_theme_to_inputs(cx);
                        cx.notify();
                    }),
                )),
        ))
        .child(setting_card(
            t,
            "sidebar",
            "Scrollable Sidebar Navigation",
            "Toggle whether the navigation panel's middle section scrolls vertically when groups expand",
            switch_button(
                t,
                "th-sbscr-sw",
                app.sidebar_scrollable,
                "On",
                "Off",
                IndicatorPosition::Left,
                cx.listener(|this, _, _, cx| {
                    this.sidebar_scrollable = !this.sidebar_scrollable;
                    cx.notify();
                }),
            ),
        ))
        .child(setting_card(
            t,
            "bell",
            "Global Toast Position (t.toast.position)",
            "Default screen corner for all toasts (individual toasts can still override this per launch)",
            exclusive_lite_filter(
                t,
                "th-tpos",
                &[
                    ("tl", "TopL"),
                    ("top", "Top"),
                    ("tr", "TopR"),
                    ("bl", "BotL"),
                    ("bot", "Bot"),
                    ("br", "BotR"),
                ],
                toast_pos_id,
                cx.listener(|this, v: &String, _, cx| {
                    this.toast_pos = match v.as_str() {
                        "tl" => InfoBarPosition::TopLeft,
                        "top" => InfoBarPosition::Top,
                        "bl" => InfoBarPosition::BottomLeft,
                        "bot" => InfoBarPosition::Bottom,
                        "br" => InfoBarPosition::BottomRight,
                        _ => InfoBarPosition::TopRight,
                    };
                    let lbl = this.toast_pos.label();
                    this.push_toast(
                        InfoBarSeverity::Info,
                        "Global Toast Position Updated",
                        format!("Default toasts now appear at {lbl}."),
                        cx,
                    );
                }),
            ),
        ))
        .build();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "SETTINGS",
            "Theme, Skins, Motion & Toast Defaults",
            "Unified `FluentTheme` token engine syncing Follow System / Dark / Light, custom accent colors, skin presets, integrated `FluentMotion`, and global `FluentToastConfig`.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "st-theme",
                title: "FluentTheme + FluentSkinSet + FluentMotion + FluentToastConfig",
                qt_equiv: "qconfig / setTheme / setThemeColor",
                summary: "Every component reads palette colors, animation physics, and global toast defaults from a single Copy `FluentTheme` value.",
                props: &[
                    PropDoc::new("ThemeMode", "System | Dark | Light", "System", "Automatically tracks system appearance via `observe_window_appearance`."),
                    PropDoc::new("FluentMotion", "struct", "Standard", "Integrated animation speed, spring stiffness, and reduced-motion accessibility."),
                    PropDoc::new("FluentToastConfig", "struct", "TopRight / 4s", "Global default toast position, timeout, and countdown progress bar."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_window", t.bg_window, "Window chrome"),
                    StyleTokenDoc::color("t.bg_canvas", t.bg_canvas, "Page canvas"),
                    StyleTokenDoc::color("t.bg_card", t.bg_card, "Card surface"),
                    StyleTokenDoc::color("t.accent", t.accent, "Global brand accent"),
                    StyleTokenDoc::motion("t.motion", "Global spring & easing configuration"),
                ],
                style_notes: &["Switching between Dark, Light, and Follow System preserves your chosen skin family and global toast defaults."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
