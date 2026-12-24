use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 2. Popup Window page
pub(crate) fn render_popup_window_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// 1. Wrap any trigger with popover_anchor so its exact screen bounds are tracked
popover_anchor(
    &self.popups.anchors,
    "my-menu",
    dropdown_push_button(t, "btn", "Open Menu", false, on_click),
);

// 2. Open an auto-sizing floating popup window
self.popups.open(
    "my-menu",
    window,
    cx.entity().clone(),
    PopupWindowOptions {{
        placement: PopoverPlacement::BottomStart,
        auto_size: true,
        fit_content_width: true,
        follow_window: {}, // opt-in live reposition when parent window moves
        surface_bg: Some(t.bg_popup),
        motion: t.motion,
        ..Default::default()
    }},
    None,
    |app, _win, cx| round_menu(t, "rm", &actions, on_select).into_any_element(),
    |app, cx| {{ app.popups.mark_closed("my-menu"); cx.notify(); }},
    cx,
);"#,
        app.popup_follow_window
    );

    let typical_code = r#"// Wire parent window bounds & activation observers once in your root view constructor:
cx.observe_window_bounds(window, |this, win, cx| {
    if this.popups.handle_parent_bounds_changed(win, cx) {
        cx.notify();
    }
});
cx.observe_window_activation(window, |this, win, cx| {
    if !win.is_window_active() && this.popups.handle_parent_deactivated(cx) {
        cx.notify();
    }
});"#;

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(popover_anchor(
                    &app.popups.anchors,
                    ActivePopover::RoundMenu.anchor_key(),
                    dropdown_push_button(
                        t,
                        "pw-test-menu",
                        "Open RoundMenu",
                        false,
                        cx.listener(|this, _, win, cx| {
                            this.toggle_popover(ActivePopover::RoundMenu, win, cx);
                        }),
                    ),
                ))
                .child(popover_anchor(
                    &app.popups.anchors,
                    ActivePopover::Flyout.anchor_key(),
                    push_button(
                        t,
                        "pw-test-flyout",
                        "Open Flyout",
                        ButtonVariant::Primary,
                        cx.listener(|this, _, win, cx| {
                            this.toggle_popover(ActivePopover::Flyout, win, cx);
                        }),
                    ),
                )),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(if app.popup_follow_window {
                    "Window-follow is ON: open a popup and drag this window's titlebar to watch the popup track its anchor live."
                } else {
                    "Window-follow is OFF (default for best performance): dragging the window closes active popups cleanly."
                }),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "follow_window",
            param_switch(
                t,
                "pw-follow",
                app.popup_follow_window,
                cx.listener(|this, _, _, cx| {
                    this.popup_follow_window = !this.popup_follow_window;
                    this.popover_cfg.follow_window = this.popup_follow_window;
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
            "WINDOW",
            "PopupWindowManager",
            "Floating top-level popup windows (`WindowKind::PopUp`) with automatic content-tight sizing, crisp shadows, and optional live parent-window tracking.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "popup-window",
                title: "PopupWindowManager & popover_anchor",
                qt_equiv: "RoundMenu / Flyout Top-Level Window",
                summary: "Auto-measures rendered content dimensions and snaps the popup window pixel-exact so drop shadows hug the card with zero offset.",
                props: &[
                    PropDoc::new("auto_size", "bool", "true", "Automatically measures rendered content and resizes the popup window to fit tightly."),
                    PropDoc::new("fit_content_width", "bool", "false", "Also shrinks/expands width to intrinsic content width (ideal for menus and tooltips)."),
                    PropDoc::new("follow_window", "bool", "false", "Opt-in dynamic tracking that moves open popups smoothly when the parent window moves."),
                    PropDoc::new("surface_bg", "Option<Rgba>", "None", "Opaque root backdrop matching `t.bg_popup` to prevent edge seams at fractional DPI."),
                    PropDoc::new("placement", "PopoverPlacement", "BottomStart", "Supports all 12 placements with automatic display edge flip & clamping."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Popup surface fill"),
                    StyleTokenDoc::color("t.border_control", t.border_control, "Popup border stroke"),
                    StyleTokenDoc::motion("t.motion", "Smooth fade entrance animation"),
                ],
                style_notes: &[
                    "Leave `follow_window: false` (default) for transient menus so moving the window dismisses them cleanly without extra redraw overhead.",
                    "Enable `follow_window: true` for pinned popovers or floating inspectors that should travel alongside their anchor.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
