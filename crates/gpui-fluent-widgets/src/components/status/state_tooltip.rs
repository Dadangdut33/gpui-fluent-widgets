use super::progress::{
    indeterminate_progress_bar_animated, indeterminate_progress_ring_animated, progress_ring,
};
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Floating background-task progress status pill (`StateToolTip`).
///
/// Displays a live animated spinning progress ring and indeterminate progress strip while a
/// background task is running, then transitions to a green completion checkmark when `completed`
/// becomes `true`. For determinate percentage progress, use [`state_tool_tip_with_progress`].
pub fn state_tool_tip(
    t: FluentTheme,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    completed: bool,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    state_tool_tip_with_progress(
        t,
        "state-tooltip",
        title,
        content,
        None,
        completed,
        on_close,
    )
}

/// Floating background-task progress card supporting both indeterminate spinning and determinate
/// percentage progress (`StateToolTip`).
///
/// - `completed == false`, `progress == None`: animated spinning ring + sweeping bottom bar
/// - `completed == false`, `progress == Some(0.0..=1.0)`: radial progress ring + `%` badge + bottom bar
/// - `completed == true`: green check-circle emblem + `"Done"` badge + solid completion bar
#[allow(clippy::too_many_arguments)]
pub fn state_tool_tip_with_progress(
    t: FluentTheme,
    id_prefix: &'static str,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    progress: Option<f32>,
    completed: bool,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let accent_col = if completed { t.success } else { t.accent };
    let clamped_pct = progress.map(|p| p.clamp(0.0, 1.0));

    let leading: AnyElement = if completed {
        div()
            .w(px(24.0))
            .h(px(24.0))
            .rounded(px(999.0))
            .bg(rgba_with_alpha(t.success, 0.16))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .child(fluent_icon("check-circle", 15.0, t.success))
            .into_any_element()
    } else if let Some(frac) = clamped_pct {
        progress_ring(t, frac, 24.0, 2.8)
            .flex_shrink_0()
            .into_any_element()
    } else {
        indeterminate_progress_ring_animated(
            t,
            SharedString::from(format!("{id_prefix}-ring")),
            true,
            24.0,
            2.8,
        )
        .flex_shrink_0()
        .into_any_element()
    };

    let status_badge: Option<AnyElement> = if completed {
        Some(
            div()
                .px(px(6.0))
                .py(px(1.5))
                .rounded(px(999.0))
                .bg(rgba_with_alpha(t.success, 0.16))
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.success)
                .child("Done")
                .into_any_element(),
        )
    } else {
        clamped_pct.map(|frac| {
            div()
                .px(px(6.0))
                .py(px(1.5))
                .rounded(px(999.0))
                .bg(rgba_with_alpha(t.accent, 0.14))
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.accent)
                .child(format!("{}%", (frac * 100.0).round() as i32))
                .into_any_element()
        })
    };

    let bottom_progress: AnyElement = if completed {
        div()
            .w_full()
            .h(px(3.0))
            .bg(t.success)
            .into_any_element()
    } else if let Some(frac) = clamped_pct {
        div()
            .w_full()
            .h(px(3.0))
            .bg(rgba_with_alpha(t.accent, 0.16))
            .overflow_hidden()
            .child(div().h_full().w(relative(frac)).bg(t.accent))
            .into_any_element()
    } else {
        indeterminate_progress_bar_animated(
            t,
            SharedString::from(format!("{id_prefix}-bar")),
            true,
            3.0,
        )
        .rounded(px(0.0))
        .into_any_element()
    };

    div()
        .w(px(300.0))
        .max_w_full()
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(rgba_with_alpha(accent_col, 0.42))
        .shadow_lg()
        .overflow_hidden()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .px(px(12.0))
                .py(px(10.0))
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
                        .child(div().pt(px(1.0)).child(leading))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .flex_1()
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(t.text_primary)
                                                .truncate()
                                                .child(title.into()),
                                        )
                                        .children(status_badge),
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
                            .id(SharedString::from(format!("{id_prefix}-close")))
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.10)))
                            .child(fluent_icon("close", 12.0, t.text_muted))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |ev, win, cx| {
                                cx.stop_propagation();
                                close_cb(ev, win, cx);
                            }),
                    )
                }),
        )
        .child(bottom_progress)
}
