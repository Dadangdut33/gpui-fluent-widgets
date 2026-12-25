use crate::common::theme::FluentTheme;
use gpui::*;
use std::sync::Arc;

/// Compact vertical-bar audio waveform strip with played/unplayed progress tint.
pub fn audio_waveform_widget(
    t: FluentTheme,
    amplitudes: &[f32],
    progress_0_1: f32,
    height_px: f32,
) -> Div {
    let frac = progress_0_1.clamp(0.0, 1.0);
    let total = amplitudes.len().max(1);
    let played_count = (frac * total as f32).round() as usize;
    let bar_max_h = (height_px - 10.0).max(12.0);
    div()
        .w_full()
        .h(px(height_px))
        .px(px(10.0))
        .rounded(px(6.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .gap(px(3.0))
        .children(amplitudes.iter().enumerate().map(|(i, amp)| {
            let h = (amp.clamp(0.08, 1.0) * bar_max_h).max(4.0);
            let active = i < played_count;
            div().flex_1().h(px(h)).rounded(px(999.0)).bg(if active {
                t.accent
            } else {
                t.border_control
            })
        }))
}

/// Interactive audio waveform strip supporting click-to-seek (`0.0..=1.0`).
pub fn audio_waveform_interactive(
    t: FluentTheme,
    id: impl Into<ElementId>,
    amplitudes: &[f32],
    progress_0_1: f32,
    height_px: f32,
    on_seek: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let bounds_slot = Arc::new(parking_lot::Mutex::new(None::<Bounds<Pixels>>));
    let b_paint = Arc::clone(&bounds_slot);
    let b_down = Arc::clone(&bounds_slot);
    let cb = Arc::new(on_seek);

    div()
        .id(id)
        .relative()
        .w_full()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
            if let Some(b) = *b_down.lock() {
                let rel = (f32::from(ev.position.x - b.origin.x)
                    / f32::from(b.size.width).max(1.0))
                .clamp(0.0, 1.0);
                cb(&rel, win, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _w, _cx| {
                    *b_paint.lock() = Some(bounds);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .child(audio_waveform_widget(
            t,
            amplitudes,
            progress_0_1,
            height_px,
        ))
}
