use super::theme::{FluentTheme, ThemeMode};
use gpui::{Window, WindowAppearance};

/// Reads the live OS/window appearance into a concrete `ThemeMode` (`SystemThemeListener`).
pub fn system_theme_mode(window: &Window) -> ThemeMode {
    match window.appearance() {
        WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeMode::Light,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
    }
}

/// Resolves `ThemeMode::System` using the active GPUI window's appearance.
pub fn resolve_theme_mode(preference: ThemeMode, window: &Window) -> ThemeMode {
    match preference {
        ThemeMode::System => system_theme_mode(window),
        other => other,
    }
}

/// Builds a `FluentTheme` resolving `ThemeMode::System` against the live window appearance.
pub fn theme_for_window(preference: ThemeMode, window: &Window) -> FluentTheme {
    FluentTheme::from_mode(resolve_theme_mode(preference, window))
}
