use super::buttons::{ButtonVariant, push_button, radio_button};
use super::cards::section_label;
use super::selection::fluent_switch_animated;
use super::slider::fluent_slider;
use crate::common::anim::fluent_slide_in_y;
use crate::common::color::format_hex;
use crate::common::icons::fluent_icon;
use crate::common::skin::FluentSkin;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Base setting card (monochrome icon + title + subtitle + right control).
pub fn setting_card(
    t: FluentTheme,
    icon_name: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    control: impl IntoElement,
) -> Div {
    div()
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .rounded(px(6.0))
        .px(px(14.0))
        .py(px(10.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .child(fluent_icon(icon_name, 16.0, t.text_secondary))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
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
                                .text_color(t.text_muted)
                                .child(subtitle.into()),
                        ),
                ),
        )
        .child(div().flex_shrink_0().child(control))
}

/// Group container of stacked setting cards (`SettingCardGroup`).
pub fn setting_card_group(
    t: FluentTheme,
    title: impl Into<SharedString>,
    cards: Vec<AnyElement>,
) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(section_label(t, title))
        .children(cards)
}

/// Toggle switch setting card (`SwitchSettingCard`).
pub fn switch_setting_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    on: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let id = id.into();
    let sw_id = SharedString::from(format!("ssc-sw-{id:?}"));
    setting_card(
        t,
        icon,
        title,
        subtitle,
        div()
            .id(id)
            .cursor_pointer()
            .on_click(on_toggle)
            .child(fluent_switch_animated(t, sw_id, on)),
    )
}

/// Slider setting card (`RangeSettingCard`).
#[allow(clippy::too_many_arguments)]
pub fn range_setting_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    normalized_value: f32,
    display_value: impl Into<SharedString>,
    on_change: impl Fn(&f32, &mut Window, &mut App) + 'static,
) -> Div {
    setting_card(
        t,
        icon,
        title,
        subtitle,
        div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .w(px(210.0))
            .child(fluent_slider(id, t, normalized_value, on_change))
            .child(
                div()
                    .w(px(46.0))
                    .text_xs()
                    .text_color(t.text_primary)
                    .child(display_value.into()),
            ),
    )
}

/// Action button setting card (`PushSettingCard` / `PrimaryPushSettingCard`).
#[allow(clippy::too_many_arguments)]
pub fn push_setting_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    button_label: impl Into<SharedString>,
    primary: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    setting_card(
        t,
        icon,
        title,
        subtitle,
        push_button(
            t,
            id,
            button_label,
            if primary {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Standard
            },
            on_click,
        ),
    )
}

/// Hyperlink setting card (`HyperlinkCard`).
pub fn hyperlink_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    link_text: impl Into<SharedString>,
    url: impl Into<String>,
) -> Div {
    let url = url.into();
    push_setting_card(
        t,
        id,
        icon,
        title,
        subtitle,
        link_text,
        false,
        move |_, _, _| {
            let _ = open::that(&url);
        },
    )
}

/// Color swatch preview button (`ColorPickerButton` / `ColorSettingCard`).
pub fn color_setting_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    color: Rgba,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    setting_card(
        t,
        icon,
        title,
        subtitle,
        div()
            .id(id)
            .px(px(8.0))
            .h(px(28.0))
            .rounded(px(5.0))
            .bg(t.bg_control)
            .border_1()
            .border_color(t.border_control)
            .flex()
            .items_center()
            .gap(px(8.0))
            .cursor_pointer()
            .child(div().w(px(20.0)).h(px(14.0)).rounded(px(3.0)).bg(color))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(t.text_primary)
                    .child(format_hex(color, false)),
            )
            .on_click(on_click),
    )
}

/// Expandable setting card container (`ExpandSettingCard` / `ExpandGroupSettingCard`).
#[allow(clippy::too_many_arguments)]
pub fn expand_setting_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    expanded: bool,
    header_control: Option<AnyElement>,
    body: impl IntoElement,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let id = id.into();
    let body_anim_id = SharedString::from(format!("exp-body-{id:?}"));
    div()
        .w_full()
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .id(id)
                .px(px(14.0))
                .py(px(10.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control))
                .on_click(on_toggle)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .min_w(px(0.0))
                        .flex_1()
                        .child(fluent_icon(icon, 16.0, t.text_secondary))
                        .child(
                            div()
                                .flex()
                                .flex_col()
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
                                        .text_color(t.text_muted)
                                        .child(subtitle.into()),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .when_some(header_control, |d, ctrl| {
                            d.child(
                                div()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .child(ctrl),
                            )
                        })
                        .child(fluent_icon(
                            if expanded {
                                "chevron-up"
                            } else {
                                "chevron-down"
                            },
                            13.0,
                            t.text_secondary,
                        )),
                ),
        )
        .when(expanded, |d| {
            d.child(fluent_slide_in_y(
                t.motion,
                body_anim_id,
                -6.0,
                145.0,
                div()
                    .px(px(14.0))
                    .py(px(12.0))
                    .bg(t.bg_window)
                    .border_t_1()
                    .border_color(t.border_subtle)
                    .child(body),
            ))
        })
}

/// Expandable radio-options setting card (`OptionsSettingCard`).
#[allow(clippy::too_many_arguments)]
pub fn options_setting_card(
    t: FluentTheme,
    id_prefix: &'static str,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    expanded: bool,
    options: &[(&str, &str)],
    selected_id: &str,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut opts = div().flex().flex_col().gap(px(8.0));
    for (idx, (oid, lbl)) in options.iter().enumerate() {
        let oid_s = (*oid).to_string();
        let cb_c = Rc::clone(&cb);
        opts = opts.child(radio_button(
            t,
            SharedString::from(format!("{id_prefix}-opt-{idx}")),
            *oid == selected_id,
            (*lbl).to_string(),
            move |_, win, cx| cb_c(&oid_s, win, cx),
        ));
    }
    expand_setting_card(
        t, id_prefix, icon, title, subtitle, expanded, None, opts, on_toggle,
    )
}

/// Skin preview card for choosing themes (`SkinCard`).
pub fn skin_card(
    t: FluentTheme,
    skin: FluentSkin,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("skin-{}", skin.id)))
        .w(px(138.0))
        .p(px(8.0))
        .rounded(px(7.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(if selected { t.accent } else { t.border_subtle })
        .flex()
        .flex_col()
        .gap(px(6.0))
        .cursor_pointer()
        .hover(move |s| s.border_color(if selected { t.accent } else { t.border_control }))
        .on_click(on_click)
        .child(
            div()
                .w_full()
                .h(px(46.0))
                .rounded(px(5.0))
                .bg(skin.bg_window)
                .border_1()
                .border_color(skin.border_subtle)
                .p(px(6.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().w(px(16.0)).h_full().rounded(px(3.0)).bg(skin.bg_card))
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .rounded(px(3.0))
                        .bg(skin.bg_canvas)
                        .p(px(4.0))
                        .flex()
                        .items_end()
                        .justify_end()
                        .child(
                            div()
                                .w(px(18.0))
                                .h(px(8.0))
                                .rounded(px(3.0))
                                .bg(skin.accent),
                        ),
                ),
        )
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { t.accent } else { t.text_primary })
                .truncate()
                .child(skin.name),
        )
}

/// Setting card embedding a combo trigger control (`ComboBoxSettingCard`).
#[allow(clippy::too_many_arguments)]
pub fn combo_box_setting_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    selected_label: impl Into<SharedString>,
    is_open: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    setting_card(
        t,
        icon,
        title,
        subtitle,
        div()
            .id(id)
            .w(px(190.0))
            .on_click(on_click)
            .child(super::combo_box::combo_trigger(t, selected_label, is_open)),
    )
}

/// Expandable list of managed directories inside settings (`FolderListSettingCard`).
#[allow(clippy::too_many_arguments)]
pub fn folder_list_setting_card(
    t: FluentTheme,
    id_prefix: &'static str,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    expanded: bool,
    folders: &[String],
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_remove: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let rem_cb = Rc::new(on_remove);
    let mut rows = div().flex().flex_col().gap(px(6.0));
    for (idx, path) in folders.iter().enumerate() {
        let cb_c = Rc::clone(&rem_cb);
        rows = rows.child(
            div()
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(5.0))
                .bg(t.bg_control)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .min_w(px(0.0))
                        .flex_1()
                        .child(fluent_icon("folder", 13.0, t.text_secondary))
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_primary)
                                .truncate()
                                .child(path.clone()),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-frem-{idx}")))
                        .cursor_pointer()
                        .child(fluent_icon("trash", 12.0, t.text_muted))
                        .on_click(move |_, w, cx| cb_c(&idx, w, cx)),
                ),
        );
    }
    let add_btn = push_button(
        t,
        SharedString::from(format!("{id_prefix}-fadd")),
        "Add folder",
        ButtonVariant::Standard,
        on_add,
    );
    expand_setting_card(
        t,
        id_prefix,
        icon,
        title,
        subtitle,
        expanded,
        Some(add_btn.into_any_element()),
        rows,
        on_toggle,
    )
}

/// Accent color setting card supporting Default vs Custom swatch modes (`CustomColorSettingCard`).
#[allow(clippy::too_many_arguments)]
pub fn custom_color_setting_card(
    t: FluentTheme,
    id_prefix: &'static str,
    icon: &str,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    use_custom: bool,
    custom_color: Rgba,
    on_toggle_mode: impl Fn(&bool, &mut Window, &mut App) + 'static,
    on_pick_color: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_toggle_mode);
    let cb_def = Rc::clone(&cb);
    let cb_cus = Rc::clone(&cb);
    let body = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(radio_button(
            t,
            SharedString::from(format!("{id_prefix}-cc-def")),
            !use_custom,
            "System / Default accent",
            move |_, w, cx| cb_def(&false, w, cx),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(radio_button(
                    t,
                    SharedString::from(format!("{id_prefix}-cc-cus")),
                    use_custom,
                    "Custom color",
                    move |_, w, cx| cb_cus(&true, w, cx),
                ))
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-cc-btn")))
                        .px(px(8.0))
                        .h(px(26.0))
                        .rounded(px(5.0))
                        .bg(t.bg_control)
                        .border_1()
                        .border_color(t.border_control)
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .cursor_pointer()
                        .child(
                            div()
                                .w(px(16.0))
                                .h(px(12.0))
                                .rounded(px(3.0))
                                .bg(custom_color),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(t.text_primary)
                                .child(format_hex(custom_color, false)),
                        )
                        .on_click(on_pick_color),
                ),
        );
    expand_setting_card(
        t,
        id_prefix,
        icon,
        title,
        subtitle,
        true,
        None,
        body,
        |_, _, _| {},
    )
}

/// "New custom skin" placeholder card (`CustomSkinCard`).
pub fn custom_skin_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(138.0))
        .h(px(84.0))
        .p(px(8.0))
        .rounded(px(7.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .cursor_pointer()
        .hover(move |s| s.border_color(t.accent).bg(t.bg_control))
        .on_click(on_click)
        .child(fluent_icon("plus", 18.0, t.accent))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_secondary)
                .child(label.into()),
        )
}
