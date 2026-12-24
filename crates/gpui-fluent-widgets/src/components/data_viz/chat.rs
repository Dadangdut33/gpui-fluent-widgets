use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::sync::Arc;

/// Sender role for `ChatWidget` bubbles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRole {
    User,
    Assistant,
    System,
}

/// Single conversational message for conversational UI stacks.
#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub sender: String,
    pub content: String,
    pub code_block: Option<String>,
    pub streaming: bool,
}

type CopyCodeCb = Arc<dyn Fn(&String, &mut Window, &mut App)>;

fn chat_bubble_inner(
    t: FluentTheme,
    msg: &ChatMessage,
    copy_action: Option<(ElementId, CopyCodeCb)>,
) -> Div {
    let is_user = msg.role == ChatRole::User;
    let bubble_bg = if is_user {
        rgba_with_alpha(t.accent, 0.16)
    } else {
        t.bg_card
    };
    let bubble_border = if is_user {
        rgba_with_alpha(t.accent, 0.42)
    } else {
        t.border_subtle
    };
    div()
        .w_full()
        .flex()
        .when(is_user, |d| d.justify_end())
        .when(!is_user, |d| d.justify_start())
        .child(
            div()
                .max_w(relative(0.84))
                .px(px(12.0))
                .py(px(9.0))
                .rounded(px(8.0))
                .bg(bubble_bg)
                .border_1()
                .border_color(bubble_border)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_user { t.accent } else { t.text_muted })
                        .child(msg.sender.clone())
                        .when(msg.streaming, |d| {
                            d.child(fluent_icon("sparkles", 11.0, t.accent))
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_primary)
                        .child(msg.content.clone()),
                )
                .when_some(msg.code_block.clone(), |d, code| {
                    let code_for_copy = code.clone();
                    d.child(
                        div()
                            .rounded(px(6.0))
                            .bg(t.bg_window)
                            .border_1()
                            .border_color(t.border_subtle)
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .when_some(copy_action, |cd, (id_copy, cb)| {
                                cd.child(
                                    div()
                                        .px(px(8.0))
                                        .py(px(4.0))
                                        .bg(t.bg_control)
                                        .border_b_1()
                                        .border_color(t.border_subtle)
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_size(px(10.0))
                                                .text_color(t.text_muted)
                                                .child("Code"),
                                        )
                                        .child(
                                            div()
                                                .id(id_copy)
                                                .h(px(20.0))
                                                .px(px(6.0))
                                                .rounded(px(4.0))
                                                .flex()
                                                .items_center()
                                                .gap(px(4.0))
                                                .text_size(px(10.0))
                                                .text_color(t.text_secondary)
                                                .cursor_pointer()
                                                .hover(move |s| {
                                                    s.bg(t.bg_control_hover)
                                                        .text_color(t.text_primary)
                                                })
                                                .child(fluent_icon("copy", 10.5, t.text_secondary))
                                                .child("Copy")
                                                .on_click(move |_, w, cx| {
                                                    cb(&code_for_copy, w, cx);
                                                }),
                                        ),
                                )
                            })
                            .child(
                                div()
                                    .p(px(8.0))
                                    .text_size(px(11.0))
                                    .text_color(t.text_primary)
                                    .child(code),
                            ),
                    )
                }),
        )
}

/// Styled chat bubble with optional code block & streaming indicator.
pub fn chat_message_bubble(t: FluentTheme, msg: &ChatMessage) -> Div {
    chat_bubble_inner(t, msg, None)
}

/// Chat bubble with integrated copy-code header action button (`ChatWidget`).
pub fn chat_message_bubble_with_copy(
    t: FluentTheme,
    id_copy: impl Into<ElementId>,
    msg: &ChatMessage,
    on_copy_code: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb: CopyCodeCb = Arc::new(on_copy_code);
    chat_bubble_inner(t, msg, Some((id_copy.into(), cb)))
}

/// Complete scrollable message stack (`ChatWidget`).
pub fn chat_widget(t: FluentTheme, messages: &[ChatMessage]) -> Div {
    let mut stack = div()
        .w_full()
        .p(px(12.0))
        .rounded(px(8.0))
        .bg(t.bg_canvas)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(10.0));
    for msg in messages {
        stack = stack.child(chat_message_bubble(t, msg));
    }
    stack
}
