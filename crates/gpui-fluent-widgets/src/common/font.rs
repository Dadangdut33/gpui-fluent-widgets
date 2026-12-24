use super::theme::FluentTheme;
use gpui::*;

struct InterfaceFont {
    requested: String,
    family: SharedString,
}

impl Global for InterfaceFont {}

/// Returns the active global UI font family name (defaults to `.SystemUIFont`).
pub fn interface_font(cx: &App) -> SharedString {
    cx.try_global::<InterfaceFont>()
        .map(|f| f.family.clone())
        .unwrap_or_else(|| ".SystemUIFont".into())
}

/// Synchronizes the global UI font family when the user picks a custom installed font.
pub fn sync_interface_font(requested: String, window: &Window, cx: &mut App) {
    if cx
        .try_global::<InterfaceFont>()
        .is_some_and(|font| font.requested == requested)
    {
        return;
    }
    let family =
        if !requested.is_empty() && window.text_system().all_font_names().contains(&requested) {
            requested.clone().into()
        } else {
            ".SystemUIFont".into()
        };
    cx.set_global(InterfaceFont { requested, family });
    cx.refresh_windows();
}

/// Windows 11 Fluent Design typography ramp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluentTypeRole {
    Caption,
    Body,
    StrongBody,
    Subtitle,
    Title,
    LargeTitle,
    Display,
}

/// Builds a text element styled with the requested Fluent typography role.
pub fn text_with_role(t: FluentTheme, role: FluentTypeRole, text: impl Into<SharedString>) -> Div {
    let (size, weight, color) = match role {
        FluentTypeRole::Caption => (12.0, FontWeight::NORMAL, t.text_muted),
        FluentTypeRole::Body => (14.0, FontWeight::NORMAL, t.text_primary),
        FluentTypeRole::StrongBody => (14.0, FontWeight::SEMIBOLD, t.text_primary),
        FluentTypeRole::Subtitle => (20.0, FontWeight::SEMIBOLD, t.text_primary),
        FluentTypeRole::Title => (28.0, FontWeight::SEMIBOLD, t.text_primary),
        FluentTypeRole::LargeTitle => (40.0, FontWeight::SEMIBOLD, t.text_primary),
        FluentTypeRole::Display => (56.0, FontWeight::BOLD, t.text_primary),
    };
    div()
        .text_size(px(size))
        .font_weight(weight)
        .text_color(color)
        .child(text.into())
}
