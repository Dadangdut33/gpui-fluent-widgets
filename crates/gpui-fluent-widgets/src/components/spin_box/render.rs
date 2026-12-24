use super::editing::parse_spin_number;
use super::{FluentSpinBox, SpinBoxEvent, SpinWheelMode};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

impl Render for FluentSpinBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let focused = self.focus_handle.is_focused(window);
        if !focused && self.is_editing {
            self.is_editing = false;
            if let Some(parsed) = parse_spin_number(&self.editing_text, self.allow_comma_decimal) {
                let clamped = self.round_value(parsed.clamp(self.min, self.max));
                if (clamped - self.value).abs() > 1e-12 {
                    self.value = clamped;
                    cx.emit(SpinBoxEvent::Changed(clamped));
                }
            }
            self.editing_text = self.format_value(self.value);
        }

        let display_val = if self.is_editing {
            self.editing_text.clone()
        } else {
            self.format_value(self.value)
        };
        let at_min = self.value <= self.min + 1e-12;
        let at_max = self.value >= self.max - 1e-12;
        let w = self.width_px.unwrap_or(if self.compact {
            112.0
        } else if self.decimals > 0 {
            158.0
        } else {
            148.0
        });
        let wheel_mode = self.wheel_mode;
        let allow_kbd = self.allow_keyboard_input;

        div()
            .id(SharedString::from(format!(
                "fluent-spinbox-{:?}",
                self.focus_handle
            )))
            .track_focus(&self.focus_handle)
            .relative()
            .w(px(w))
            .h(px(32.0))
            .rounded(px(5.0))
            .bg(t.bg_input)
            .border_1()
            .border_color(if focused { t.accent } else { t.border_control })
            .flex()
            .items_center()
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    window.focus(&this.focus_handle, cx);
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_scroll(cx.listener(move |this, ev: &ScrollEvent, window, cx| {
                let active = match wheel_mode {
                    SpinWheelMode::Never => false,
                    SpinWheelMode::WhenFocused => this.focus_handle.is_focused(window),
                    SpinWheelMode::Always => true,
                };
                if !active {
                    return;
                }
                let dy = match ev.delta {
                    ScrollDelta::Lines(l) => l.y,
                    ScrollDelta::Pixels(p) => f32::from(p.y),
                };
                if dy.abs() > 0.05 {
                    cx.stop_propagation();
                    this.step_by(if dy > 0.0 { 1 } else { -1 }, cx);
                }
            }))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .px(px(9.0))
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .when(allow_kbd, |d| d.cursor_text())
                    .when_some(self.prefix.clone(), |d, pre| {
                        d.child(div().text_xs().text_color(t.text_muted).child(pre))
                    })
                    .child(
                        div()
                            .text_xs()
                            .text_color(t.text_primary)
                            .truncate()
                            .child(display_val),
                    )
                    .when(focused && allow_kbd, |d| {
                        d.child(div().w(px(1.5)).h(px(14.0)).rounded(px(1.0)).bg(t.accent))
                    })
                    .when_some(self.suffix.clone(), |d, suf| {
                        d.child(div().text_xs().text_color(t.text_muted).child(suf))
                    }),
            )
            .child(
                div()
                    .id(SharedString::from(format!(
                        "fluent-spin-dec-{:?}",
                        self.focus_handle
                    )))
                    .w(px(26.0))
                    .h_full()
                    .border_l_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(at_min, |d| d.opacity(0.4))
                    .when(!at_min, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(t.bg_control_hover))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();
                                    window.focus(&this.focus_handle, cx);
                                    this.step_by(-1, cx);
                                }),
                            )
                    })
                    .child(fluent_icon("minus", 11.0, t.text_secondary)),
            )
            .child(
                div()
                    .id(SharedString::from(format!(
                        "fluent-spin-inc-{:?}",
                        self.focus_handle
                    )))
                    .w(px(26.0))
                    .h_full()
                    .border_l_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(at_max, |d| d.opacity(0.4))
                    .when(!at_max, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(t.bg_control_hover))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();
                                    window.focus(&this.focus_handle, cx);
                                    this.step_by(1, cx);
                                }),
                            )
                    })
                    .child(fluent_icon("plus", 11.0, t.text_secondary)),
            )
            .when(focused, |d| {
                d.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(2.0))
                        .bg(t.accent),
                )
            })
    }
}

/// Integer spin box with inline step buttons (`SpinBox` / `CompactSpinBox`).
#[allow(clippy::too_many_arguments)]
pub fn spin_box(
    t: FluentTheme,
    id_prefix: &'static str,
    value: i64,
    min: i64,
    max: i64,
    step: i64,
    compact: bool,
    on_change: impl Fn(&i64, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_change);
    let dec_val = (value - step).clamp(min, max);
    let inc_val = (value + step).clamp(min, max);
    let cb_d = Rc::clone(&cb);
    let cb_i = Rc::clone(&cb);
    let w = if compact { 96.0 } else { 132.0 };
    div()
        .w(px(w))
        .h(px(30.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .px(px(10.0))
                .text_xs()
                .text_color(t.text_primary)
                .child(value.to_string()),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-dec")))
                .w(px(26.0))
                .h_full()
                .border_l_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("minus", 11.0, t.text_secondary))
                .on_click(move |_, win, cx| cb_d(&dec_val, win, cx)),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-inc")))
                .w(px(26.0))
                .h_full()
                .border_l_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("plus", 11.0, t.text_secondary))
                .on_click(move |_, win, cx| cb_i(&inc_val, win, cx)),
        )
}

/// Floating-point spin box with configurable precision (`DoubleSpinBox` / `CompactDoubleSpinBox`).
#[allow(clippy::too_many_arguments)]
pub fn double_spin_box(
    t: FluentTheme,
    id_prefix: &'static str,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    decimals: usize,
    compact: bool,
    on_change: impl Fn(&f64, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_change);
    let dec_val = (value - step).clamp(min, max);
    let inc_val = (value + step).clamp(min, max);
    let cb_d = Rc::clone(&cb);
    let cb_i = Rc::clone(&cb);
    let w = if compact { 104.0 } else { 142.0 };
    div()
        .w(px(w))
        .h(px(30.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .px(px(10.0))
                .text_xs()
                .text_color(t.text_primary)
                .child(format!("{value:.decimals$}")),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-dec")))
                .w(px(26.0))
                .h_full()
                .border_l_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("minus", 11.0, t.text_secondary))
                .on_click(move |_, win, cx| cb_d(&dec_val, win, cx)),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-inc")))
                .w(px(26.0))
                .h_full()
                .border_l_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("plus", 11.0, t.text_secondary))
                .on_click(move |_, win, cx| cb_i(&inc_val, win, cx)),
        )
}

/// Inline-editable spin box accepting a host `FluentTextInput` slot plus step buttons (`SpinBox`).
#[allow(clippy::too_many_arguments)]
pub fn editable_spin_box(
    t: FluentTheme,
    id_prefix: &'static str,
    input: impl IntoElement,
    value: i64,
    min: i64,
    max: i64,
    step: i64,
    on_step: impl Fn(&i64, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_step);
    let dec_val = (value - step).clamp(min, max);
    let inc_val = (value + step).clamp(min, max);
    let cb_d = Rc::clone(&cb);
    let cb_i = Rc::clone(&cb);
    div()
        .w(px(148.0))
        .h(px(30.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .overflow_hidden()
        .child(div().flex_1().min_w(px(0.0)).px(px(6.0)).child(input))
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-edec")))
                .w(px(26.0))
                .h_full()
                .border_l_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("minus", 11.0, t.text_secondary))
                .on_click(move |_, win, cx| cb_d(&dec_val, win, cx)),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-einc")))
                .w(px(26.0))
                .h_full()
                .border_l_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("plus", 11.0, t.text_secondary))
                .on_click(move |_, win, cx| cb_i(&inc_val, win, cx)),
        )
}

/// Compact floating preset stepper popover (`SpinFlyoutView`).
pub fn spin_flyout_view(
    t: FluentTheme,
    id_prefix: &'static str,
    presets: &[i64],
    on_pick: impl Fn(&i64, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_pick);
    let mut row = div()
        .p(px(6.0))
        .rounded(px(7.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .gap(px(4.0));
    for (idx, val) in presets.iter().copied().enumerate() {
        let cb_c = Rc::clone(&cb);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-pre-{idx}")))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(4.0))
                .text_xs()
                .text_color(t.text_primary)
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(val.to_string())
                .on_click(move |_, win, cx| cb_c(&val, win, cx)),
        );
    }
    row
}
