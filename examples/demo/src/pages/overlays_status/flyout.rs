use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_flyout_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = r#"flyout_view_closable(
    t,
    Some("info"),
    "Contextual Flyout",
    "Compact action card without a tail — ideal for quick confirmations or contextual details.",
    Some(push_button(t, "fl-ok", "Confirm", ButtonVariant::Primary, on_close).into_any_element()),
    Some(Box::new(on_close)),
)"#
    .to_string();

    let typical_code = r#"// Lightweight confirmation flyout anchored to a destructive button:
popover_anchor(
    &self.popups.anchors,
    "delete-confirm",
    push_button(t, "del", "Delete Item", ButtonVariant::Danger, cx.listener(|this, _, win, cx| {
        this.open_delete_flyout(win, cx);
    })),
);"#;

    let preview = div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(10.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::Flyout.anchor_key(),
            push_button(
                t,
                "fl-demo-btn",
                "Open Flyout",
                ButtonVariant::Primary,
                cx.listener(|this, _, win, cx| {
                    this.toggle_popover(ActivePopover::Flyout, win, cx);
                }),
            ),
        ))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child("Flyout is a compact, tail-less contextual action card (unlike TeachingTip's hero onboarding callout with a directional beak)."),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "OVERLAYS",
            "Flyout",
            "Compact contextual action card anchored to any control — lightweight and tail-less for quick confirmations and inline controls.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "ov-flyout",
                title: "flyout_view_closable",
                qt_equiv: "Flyout / FlyoutView",
                summary: "Compact contextual confirmation surface with optional icon, action slot, and working close `×` button.",
                props: &[
                    PropDoc::new("icon", "Option<&str>", "None", "Optional leading accent icon."),
                    PropDoc::new("action", "Option<AnyElement>", "None", "Optional footer button or interactive slot."),
                    PropDoc::new("on_close", "Option<ClickHandler>", "None", "Optional top-right close button callback."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Flyout card backdrop"),
                    StyleTokenDoc::color("t.accent", t.accent, "Icon accent"),
                ],
                style_notes: &["Dismisses cleanly on Escape, outside click, or clicking the `×` close button."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
