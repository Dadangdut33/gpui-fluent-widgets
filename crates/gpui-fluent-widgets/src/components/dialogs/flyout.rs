use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Flyout animation direction descriptor (`FlyoutAnimationType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlyoutAnimationType {
    PullUp,
    #[default]
    DropDown,
    SlideLeft,
    SlideRight,
    FadeIn,
    None,
}

/// Lightweight contextual flyout surface (`Flyout` — compact action card without a directional tail).
pub fn flyout_view_closable(
    t: FluentTheme,
    icon: Option<&'static str>,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    action: Option<AnyElement>,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    div()
        .w(px(284.0))
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .when_some(icon, |d, ic| d.child(fluent_icon(ic, 14.0, t.accent)))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(title.into()),
                        ),
                )
                .when_some(on_close, |d, cb| {
                    d.child(
                        div()
                            .id("flyout-close")
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(t.bg_control_hover))
                            .child(fluent_icon("close", 12.0, t.text_muted))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |ev, w, cx| {
                                cx.stop_propagation();
                                cb(ev, w, cx);
                            }),
                    )
                }),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(t.text_secondary)
                .child(content.into()),
        )
        .children(action)
}

/// Lightweight contextual flyout surface without a close button.
pub fn flyout_view(
    t: FluentTheme,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    action: Option<AnyElement>,
) -> Div {
    flyout_view_closable(t, None, title, content, action, None)
}
