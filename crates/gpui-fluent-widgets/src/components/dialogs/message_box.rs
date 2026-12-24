use crate::common::anim::{fluent_fade_in, fluent_slide_in_y};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::buttons::{ButtonVariant, push_button};
use crate::components::navigation::segmented_widget;
use gpui::*;
use std::rc::Rc;

/// Translucent modal backdrop overlay (`MaskDialogBase`).
///
/// Occludes and blocks all mouse, hover, and scroll interactions with elements underneath
/// so background UI cannot be interacted with while a modal dialog is open.
pub fn mask_dialog_base(t: FluentTheme, card: impl IntoElement) -> Div {
    let animated_card = fluent_slide_in_y(
        t.motion,
        "fluent-modal-card-enter",
        10.0,
        165.0,
        div()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .child(card),
    );
    let backdrop = div()
        .id("fluent-modal-backdrop")
        .absolute()
        .inset_0()
        .occlude()
        .bg(rgba(if t.is_dark { 0x00000099 } else { 0x00000052 }))
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_move(|_, _, cx| cx.stop_propagation())
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .child(animated_card);
    div()
        .absolute()
        .inset_0()
        .occlude()
        .child(fluent_fade_in(
            t.motion,
            "fluent-modal-mask-enter",
            140.0,
            div().size_full().child(backdrop),
        ))
}

/// Deferred top-priority (`priority = 100`) modal overlay wrapper around [`mask_dialog_base`].
pub fn mask_dialog_overlay(t: FluentTheme, card: impl IntoElement) -> Deferred {
    deferred(mask_dialog_base(t, card)).with_priority(100)
}

/// Base Fluent dialog card with body slot and footer button row (`MessageBoxBase` / `MessageBox`).
pub fn message_box_base(
    t: FluentTheme,
    title: impl Into<SharedString>,
    body: impl IntoElement,
    footer_actions: Vec<AnyElement>,
) -> Div {
    div()
        .w(px(440.0))
        .max_w_full()
        .rounded(px(8.0))
        .overflow_hidden()
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_control)
        .shadow_lg()
        .flex()
        .flex_col()
        .child(
            div()
                .p(px(18.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(title.into()),
                )
                .child(body),
        )
        .child(
            div()
                .px(px(18.0))
                .py(px(12.0))
                .bg(t.bg_window)
                .border_t_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .children(footer_actions),
        )
}

/// Standard confirmation dialog (`MessageBox` / `Dialog`).
pub fn message_box(
    t: FluentTheme,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    yes_label: impl Into<SharedString>,
    cancel_label: impl Into<SharedString>,
    on_yes: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    message_box_base(
        t,
        title,
        div()
            .text_xs()
            .text_color(t.text_secondary)
            .child(content.into()),
        vec![
            push_button(
                t,
                "msg-cancel",
                cancel_label,
                ButtonVariant::Standard,
                on_cancel,
            )
            .into_any_element(),
            push_button(t, "msg-yes", yes_label, ButtonVariant::Primary, on_yes).into_any_element(),
        ],
    )
}

/// Multi-page dialog with top segmented navigation (`TopNavigationDialog` / `NavigationDialog`).
#[allow(clippy::too_many_arguments)]
pub fn navigation_dialog(
    t: FluentTheme,
    id_prefix: &'static str,
    title: impl Into<SharedString>,
    pages: &[(&str, &str, Option<&'static str>)],
    active_page: &str,
    content: impl IntoElement,
    footer_actions: Vec<AnyElement>,
    on_switch: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    message_box_base(
        t,
        title,
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(segmented_widget(
                t,
                id_prefix,
                pages,
                active_page,
                on_switch,
            ))
            .child(content),
        footer_actions,
    )
    .w(px(560.0))
}

/// Folder list manager dialog body (`FolderListDialog`).
pub fn folder_list_dialog(
    t: FluentTheme,
    title: impl Into<SharedString>,
    folders: &[String],
    on_add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_remove: impl Fn(&usize, &mut Window, &mut App) + 'static,
    on_done: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let rem_cb = Rc::new(on_remove);
    let mut list = div().flex().flex_col().gap(px(6.0));
    for (idx, folder) in folders.iter().enumerate() {
        let cb_c = Rc::clone(&rem_cb);
        list = list.child(
            div()
                .px(px(10.0))
                .py(px(8.0))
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
                        .gap(px(8.0))
                        .min_w(px(0.0))
                        .flex_1()
                        .child(fluent_icon("folder", 14.0, t.text_secondary))
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_primary)
                                .truncate()
                                .child(folder.clone()),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("fld-del-{idx}")))
                        .cursor_pointer()
                        .child(fluent_icon("trash", 13.0, t.text_muted))
                        .on_click(move |_, win, cx| cb_c(&idx, win, cx)),
                ),
        );
    }
    list = list.child(push_button(
        t,
        "fld-add-btn",
        "Add folder",
        ButtonVariant::Standard,
        on_add,
    ));
    message_box_base(
        t,
        title,
        list,
        vec![
            push_button(t, "fld-done", "Done", ButtonVariant::Primary, on_done).into_any_element(),
        ],
    )
}
