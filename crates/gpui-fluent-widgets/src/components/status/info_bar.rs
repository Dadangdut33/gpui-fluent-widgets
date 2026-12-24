use crate::common::color::{FluentSystemColor, rgba_with_alpha};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Severity tone for `InfoBar` banners.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InfoBarSeverity {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl InfoBarSeverity {
    pub(crate) fn visual(self, t: FluentTheme) -> (&'static str, Rgba, Rgba) {
        match self {
            InfoBarSeverity::Info => (
                "info",
                t.accent,
                rgba_with_alpha(t.accent, if t.is_dark { 0.16 } else { 0.11 }),
            ),
            InfoBarSeverity::Success => (
                "check-circle",
                FluentSystemColor::SuccessForeground.color(t.is_dark),
                FluentSystemColor::SuccessBackground.color(t.is_dark),
            ),
            InfoBarSeverity::Warning => (
                "alert-triangle",
                FluentSystemColor::CautionForeground.color(t.is_dark),
                FluentSystemColor::CautionBackground.color(t.is_dark),
            ),
            InfoBarSeverity::Error => (
                "x-circle",
                FluentSystemColor::CriticalForeground.color(t.is_dark),
                FluentSystemColor::CriticalBackground.color(t.is_dark),
            ),
        }
    }
}

/// Non-blocking banner notification matching `InfoBar` (`INFORMATION`, `SUCCESS`, `WARNING`, `ERROR`).
pub fn info_bar(
    t: FluentTheme,
    severity: InfoBarSeverity,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let (icon, fg, bg) = severity.visual(t);
    div()
        .w_full()
        .px(px(12.0))
        .py(px(10.0))
        .rounded(px(6.0))
        .bg(bg)
        .border_1()
        .border_color(rgba_with_alpha(fg, 0.35))
        .flex()
        .items_start()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.0))
                .flex_1()
                .min_w(px(0.0))
                .child(div().pt(px(2.0)).child(fluent_icon(icon, 16.0, fg)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(title.into()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(t.text_secondary)
                                .child(content.into()),
                        ),
                ),
        )
        .when_some(on_close, |d, close_cb| {
            d.child(
                div()
                    .id("infobar-close")
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.10)))
                    .child(fluent_icon("close", 12.0, t.text_secondary))
                    .on_click(move |ev, win, cx| close_cb(ev, win, cx)),
            )
        })
}

/// Toast notification card with opaque elevated backdrop and optional bottom countdown progress bar.
#[allow(clippy::too_many_arguments)]
pub fn info_bar_toast_card(
    t: FluentTheme,
    id: u64,
    severity: InfoBarSeverity,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    duration_ms: Option<u64>,
    remaining_fraction: Option<f32>,
    show_progress: bool,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let (icon, fg, tint_bg) = severity.visual(t);
    let track_bg = rgba_with_alpha(fg, 0.16);
    let mut card = div()
        .w_full()
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(rgba_with_alpha(fg, 0.42))
        .shadow_lg()
        .overflow_hidden()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .px(px(12.0))
                .py(px(10.0))
                .bg(tint_bg)
                .flex()
                .items_start()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(10.0))
                        .flex_1()
                        .min_w(px(0.0))
                        .child(div().pt(px(2.0)).child(fluent_icon(icon, 16.0, fg)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .flex_1()
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.text_primary)
                                        .child(title.into()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(t.text_secondary)
                                        .child(content.into()),
                                ),
                        ),
                )
                .when_some(on_close, |d, close_cb| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("infobar-toast-close-{id}")))
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.10)))
                            .child(fluent_icon("close", 12.0, t.text_secondary))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(move |ev, win, cx| {
                                cx.stop_propagation();
                                close_cb(ev, win, cx);
                            }),
                    )
                }),
        );

    if show_progress && let Some(dur_ms) = duration_ms {
        let frac = remaining_fraction.unwrap_or(1.0).clamp(0.0, 1.0);
        let anim_bar = div()
            .h_full()
            .bg(fg)
            .with_animation(
                SharedString::from(format!("infobar-timer-{id}")),
                Animation::new(std::time::Duration::from_millis(dur_ms.max(200))),
                move |el, p| {
                    let rem = (1.0 - p).min(frac).max(0.0);
                    el.w(relative(rem))
                },
            );
        card = card.child(
            div()
                .w_full()
                .h(px(3.0))
                .bg(track_bg)
                .overflow_hidden()
                .child(anim_bar),
        );
    }

    card
}
