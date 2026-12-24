use crate::common::color::{ColorTinter, rgba_with_alpha};
use crate::common::font::{FluentTypeRole, text_with_role};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::sync::Arc;

pub fn caption_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    text_with_role(t, FluentTypeRole::Caption, text)
}
pub fn body_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    text_with_role(t, FluentTypeRole::Body, text)
}
pub fn strong_body_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    text_with_role(t, FluentTypeRole::StrongBody, text)
}
pub fn subtitle_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    text_with_role(t, FluentTypeRole::Subtitle, text)
}
pub fn title_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    text_with_role(t, FluentTypeRole::Title, text)
}
pub fn large_title_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    text_with_role(t, FluentTypeRole::LargeTitle, text)
}
pub fn display_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    text_with_role(t, FluentTypeRole::Display, text)
}

/// Clickable hyperlink text label (`HyperlinkLabel`).
pub fn hyperlink_label(
    t: FluentTheme,
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    url: impl Into<String>,
) -> Stateful<Div> {
    let url = url.into();
    div()
        .id(id)
        .text_xs()
        .text_color(t.accent)
        .underline()
        .cursor_pointer()
        .hover(move |s| s.text_color(t.accent_hover))
        .child(text.into())
        .on_click(move |_, _, _| {
            let _ = open::that(&url);
        })
}

/// Anti-aliased image display container with rounded corners (`ImageLabel`).
pub fn image_label(
    image: Option<Arc<Image>>,
    width_px: f32,
    height_px: f32,
    radius_px: f32,
    t: FluentTheme,
) -> Div {
    div()
        .w(px(width_px))
        .h(px(height_px))
        .rounded(px(radius_px))
        .overflow_hidden()
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .justify_center()
        .when_some(image, |d, img_data| {
            d.child(img(img_data).size_full().object_fit(ObjectFit::Cover))
        })
        .when(width_px >= 24.0 && height_px >= 24.0, |d| d)
}

/// Circular profile avatar with image or automatic initials fallback (`AvatarWidget`).
pub fn avatar_widget(
    t: FluentTheme,
    name: &str,
    image: Option<Arc<Image>>,
    diameter_px: f32,
) -> Div {
    let initial: String = name
        .trim()
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".into());
    div()
        .w(px(diameter_px))
        .h(px(diameter_px))
        .rounded(px(999.0))
        .overflow_hidden()
        .bg(rgba_with_alpha(t.accent, 0.22))
        .border_1()
        .border_color(rgba_with_alpha(t.accent, 0.45))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .when_some(image.clone(), |d, img_data| {
            d.child(img(img_data).size_full().object_fit(ObjectFit::Cover))
        })
        .when(image.is_none(), |d| {
            d.text_size(px((diameter_px * 0.42).max(10.0)))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if t.is_dark {
                    t.accent
                } else {
                    ColorTinter::shade(t.accent, 0.15)
                })
                .child(initial)
        })
}

/// Interactive avatar slot with edit overlay with an edit overlay badge.
pub fn avatar_picker(
    t: FluentTheme,
    id: impl Into<ElementId>,
    name: &str,
    image: Option<Arc<Image>>,
    diameter_px: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .w(px(diameter_px))
        .h(px(diameter_px))
        .rounded(px(999.0))
        .cursor_pointer()
        .child(avatar_widget(t, name, image, diameter_px))
        .child(
            div()
                .absolute()
                .right(px(0.0))
                .bottom(px(0.0))
                .w(px((diameter_px * 0.34).max(18.0)))
                .h(px((diameter_px * 0.34).max(18.0)))
                .rounded(px(999.0))
                .bg(t.accent)
                .border_1()
                .border_color(t.bg_card)
                .flex()
                .items_center()
                .justify_center()
                .child(fluent_icon(
                    "edit",
                    (diameter_px * 0.18).max(10.0),
                    t.accent_text,
                )),
        )
        .on_click(on_click)
}

/// Image cropper preview frame with circular or rectangular mask guide (`ImageCropper`).
pub fn image_cropper_frame(
    t: FluentTheme,
    image: Option<Arc<Image>>,
    size_px: f32,
    circular: bool,
) -> Div {
    let radius = if circular { size_px } else { 8.0 };
    div()
        .relative()
        .w(px(size_px))
        .h(px(size_px))
        .rounded(px(8.0))
        .overflow_hidden()
        .bg(rgb(0x111111))
        .flex()
        .items_center()
        .justify_center()
        .when_some(image, |d, img_data| {
            d.child(img(img_data).size_full().object_fit(ObjectFit::Cover))
        })
        .child(
            div()
                .absolute()
                .inset(px(14.0))
                .rounded(px(radius))
                .border_2()
                .border_color(t.accent),
        )
}
