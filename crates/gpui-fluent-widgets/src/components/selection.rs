use super::slider::fluent_slider;
use crate::common::anim::FluentAnimationType;
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Tri-state checkbox visual state (`CheckBoxState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckBoxState {
    Unchecked,
    PartiallyChecked,
    Checked,
}

/// Indicator placement for `SwitchButton`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IndicatorPosition {
    #[default]
    Left,
    Right,
}

/// Standard Fluent checkbox (`CheckBox`).
pub fn fluent_checkbox(t: FluentTheme, checked: bool, label: impl Into<SharedString>) -> Div {
    let state = if checked {
        CheckBoxState::Checked
    } else {
        CheckBoxState::Unchecked
    };
    checkbox_state(t, state, false, label)
}

/// Tri-state / disabled-aware Fluent checkbox (`CheckBox` with partial indicator).
pub fn checkbox_state(
    t: FluentTheme,
    state: CheckBoxState,
    disabled: bool,
    label: impl Into<SharedString>,
) -> Div {
    let filled = matches!(
        state,
        CheckBoxState::Checked | CheckBoxState::PartiallyChecked
    );
    let label = label.into();
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .when(disabled, |d| d.opacity(0.45).cursor_not_allowed())
        .when(!disabled, |d| d.cursor_pointer())
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(if filled { t.accent } else { t.border_control })
                .bg(if filled { t.accent } else { t.bg_input })
                .flex()
                .items_center()
                .justify_center()
                .when(state == CheckBoxState::Checked, |d| {
                    d.child(fluent_icon("check", 11.0, t.accent_text))
                })
                .when(state == CheckBoxState::PartiallyChecked, |d| {
                    d.child(fluent_icon("minus", 11.0, t.accent_text))
                }),
        )
        .when(!label.is_empty(), |d| {
            d.child(
                div()
                    .text_xs()
                    .text_color(if disabled {
                        t.text_muted
                    } else {
                        t.text_primary
                    })
                    .child(label),
            )
        })
}

/// Minimal Windows 11 toggle switch visual (`SwitchButton` indicator).
pub fn fluent_switch(t: FluentTheme, on: bool) -> Div {
    div()
        .w(px(38.0))
        .h(px(20.0))
        .rounded(px(999.0))
        .p(px(2.0))
        .flex()
        .items_center()
        .when(on, |d| {
            d.bg(t.accent).justify_end().child(
                div()
                    .w(px(14.0))
                    .h(px(14.0))
                    .rounded(px(999.0))
                    .bg(t.accent_text),
            )
        })
        .when(!on, |d| {
            d.bg(t.bg_control)
                .border_1()
                .border_color(t.border_control)
                .justify_start()
                .child(
                    div()
                        .w(px(12.0))
                        .h(px(12.0))
                        .rounded(px(999.0))
                        .bg(t.text_secondary),
                )
        })
}

/// Spring-animated Windows 11 toggle switch indicator driven by `t.motion`.
pub fn fluent_switch_animated(t: FluentTheme, id: impl Into<ElementId>, on: bool) -> Div {
    let target = if on { 1.0_f32 } else { 0.0_f32 };
    let thumb_col = if on { t.accent_text } else { t.text_secondary };
    let thumb = div()
        .rounded(px(999.0))
        .bg(thumb_col)
        .with_spring(id, t.motion.spring(target), |d, v| {
            let clamped = v.clamp(0.0, 1.0);
            let sz = 12.0 + 2.0 * clamped;
            let ml = 2.0 + clamped * 18.0;
            d.w(px(sz)).h(px(sz)).ml(px(ml))
        });

    div()
        .w(px(38.0))
        .h(px(20.0))
        .rounded(px(999.0))
        .flex()
        .items_center()
        .when(on, |d| d.bg(t.accent))
        .when(!on, |d| {
            d.bg(t.bg_control).border_1().border_color(t.border_control)
        })
        .child(thumb)
}

/// Labeled toggle switch with state label and integrated spring animation.
pub fn switch_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    on: bool,
    on_text: impl Into<SharedString>,
    off_text: impl Into<SharedString>,
    position: IndicatorPosition,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let anim_id = SharedString::from(format!("sw-thumb-{id:?}"));
    let text = if on { on_text.into() } else { off_text.into() };
    let label = div().text_xs().text_color(t.text_primary).child(text);
    let sw = fluent_switch_animated(t, anim_id, on);
    let row = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(8.0))
        .cursor_pointer()
        .on_click(on_click);
    match position {
        IndicatorPosition::Left => row.child(sw).child(label),
        IndicatorPosition::Right => row.child(label).child(sw),
    }
}

/// Lightweight single- or multi-select filter pill strip (`LiteFilter` / `ExclusiveLiteFilter`).
pub fn lite_filter(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[(&str, &str)],
    selected_ids: &[String],
    on_toggle: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    use std::rc::Rc;
    let cb = Rc::new(on_toggle);
    let mut row = div().flex().items_center().flex_wrap().gap(px(6.0));
    for (idx, (id, label)) in items.iter().enumerate() {
        let active = selected_ids.iter().any(|s| s == id);
        let id_owned = (*id).to_string();
        let cb_c = Rc::clone(&cb);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .h(px(26.0))
                .px(px(10.0))
                .rounded(px(999.0))
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_xs()
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(rgba_with_alpha(t.accent, 0.18))
                        .border_1()
                        .border_color(t.accent)
                        .text_color(t.accent)
                })
                .when(!active, |d| {
                    d.bg(t.bg_control)
                        .border_1()
                        .border_color(t.border_subtle)
                        .text_color(t.text_secondary)
                        .hover(move |s| s.bg(t.bg_control_hover))
                })
                .on_click(move |_, win, cx| cb_c(&id_owned, win, cx))
                .child((*label).to_string()),
        );
    }
    row
}

/// Exclusive single-select `ExclusiveLiteFilter` wrapper.
pub fn exclusive_lite_filter(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[(&str, &str)],
    active_id: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let sel = [active_id.to_string()];
    lite_filter(t, id_prefix, items, &sel, on_select)
}

/// Slider-backed word-limit control (0 preserves manual breaks).
pub fn word_limit(
    t: FluentTheme,
    id: impl Into<ElementId>,
    words: usize,
    description: &'static str,
    on_change: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .w(px(230.))
        .child(fluent_slider(id, t, words as f32 / 30., move |v, w, cx| {
            on_change(&((*v * 30.).round() as usize), w, cx);
        }))
        .child(
            div()
                .w(px(74.))
                .text_xs()
                .text_color(t.text_primary)
                .child(if words == 0 {
                    description.into()
                } else {
                    format!("{words} words")
                }),
        )
}

/// Checkbox row pairing a primary title with a muted helper description.
pub fn subtitle_checkbox(
    t: FluentTheme,
    id: impl Into<ElementId>,
    checked: bool,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_start()
        .gap(px(9.0))
        .cursor_pointer()
        .on_click(on_toggle)
        .child(div().pt(px(2.0)).child(fluent_checkbox(t, checked, "")))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child(subtitle.into()),
                ),
        )
}

/// Radio option row pairing a primary title with a muted helper description.
pub fn subtitle_radio_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    selected: bool,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_start()
        .gap(px(9.0))
        .cursor_pointer()
        .on_click(on_click)
        .child(
            div()
                .mt(px(2.0))
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(999.0))
                .border_1()
                .border_color(if selected { t.accent } else { t.border_control })
                .bg(if selected { t.accent } else { t.bg_input })
                .flex()
                .items_center()
                .justify_center()
                .when(selected, |d| {
                    let dot_anim = t.motion.animation(130.0, FluentAnimationType::FastInvoke);
                    d.child(
                        div()
                            .rounded(px(999.0))
                            .bg(t.accent_text)
                            .with_animation("sub-rb-dot", dot_anim, |el, p| {
                                let sz = 2.0 + 4.0 * p;
                                el.w(px(sz)).h(px(sz)).opacity(p)
                            }),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child(subtitle.into()),
                ),
        )
}
