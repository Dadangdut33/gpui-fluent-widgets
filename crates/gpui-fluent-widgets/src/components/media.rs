use super::slider::fluent_slider;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::*;
use std::rc::Rc;

fn fmt_mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// Compact media playback bar (`SimpleMediaPlayBar`).
pub fn simple_media_play_bar(
    t: FluentTheme,
    id_prefix: &'static str,
    playing: bool,
    position_secs: u64,
    duration_secs: u64,
    on_toggle_play: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_seek: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Div {
    let frac = if duration_secs == 0 {
        0.0
    } else {
        (position_secs as f32 / duration_secs as f32).clamp(0.0, 1.0)
    };
    div()
        .w_full()
        .h(px(44.0))
        .px(px(12.0))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-play")))
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(999.0))
                .bg(t.accent)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.accent_hover))
                .child(fluent_icon(
                    if playing { "pause" } else { "play" },
                    13.0,
                    t.accent_text,
                ))
                .on_click(on_toggle_play),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(fmt_mmss(position_secs)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .child(fluent_slider(
                    SharedString::from(format!("{id_prefix}-seek")),
                    t,
                    frac,
                    on_seek,
                )),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(fmt_mmss(duration_secs)),
        )
}

/// Full-featured media control bar with skip & volume (`StandardMediaPlayBar`).
#[allow(clippy::too_many_arguments)]
pub fn standard_media_play_bar(
    t: FluentTheme,
    id_prefix: &'static str,
    playing: bool,
    muted: bool,
    position_secs: u64,
    duration_secs: u64,
    volume: f32,
    on_action: impl Fn(&'static str, &mut Window, &mut App) + 'static,
    on_seek: impl Fn(&f32, &mut Window, &mut App) + 'static,
    on_volume: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_action);
    let cb_b = Rc::clone(&cb);
    let cb_p = Rc::clone(&cb);
    let cb_f = Rc::clone(&cb);
    let cb_m = Rc::clone(&cb);
    let frac = if duration_secs == 0 {
        0.0
    } else {
        (position_secs as f32 / duration_secs as f32).clamp(0.0, 1.0)
    };
    div()
        .w_full()
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child(fmt_mmss(position_secs)),
                )
                .child(div().flex_1().child(fluent_slider(
                    SharedString::from(format!("{id_prefix}-seek")),
                    t,
                    frac,
                    on_seek,
                )))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child(fmt_mmss(duration_secs)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-prev")))
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(px(5.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("skip-back", 14.0, t.text_primary))
                                .on_click(move |_, w, cx| cb_b("prev", w, cx)),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-play")))
                                .w(px(32.0))
                                .h(px(32.0))
                                .rounded(px(999.0))
                                .bg(t.accent)
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.accent_hover))
                                .child(fluent_icon(
                                    if playing { "pause" } else { "play" },
                                    14.0,
                                    t.accent_text,
                                ))
                                .on_click(move |_, w, cx| cb_p("toggle", w, cx)),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-next")))
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(px(5.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("skip-forward", 14.0, t.text_primary))
                                .on_click(move |_, w, cx| cb_f("next", w, cx)),
                        ),
                )
                .child(
                    div()
                        .w(px(148.0))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("{id_prefix}-mute")))
                                .w(px(24.0))
                                .h(px(24.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon(
                                    if muted || volume <= 0.01 {
                                        "volume-mute"
                                    } else {
                                        "speaker"
                                    },
                                    14.0,
                                    t.text_secondary,
                                ))
                                .on_click(move |_, w, cx| cb_m("mute", w, cx)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex()
                                .items_center()
                                .child(fluent_slider(
                                    SharedString::from(format!("{id_prefix}-vol")),
                                    t,
                                    if muted { 0.0 } else { volume },
                                    on_volume,
                                )),
                        ),
                ),
        )
}

/// Video preview viewport frame (`VideoWidget`).
pub fn video_widget_frame(
    t: FluentTheme,
    height_px: f32,
    content: Option<AnyElement>,
    placeholder: impl Into<SharedString>,
) -> Div {
    let base = div()
        .w_full()
        .h(px(height_px))
        .rounded(px(8.0))
        .overflow_hidden()
        .bg(rgb(0x0b0b0c))
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .justify_center();
    if let Some(el) = content {
        base.child(el)
    } else {
        base.child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(fluent_icon("video", 28.0, t.text_muted))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(placeholder.into()),
                ),
        )
    }
}

/// Floating vertical volume control popover (`VolumeView`).
pub fn volume_view(
    t: FluentTheme,
    id_prefix: &'static str,
    volume_0_1: f32,
    muted: bool,
    on_toggle_mute: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_volume: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Div {
    let pct = if muted {
        0
    } else {
        (volume_0_1.clamp(0.0, 1.0) * 100.0).round() as u32
    };
    div()
        .w(px(50.0))
        .py(px(10.0))
        .px(px(8.0))
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .shadow_lg()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(10.5))
                .text_color(t.text_secondary)
                .child(format!("{pct}%")),
        )
        .child(super::slider::vertical_slider(
            SharedString::from(format!("{id_prefix}-vv-slider")),
            t,
            if muted { 0.0 } else { volume_0_1 },
            110.0,
            false,
            on_volume,
        ))
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-vv-mute")))
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon(
                    if muted || volume_0_1 <= 0.01 {
                        "volume-mute"
                    } else {
                        "speaker"
                    },
                    14.0,
                    t.text_primary,
                ))
                .on_click(on_toggle_mute),
        )
}
