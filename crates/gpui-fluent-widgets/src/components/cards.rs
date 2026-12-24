use crate::common::theme::FluentTheme;
use gpui::*;

/// Subtle rounded group container card (`CardWidget` / `SimpleCardWidget`).
pub fn group_box(t: FluentTheme) -> Div {
    div()
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .rounded(px(6.0))
        .p(px(14.0))
}

/// Clickable Fluent card surface (`CardWidget`).
pub fn card_widget(
    t: FluentTheme,
    id: impl Into<ElementId>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    group_box(t)
        .id(id)
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control).border_color(t.border_control))
        .active(|s| s.opacity(0.90))
        .on_click(on_click)
}

/// Simple static Fluent card (`SimpleCardWidget`).
pub fn simple_card_widget(t: FluentTheme) -> Div {
    group_box(t)
}

/// Elevated Fluent card with depth shadow (`ElevatedCardWidget`).
pub fn elevated_card_widget(t: FluentTheme) -> Div {
    group_box(t).shadow_md().hover(move |s| s.shadow_lg())
}

/// Horizontal divider tailored for card interiors (`CardSeparator`).
pub fn card_separator(t: FluentTheme) -> Div {
    div().w_full().h(px(1.0)).bg(t.border_subtle)
}

/// Card with integrated header title row and body (`HeaderCardWidget`).
pub fn header_card_widget(
    t: FluentTheme,
    title: impl Into<SharedString>,
    body: impl IntoElement,
) -> Div {
    div()
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .rounded(px(6.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.0))
                .py(px(10.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(title.into()),
        )
        .child(div().p(px(14.0)).child(body))
}

/// Grouped header card with optional right-side header action (`GroupHeaderCardWidget`).
pub fn group_header_card_widget(
    t: FluentTheme,
    title: impl Into<SharedString>,
    header_action: Option<AnyElement>,
    rows: Vec<AnyElement>,
) -> Div {
    let mut card = div()
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .rounded(px(6.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(14.0))
                .py(px(10.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .children(header_action),
        );
    let len = rows.len();
    for (i, row) in rows.into_iter().enumerate() {
        let mut r = div().px(px(14.0)).py(px(10.0));
        if i + 1 < len {
            r = r.border_b_1().border_color(t.border_subtle);
        }
        card = card.child(r.child(row));
    }
    card
}

/// Small pill status badge.
pub fn badge(bg_color: Rgba, fg_color: Rgba, label: impl Into<SharedString>) -> Div {
    div()
        .px(px(7.0))
        .py(px(2.0))
        .rounded(px(999.0))
        .bg(bg_color)
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg_color)
        .child(label.into())
}

/// Uppercase subtle section label.
pub fn section_label(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    div()
        .px(px(8.0))
        .pt(px(10.0))
        .pb(px(3.0))
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text_muted)
        .child(text.into())
}
