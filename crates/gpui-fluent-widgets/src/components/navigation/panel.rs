use crate::common::color::rgba_with_alpha;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Display mode for `NavigationPanel` / `NavigationInterface`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavigationDisplayMode {
    Minimal,
    Compact,
    #[default]
    Expand,
    Menu,
}

/// Compact-mode hover flyout menu listing child navigation routes (`NavigationFlyoutMenu`).
pub fn navigation_flyout_menu(
    t: FluentTheme,
    id_prefix: &'static str,
    title: impl Into<SharedString>,
    items: &[(&str, &str)],
    active_route: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut box_div = div()
        .min_w(px(176.0))
        .p(px(6.0))
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .px(px(8.0))
                .py(px(4.0))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child(title.into()),
        );
    for (idx, (key, label)) in items.iter().enumerate() {
        let active = *key == active_route;
        let k_owned = (*key).to_string();
        let cb_c = Rc::clone(&cb);
        box_div = box_div.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-fly-{idx}")))
                .px(px(8.0))
                .py(px(6.0))
                .rounded(px(4.0))
                .text_xs()
                .cursor_pointer()
                .when(active, |d| d.bg(t.bg_control_hover).text_color(t.accent))
                .when(!active, |d| {
                    d.text_color(t.text_primary)
                        .hover(move |s| s.bg(t.bg_control_hover))
                })
                .child((*label).to_string())
                .on_click(move |_, w, cx| cb_c(&k_owned, w, cx)),
        );
    }
    box_div
}

/// Compact user profile card for side navigation footers (`NavigationUserCard`).
pub fn navigation_user_card(
    t: FluentTheme,
    name: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    expanded: bool,
) -> Div {
    let name = name.into();
    let initial: String = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "U".into());
    div()
        .px(px(8.0))
        .py(px(6.0))
        .rounded(px(6.0))
        .flex()
        .items_center()
        .gap(px(9.0))
        .when(!expanded, |d| d.justify_center())
        .hover(move |s| s.bg(t.bg_control_hover))
        .child(
            div()
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(999.0))
                .bg(rgba_with_alpha(t.accent, 0.22))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(t.accent)
                .flex_shrink_0()
                .child(initial),
        )
        .when(expanded, |d| {
            d.child(
                div()
                    .flex()
                    .flex_col()
                    .min_w(px(0.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .truncate()
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(t.text_muted)
                            .truncate()
                            .child(subtitle.into()),
                    ),
            )
        })
}
