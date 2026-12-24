use super::combo_box::combo_trigger;
use super::line_edit_variants::{line_edit_shell, search_line_edit};
use super::menus::{MenuAction, round_menu};
use crate::common::color::rgba_with_alpha;
use crate::common::theme::FluentTheme;
use gpui::*;

/// Translucent acrylic brush tint configuration (`AcrylicBrush`).
#[derive(Debug, Clone, Copy)]
pub struct AcrylicBrush {
    pub tint_color: Rgba,
    pub opacity: f32,
    pub border_opacity: f32,
}

impl AcrylicBrush {
    pub fn from_theme(t: FluentTheme) -> Self {
        Self {
            tint_color: t.bg_popup,
            opacity: if t.is_dark { 0.80 } else { 0.86 },
            border_opacity: if t.is_dark { 0.14 } else { 0.10 },
        }
    }
}

/// Cross-platform translucent acrylic container (`AcrylicWidget` / `AcrylicLabel`).
pub fn acrylic_widget(t: FluentTheme, brush: AcrylicBrush, content: impl IntoElement) -> Div {
    div()
        .rounded(px(8.0))
        .bg(rgba_with_alpha(brush.tint_color, brush.opacity))
        .border_1()
        .border_color(rgba_with_alpha(t.text_primary, brush.border_opacity))
        .shadow_lg()
        .child(content)
}

/// Acrylic-styled popup flyout shell (`AcrylicFlyout`).
pub fn acrylic_flyout(t: FluentTheme, content: impl IntoElement) -> Div {
    acrylic_widget(
        t,
        AcrylicBrush::from_theme(t),
        div().p(px(12.0)).child(content),
    )
}

/// Acrylic-styled text input container (`AcrylicControl`).
pub fn acrylic_control(t: FluentTheme, content: impl IntoElement) -> Div {
    div()
        .rounded(px(6.0))
        .bg(rgba_with_alpha(
            t.bg_input,
            if t.is_dark { 0.72 } else { 0.82 },
        ))
        .border_1()
        .border_color(rgba_with_alpha(t.text_primary, 0.16))
        .child(content)
}

/// Translucent rounded context menu (`AcrylicMenu` / `AcrylicCheckableMenu` / `AcrylicSystemTrayMenu`).
pub fn acrylic_menu(
    t: FluentTheme,
    id_prefix: &'static str,
    actions: &[MenuAction],
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let brush = AcrylicBrush::from_theme(t);
    round_menu(t, id_prefix, actions, on_select)
        .bg(rgba_with_alpha(brush.tint_color, brush.opacity))
        .border_color(rgba_with_alpha(t.text_primary, brush.border_opacity))
}

/// Translucent combo box trigger (`AcrylicComboBox`).
pub fn acrylic_combo_box(t: FluentTheme, label: impl Into<SharedString>, is_open: bool) -> Div {
    let brush = AcrylicBrush::from_theme(t);
    combo_trigger(t, label, is_open)
        .bg(rgba_with_alpha(brush.tint_color, brush.opacity))
        .border_color(if is_open {
            t.accent
        } else {
            rgba_with_alpha(t.text_primary, brush.border_opacity)
        })
}

/// Translucent single-line text input shell (`AcrylicLineEdit`).
pub fn acrylic_line_edit(
    t: FluentTheme,
    leading_icon: Option<&'static str>,
    input: impl IntoElement,
    trailing: Option<AnyElement>,
) -> Div {
    line_edit_shell(t, leading_icon, input, trailing)
        .bg(rgba_with_alpha(
            t.bg_input,
            if t.is_dark { 0.68 } else { 0.82 },
        ))
        .border_color(rgba_with_alpha(t.text_primary, 0.16))
}

/// Translucent search input shell (`AcrylicSearchLineEdit`).
pub fn acrylic_search_line_edit(
    t: FluentTheme,
    id_clear: impl Into<ElementId>,
    has_text: bool,
    input: impl IntoElement,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    search_line_edit(t, id_clear, has_text, input, on_clear)
        .bg(rgba_with_alpha(
            t.bg_input,
            if t.is_dark { 0.68 } else { 0.82 },
        ))
        .border_color(rgba_with_alpha(t.text_primary, 0.16))
}

/// Translucent tooltip surface (`AcrylicToolTip`).
pub fn acrylic_tool_tip(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    let brush = AcrylicBrush::from_theme(t);
    div()
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(6.0))
        .bg(rgba_with_alpha(
            brush.tint_color,
            (brush.opacity + 0.08).min(0.96),
        ))
        .border_1()
        .border_color(rgba_with_alpha(t.text_primary, brush.border_opacity))
        .shadow_md()
        .text_size(px(11.5))
        .text_color(t.text_primary)
        .child(text.into())
}
