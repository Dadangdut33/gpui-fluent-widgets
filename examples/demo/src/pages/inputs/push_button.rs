use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch, variant_section,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_push_button_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// Controlled PushButton variant
push_button(
    t, "save-btn", "Click Me ({})",
    ButtonVariant::{:?},
    on_click,
);

// SplitButton anchored properly with popover_anchor
popover_anchor(
    &self.popups.anchors,
    "split-btn-menu",
    split_push_button(t, "split-a", "split-b", "Split Action", false, on_primary, on_menu),
);"#,
        app.click_count, app.btn_variant
    );

    let typical_code = r#"// Standard, Primary, Toggle, Pill, Split, and Progress buttons:
group_layout()
    .gap(SpacingSize::Sm)
    .child(push_button(t, "ok", "Save", ButtonVariant::Primary, on_save))
    .child(push_button(t, "del", "Delete", ButtonVariant::Danger, on_delete))
    .child(toggle_push_button(t, "pin", "Pinned", self.pinned, false, on_toggle))
    .child(pill_push_button(t, "flt", "Active", self.active, on_filter))
    .build()"#;

    let main_btn = if app.btn_disabled {
        guarded_btn(
            t,
            "pb-main",
            false,
            ActionGuard::disabled("Disabled via Properties switch"),
            |_, _, _| {},
        )
        .child("Disabled Action")
        .into_any_element()
    } else {
        push_button(
            t,
            "pb-main",
            format!("Click Me ({})", app.click_count),
            app.btn_variant,
            cx.listener(|this, _, _, cx| {
                this.click_count += 1;
                cx.notify();
            }),
        )
        .into_any_element()
    };

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "PushButton Variants",
            "Interactive variant selector + Standard, Primary, Outlined, Filled, Danger, and Text styles",
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(div().flex().items_center().gap(px(8.0)).child(main_btn))
                .child(
                    group_layout()
                        .gap(SpacingSize::Sm)
                        .child(push_button(t, "pb-v-std", "Standard", ButtonVariant::Standard, |_, _, _| {}))
                        .child(push_button(t, "pb-v-pri", "Primary", ButtonVariant::Primary, |_, _, _| {}))
                        .child(push_button(t, "pb-v-out", "Outlined", ButtonVariant::Outlined, |_, _, _| {}))
                        .child(push_button(t, "pb-v-fil", "Filled", ButtonVariant::Filled, |_, _, _| {}))
                        .child(push_button(t, "pb-v-dng", "Danger", ButtonVariant::Danger, |_, _, _| {}))
                        .child(push_button(t, "pb-v-txt", "Text", ButtonVariant::Text, |_, _, _| {}))
                        .build(),
                ),
        ))
        .child(variant_section(
            t,
            "Toggle & Pill Buttons",
            "Stateful binary toggles and rounded pill toggles",
            group_layout()
                .gap(SpacingSize::Sm)
                .child(toggle_push_button(
                    t,
                    "pb-tog",
                    if app.toggle_on { "Toggle: On" } else { "Toggle: Off" },
                    app.toggle_on,
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.toggle_on = !this.toggle_on;
                        cx.notify();
                    }),
                ))
                .child(pill_push_button(
                    t,
                    "pb-pill",
                    "Pill Button",
                    app.pill_selected,
                    cx.listener(|this, _, _, cx| {
                        this.pill_selected = !this.pill_selected;
                        cx.notify();
                    }),
                ))
                .build(),
        ))
        .child(variant_section(
            t,
            "Split Button",
            "Primary click target paired with a properly anchored dropdown menu",
            popover_anchor(
                &app.popups.anchors,
                ActivePopover::SplitBtnMenu.anchor_key(),
                split_push_button(
                    t,
                    "pb-split-a",
                    "pb-split-b",
                    "Split Action",
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.push_toast(
                            InfoBarSeverity::Info,
                            "SplitButton",
                            "Primary action clicked.",
                            cx,
                        );
                    }),
                    cx.listener(|this, _, win, cx| {
                        this.toggle_popover(ActivePopover::SplitBtnMenu, win, cx);
                    }),
                ),
            ),
        ))
        .child(variant_section(
            t,
            "Progress Action Button",
            "Displays live completion fill inside the button surface",
            progress_button(
                t,
                "pb-prog",
                if app.btn_running {
                    "Uploading..."
                } else {
                    "Upload Bundle"
                },
                app.btn_progress,
                app.btn_running,
                cx.listener(|this, _, _, cx| {
                    this.start_button_progress(cx);
                }),
            ),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "variant",
            Some(format!("{:?}", app.btn_variant).into()),
            param_segment(
                t,
                "pb-var",
                &[
                    ("std", "Standard"),
                    ("pri", "Primary"),
                    ("dng", "Danger"),
                    ("txt", "Text"),
                ],
                match app.btn_variant {
                    ButtonVariant::Primary => "pri",
                    ButtonVariant::Danger => "dng",
                    ButtonVariant::Text => "txt",
                    _ => "std",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.btn_variant = match v.as_str() {
                        "pri" => ButtonVariant::Primary,
                        "dng" => ButtonVariant::Danger,
                        "txt" => ButtonVariant::Text,
                        _ => ButtonVariant::Standard,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "disabled",
            param_switch(
                t,
                "pb-dis",
                app.btn_disabled,
                cx.listener(|this, _, _, cx| {
                    this.btn_disabled = !this.btn_disabled;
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
            "INPUTS",
            "PushButton",
            "Standard, Primary, Outlined, Filled, Danger, Text, Toggle, Pill, Split, and Progress buttons with integrated Fluent press states.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-button",
                title: "push_button & ButtonVariant",
                qt_equiv: "PushButton / PrimaryPushButton / SplitPushButton",
                summary: "Fluent Design buttons organized by variant with guarded tooltips, toggle states, anchored split menus, and inline progress.",
                props: &[
                    PropDoc::new("variant", "ButtonVariant", "Standard", "Standard, Primary, Outlined, Filled, Transparent, Glass, Danger, or Text."),
                    PropDoc::new("ActionGuard", "struct", "ready", "Disables button and displays an explanatory hover tooltip."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Primary fill"),
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Standard button fill"),
                    StyleTokenDoc::color("t.danger", t.danger, "Danger button fill"),
                ],
                style_notes: &[
                    "Wrap `split_push_button` with its own `popover_anchor` key so its menu aligns directly below the split button.",
                    "Pair with `ActionGuard::check(cond, ready_tip, disabled_reason)` for self-documenting disabled states.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
