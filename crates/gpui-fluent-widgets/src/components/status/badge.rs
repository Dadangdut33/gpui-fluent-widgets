use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::*;

/// Level tint for `InfoBadge` / `DotInfoBadge` / `IconInfoBadge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InfoBadgeLevel {
    #[default]
    Attention,
    Info,
    Success,
    Warning,
    Error,
}

impl InfoBadgeLevel {
    fn color(self, t: FluentTheme) -> Rgba {
        match self {
            Self::Attention => t.accent,
            Self::Info => rgb(0x3b82f6),
            Self::Success => t.success,
            Self::Warning => t.warning,
            Self::Error => t.danger,
        }
    }
}

/// Numeric or text notification badge (`InfoBadge`).
pub fn info_badge(t: FluentTheme, level: InfoBadgeLevel, text: impl Into<SharedString>) -> Div {
    let bg = level.color(t);
    let fg = if t.is_dark && matches!(level, InfoBadgeLevel::Attention | InfoBadgeLevel::Warning) {
        rgb(0x111111)
    } else {
        rgb(0xffffff)
    };
    div()
        .h(px(18.0))
        .min_w(px(18.0))
        .px(px(6.0))
        .rounded(px(999.0))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(10.0))
        .font_weight(FontWeight::BOLD)
        .text_color(fg)
        .child(text.into())
}

/// Compact indicator dot (`DotInfoBadge`).
pub fn dot_info_badge(t: FluentTheme, level: InfoBadgeLevel, size_px: f32) -> Div {
    div()
        .w(px(size_px))
        .h(px(size_px))
        .rounded(px(999.0))
        .bg(level.color(t))
        .flex_shrink_0()
}

/// Circular icon badge (`IconInfoBadge`).
pub fn icon_info_badge(t: FluentTheme, level: InfoBadgeLevel, icon: &str, size_px: f32) -> Div {
    div()
        .w(px(size_px))
        .h(px(size_px))
        .rounded(px(999.0))
        .bg(level.color(t))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(fluent_icon(icon, (size_px * 0.56).max(9.0), rgb(0xffffff)))
}

/// Anchor placement for `InfoBadgeManager` / `info_badge_overlay`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InfoBadgePosition {
    #[default]
    TopRight,
    BottomRight,
    Right,
    TopLeft,
    BottomLeft,
    Left,
}

/// Positions an `InfoBadge` / `DotInfoBadge` over a target element (`InfoBadgeManager`).
pub fn info_badge_overlay(
    target: impl IntoElement,
    badge: impl IntoElement,
    position: InfoBadgePosition,
) -> Div {
    let badge_wrap = match position {
        InfoBadgePosition::TopRight => div().absolute().top(px(-4.0)).right(px(-4.0)),
        InfoBadgePosition::BottomRight => div().absolute().bottom(px(-4.0)).right(px(-4.0)),
        InfoBadgePosition::Right => div().absolute().right(px(-6.0)).top(px(6.0)),
        InfoBadgePosition::TopLeft => div().absolute().top(px(-4.0)).left(px(-4.0)),
        InfoBadgePosition::BottomLeft => div().absolute().bottom(px(-4.0)).left(px(-4.0)),
        InfoBadgePosition::Left => div().absolute().left(px(-6.0)).top(px(6.0)),
    };
    div()
        .relative()
        .child(target)
        .child(badge_wrap.child(badge))
}
