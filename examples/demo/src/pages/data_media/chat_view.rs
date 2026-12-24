use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 11. CHAT VIEW PAGE
// ===========================================================================
pub(crate) fn render_chat_view_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// Messages: {} • Streaming indicator: {}
chat_widget(t, &self.messages)"#,
        app.chat_messages.len(),
        app.chat_streaming_demo
    );

    let typical_code = r#"let messages = vec![
    ChatMessage {
        role: ChatRole::Assistant,
        sender: "Assistant".into(),
        content: "How can I help today?".into(),
        code_block: None,
        streaming: false,
    },
];
chat_widget(t, &messages)"#;

    let mut msgs = app.chat_messages.clone();
    if app.chat_streaming_demo {
        msgs.push(ChatMessage {
            role: ChatRole::Assistant,
            sender: "Assistant".into(),
            content: "Generating live component response...".into(),
            code_block: None,
            streaming: true,
        });
    }

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(chat_widget(t, &msgs))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .h(px(32.0))
                        .px(px(10.0))
                        .rounded(px(5.0))
                        .bg(t.bg_input)
                        .border_1()
                        .border_color(t.border_control)
                        .flex()
                        .items_center()
                        .child(app.chat_input.clone()),
                )
                .child(push_button(
                    t,
                    "chat-send",
                    "Send",
                    ButtonVariant::Primary,
                    cx.listener(|this, _, _, cx| {
                        this.send_chat_message(cx);
                    }),
                )),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "streaming",
            param_switch(
                t,
                "ch-strm",
                app.chat_streaming_demo,
                cx.listener(|this, _, _, cx| {
                    this.chat_streaming_demo = !this.chat_streaming_demo;
                    cx.notify();
                }),
            ),
        ))
        .into_any_element();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "MEDIA & CHARTS",
            "ChatView",
            "Conversational message bubble stream with typing indicator and integrated message composer.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "md-chat",
                title: "chat_widget",
                qt_equiv: "ChatInterface / ChatBubble",
                summary: "Renders user & assistant message bubbles with optional streaming indicator and composer.",
                props: &[
                    PropDoc::new("messages", "&[ChatMessage]", "—", "Ordered conversation entries."),
                    PropDoc::new("streaming", "bool", "false", "Displays animated typing indicator on a message."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Outgoing user bubble"),
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Incoming assistant bubble"),
                ],
                style_notes: &["Type a message and press Enter or click Send to append live bubbles."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
