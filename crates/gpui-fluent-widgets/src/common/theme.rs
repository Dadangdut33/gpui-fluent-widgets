use super::anim::{AnimationPreset, FluentMotion, MaxFps};
use super::color::{ColorTinter, ThemeColorSet, rgba_with_alpha};
use super::skin::FluentSkin;
use super::smooth_scroll::SmoothMode;
use gpui::{Rgba, WindowBackgroundAppearance, rgb, rgba};
use serde::{Deserialize, Serialize};

/// Application theme preference preference mode.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

/// Accent ramp role shade ramp role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeColor {
    Primary,
    Dark1,
    Dark2,
    Dark3,
    Light1,
    Light2,
    Light3,
}

/// Anchor placement for floating `InfoBar` toast notifications.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum InfoBarPosition {
    Top,
    Bottom,
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

impl InfoBarPosition {
    pub const ALL: [Self; 6] = [
        Self::TopRight,
        Self::TopLeft,
        Self::Top,
        Self::BottomRight,
        Self::BottomLeft,
        Self::Bottom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Top => "Top Center",
            Self::Bottom => "Bottom Center",
            Self::TopLeft => "Top Left",
            Self::TopRight => "Top Right",
            Self::BottomLeft => "Bottom Left",
            Self::BottomRight => "Bottom Right",
        }
    }
}

/// Default auto-dismiss timeout (in milliseconds) for in-app toast notifications.
pub const DEFAULT_TOAST_DURATION_MS: u64 = 4000;

/// Global toast notification defaults carried on [`FluentTheme`].
/// Individual toasts can override `position`, `duration_ms`, or `show_progress` per launch.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FluentToastConfig {
    pub position: InfoBarPosition,
    pub duration_ms: Option<u64>,
    pub show_progress: bool,
}

impl Default for FluentToastConfig {
    fn default() -> Self {
        Self {
            position: InfoBarPosition::TopRight,
            duration_ms: Some(DEFAULT_TOAST_DURATION_MS),
            show_progress: true,
        }
    }
}

/// Global scrolling behavior defaults carried on [`FluentTheme`].
/// Individual scrollable components can override `smooth` per widget via `Option<bool>`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FluentScrollConfig {
    /// Whether mouse-wheel scrolling eases smoothly (default `true`).
    pub smooth: bool,
    /// Interpolation curve used when `smooth` is enabled.
    pub mode: SmoothMode,
}

impl Default for FluentScrollConfig {
    fn default() -> Self {
        Self {
            smooth: true,
            mode: SmoothMode::Quadratic,
        }
    }
}

impl FluentScrollConfig {
    /// Resolves whether smooth scrolling should be active given an optional per-component override.
    pub fn resolved_smooth(self, override_smooth: Option<bool>) -> bool {
        let enabled = override_smooth.unwrap_or(self.smooth);
        enabled && self.mode != SmoothMode::NoSmooth
    }
}

/// OS-level window backdrop material integrated into [`FluentTheme`].
///
/// - **Windows 11:** Native DWM `Mica` (`DWMSBT_MAINWINDOW`), `MicaAlt` (`DWMSBT_TABBEDWINDOW`),
///   `Acrylic` (`Blurred`), and `Transparent` via DirectComposition.
/// - **macOS:** `Mica`, `MicaAlt`, and `Acrylic` map to native AppKit `NSVisualEffectView`
///   vibrancy (`WindowBackgroundAppearance::Blurred`); `Transparent` enables alpha transparency.
/// - **Linux (Wayland / X11):** `Mica`, `MicaAlt`, and `Acrylic` map to compositor blur
///   (`WindowBackgroundAppearance::Blurred`, e.g. KDE Plasma KWin blur / Hyprland / Sway);
///   `Transparent` enables per-pixel compositor transparency.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum WindowBackdrop {
    #[default]
    Opaque,
    /// Windows 11 Mica desktop material (macOS Vibrancy / Linux compositor blur fallback).
    Mica,
    /// Windows 11 Mica Alt tabbed material (macOS Vibrancy / Linux compositor blur fallback).
    MicaAlt,
    /// Frosted translucent Acrylic blur (Windows Acrylic / macOS NSVisualEffectView / Linux blur).
    Acrylic,
    /// Plain alpha-transparent compositor window.
    Transparent,
}

impl WindowBackdrop {
    pub const ALL: [Self; 5] = [
        Self::Opaque,
        Self::Mica,
        Self::MicaAlt,
        Self::Acrylic,
        Self::Transparent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Opaque => "Opaque",
            Self::Mica => "Mica",
            Self::MicaAlt => "Mica Alt",
            Self::Acrylic => "Acrylic",
            Self::Transparent => "Transparent",
        }
    }

    pub fn platform_note(self) -> &'static str {
        match self {
            Self::Opaque => "Solid Fluent surface across all operating systems.",
            Self::Mica => {
                "Windows 11 native DWM Mica (maps to AppKit Vibrancy on macOS & compositor blur on Linux DEs)."
            }
            Self::MicaAlt => {
                "Windows 11 native DWM Mica Alt / Tabbed (maps to AppKit Vibrancy on macOS & blur on Linux DEs)."
            }
            Self::Acrylic => {
                "Windows native Acrylic blur, macOS NSVisualEffectView vibrancy, and Linux Wayland/KWin blur."
            }
            Self::Transparent => {
                "Alpha-transparent compositor surface across Windows DirectComposition, macOS, and Linux."
            }
        }
    }

    pub fn is_translucent(self) -> bool {
        !matches!(self, Self::Opaque)
    }

    /// Maps this Fluent backdrop choice to GPUI's native [`WindowBackgroundAppearance`] for the
    /// active platform.
    pub fn to_gpui_appearance(self) -> WindowBackgroundAppearance {
        match self {
            Self::Opaque => WindowBackgroundAppearance::Opaque,
            Self::Mica => {
                #[cfg(target_os = "windows")]
                {
                    WindowBackgroundAppearance::MicaBackdrop
                }
                #[cfg(not(target_os = "windows"))]
                {
                    WindowBackgroundAppearance::Blurred
                }
            }
            Self::MicaAlt => {
                #[cfg(target_os = "windows")]
                {
                    WindowBackgroundAppearance::MicaAltBackdrop
                }
                #[cfg(not(target_os = "windows"))]
                {
                    WindowBackgroundAppearance::Blurred
                }
            }
            Self::Acrylic => WindowBackgroundAppearance::Blurred,
            Self::Transparent => WindowBackgroundAppearance::Transparent,
        }
    }
}

/// Semantic Windows 11 Fluent Design palette & design tokens.
#[derive(Debug, Clone, Copy)]
pub struct FluentTheme {
    pub is_dark: bool,
    pub bg_window: Rgba,
    pub bg_canvas: Rgba,
    pub bg_card: Rgba,
    pub bg_control: Rgba,
    pub bg_control_hover: Rgba,
    pub bg_input: Rgba,
    pub bg_popup: Rgba,
    pub border_subtle: Rgba,
    pub border_control: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_text: Rgba,
    pub success: Rgba,
    pub success_bg: Rgba,
    pub success_border: Rgba,
    pub warning: Rgba,
    pub danger: Rgba,
    /// Integrated Fluent animation configuration carried alongside theme tokens.
    pub motion: FluentMotion,
    /// Global toast notification configuration (position, default timeout, countdown bar).
    pub toast: FluentToastConfig,
    /// Global scroll behavior configuration (smooth scrolling toggle & easing curve).
    pub scroll: FluentScrollConfig,
    /// OS window backdrop material (Opaque, Windows 11 Mica / Mica Alt, Acrylic, Transparent).
    pub backdrop: WindowBackdrop,
}

impl FluentTheme {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark | ThemeMode::System => Self::dark(),
        }
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg_window: rgb(0x202020),
            bg_canvas: rgb(0x272727),
            bg_card: rgb(0x2b2b2b),
            bg_control: rgb(0x323232),
            bg_control_hover: rgb(0x3b3b3b),
            bg_input: rgb(0x242424),
            bg_popup: rgb(0x2c2c2c),
            border_subtle: rgb(0x333333),
            border_control: rgb(0x434343),
            text_primary: rgb(0xf2f2f2),
            text_secondary: rgb(0xc7c7c7),
            text_muted: rgb(0x8c8c8c),
            accent: rgb(0x22d3ee),
            accent_hover: rgb(0x38e2fa),
            accent_text: rgb(0x071318),
            success: rgb(0x4ade80),
            success_bg: rgba(0x22c55e1c),
            success_border: rgba(0x22c55e66),
            warning: rgb(0xfacc15),
            danger: rgb(0xf87171),
            motion: FluentMotion::default(),
            toast: FluentToastConfig::default(),
            scroll: FluentScrollConfig::default(),
            backdrop: WindowBackdrop::Opaque,
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg_window: rgb(0xf3f3f3),
            bg_canvas: rgb(0xfafafa),
            bg_card: rgb(0xffffff),
            bg_control: rgb(0xf4f4f4),
            bg_control_hover: rgb(0xeaeaea),
            bg_input: rgb(0xffffff),
            bg_popup: rgb(0xffffff),
            border_subtle: rgb(0xe2e2e2),
            border_control: rgb(0xd0d0d0),
            text_primary: rgb(0x181818),
            text_secondary: rgb(0x4a4a4a),
            text_muted: rgb(0x737373),
            accent: rgb(0x0078d4),
            accent_hover: rgb(0x106ebe),
            accent_text: rgb(0xffffff),
            success: rgb(0x15803d),
            success_bg: rgba(0x15803d16),
            success_border: rgba(0x15803d55),
            warning: rgb(0xb45309),
            danger: rgb(0xdc2626),
            motion: FluentMotion::default(),
            toast: FluentToastConfig::default(),
            scroll: FluentScrollConfig::default(),
            backdrop: WindowBackdrop::Opaque,
        }
    }

    /// Returns a copy of this theme with a custom accent color ramp applied.
    pub fn with_accent(mut self, accent: Rgba) -> Self {
        let set = ThemeColorSet::from_primary(accent);
        self.accent = set.primary;
        self.accent_hover = if self.is_dark {
            set.light_1
        } else {
            set.dark_1
        };
        self.accent_text = ColorTinter::contrasting_text(self.accent);
        self
    }

    /// Builds a theme directly from a `FluentSkin`.
    pub fn from_skin(skin: FluentSkin) -> Self {
        let base = if skin.is_dark {
            Self::dark()
        } else {
            Self::light()
        };
        Self {
            is_dark: skin.is_dark,
            bg_window: skin.bg_window,
            bg_canvas: skin.bg_canvas,
            bg_card: skin.bg_card,
            bg_control: skin.bg_control,
            bg_control_hover: skin.bg_control_hover,
            bg_input: skin.bg_input,
            bg_popup: skin.bg_popup,
            border_subtle: skin.border_subtle,
            border_control: skin.border_control,
            text_primary: skin.text_primary,
            text_secondary: skin.text_secondary,
            text_muted: skin.text_muted,
            ..base
        }
        .with_accent(skin.accent)
    }

    /// Returns a copy of this theme with custom integrated motion settings.
    pub fn with_motion(mut self, motion: FluentMotion) -> Self {
        self.motion = motion;
        self
    }

    /// Returns a copy of this theme using the given `AnimationPreset`.
    pub fn with_animation_preset(mut self, preset: AnimationPreset) -> Self {
        self.motion = FluentMotion::from_preset(preset);
        self
    }

    /// Returns a copy of this theme with animations disabled.
    pub fn without_animations(mut self) -> Self {
        self.motion = FluentMotion::off();
        self
    }

    /// Returns a copy of this theme with a global frame-rate pacing policy (default: follow monitor).
    pub fn with_max_fps(mut self, max_fps: MaxFps) -> Self {
        self.motion.max_fps = max_fps;
        self
    }

    /// Returns a copy of this theme with custom global toast defaults.
    pub fn with_toast(mut self, toast: FluentToastConfig) -> Self {
        self.toast = toast;
        self
    }

    /// Returns a copy of this theme with a custom default toast anchor position.
    pub fn with_toast_position(mut self, position: InfoBarPosition) -> Self {
        self.toast.position = position;
        self
    }

    /// Returns a copy of this theme with a custom default toast auto-close duration.
    pub fn with_toast_duration(mut self, duration_ms: Option<u64>) -> Self {
        self.toast.duration_ms = duration_ms.map(|ms| ms.max(400));
        self
    }

    /// Returns a copy of this theme toggling the default toast countdown progress bar.
    pub fn with_toast_progress(mut self, show_progress: bool) -> Self {
        self.toast.show_progress = show_progress;
        self
    }

    /// Returns a copy of this theme with custom global scrolling configuration.
    pub fn with_scroll(mut self, scroll: FluentScrollConfig) -> Self {
        self.scroll = scroll;
        self
    }

    /// Returns a copy of this theme with global smooth scrolling enabled or disabled.
    pub fn with_smooth_scroll(mut self, smooth: bool) -> Self {
        self.scroll.smooth = smooth;
        self
    }

    /// Returns a copy of this theme with a specific smooth scrolling easing curve.
    pub fn with_scroll_mode(mut self, mode: SmoothMode) -> Self {
        self.scroll.mode = mode;
        self
    }

    /// Returns a copy of this theme configured with a native OS window backdrop material
    /// (Windows 11 Mica / Mica Alt / Acrylic, macOS Vibrancy, Linux compositor blur).
    pub fn with_backdrop(mut self, backdrop: WindowBackdrop) -> Self {
        self.backdrop = backdrop;
        self
    }

    /// Resolves the window chrome (titlebar, sidebar, status strip) background color, becoming
    /// translucent when [`Self::backdrop`] uses Mica, Mica Alt, Acrylic, or Transparent so the
    /// underlying OS material shines cleanly through.
    pub fn chrome_bg(self) -> Rgba {
        match self.backdrop {
            WindowBackdrop::Opaque => self.bg_window,
            WindowBackdrop::Mica | WindowBackdrop::MicaAlt => {
                #[cfg(target_os = "windows")]
                {
                    // Let Windows 11 DWM Mica / Mica Alt render directly through the chrome
                    rgba(0x00000000)
                }
                #[cfg(not(target_os = "windows"))]
                {
                    rgba_with_alpha(self.bg_window, if self.is_dark { 0.54 } else { 0.64 })
                }
            }
            WindowBackdrop::Acrylic => {
                rgba_with_alpha(self.bg_window, if self.is_dark { 0.58 } else { 0.68 })
            }
            WindowBackdrop::Transparent => {
                rgba_with_alpha(self.bg_window, if self.is_dark { 0.72 } else { 0.80 })
            }
        }
    }

    /// Resolves the main content canvas background color, subtly blending over translucent
    /// window backdrops while preserving crisp typography contrast.
    pub fn canvas_bg(self) -> Rgba {
        match self.backdrop {
            WindowBackdrop::Opaque => self.bg_canvas,
            WindowBackdrop::Mica | WindowBackdrop::MicaAlt => {
                rgba_with_alpha(self.bg_canvas, if self.is_dark { 0.72 } else { 0.78 })
            }
            WindowBackdrop::Acrylic => {
                rgba_with_alpha(self.bg_canvas, if self.is_dark { 0.74 } else { 0.80 })
            }
            WindowBackdrop::Transparent => {
                rgba_with_alpha(self.bg_canvas, if self.is_dark { 0.80 } else { 0.86 })
            }
        }
    }

    /// Resolves a shade along the active accent ramp.
    pub fn theme_color(self, role: ThemeColor) -> Rgba {
        let ramp = ThemeColorSet::from_primary(self.accent);
        match role {
            ThemeColor::Primary => ramp.primary,
            ThemeColor::Dark1 => ramp.dark_1,
            ThemeColor::Dark2 => ramp.dark_2,
            ThemeColor::Dark3 => ramp.dark_3,
            ThemeColor::Light1 => ramp.light_1,
            ThemeColor::Light2 => ramp.light_2,
            ThemeColor::Light3 => ramp.light_3,
        }
    }
}
