use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_slider, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_popover_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let open = app.is_popover_open(ActivePopover::FluentPopover);
    let code = format!(
        r#"let cfg = PopoverConfig {{
    placement: PopoverPlacement::{:?},
    width: PopoverWidth::Px(280.0),
    offset_px: {:.1},
    with_arrow: {},
    follow_window: {}, // opt-in parent window tracking
    title: Some("Quick Filter Popover".into()),
    ..Default::default()
}};

popover_anchor(
    &self.popups.anchors,
    "my-popover",
    push_button(t, "pop-btn", "Toggle Popover", ButtonVariant::Primary, on_toggle),
);

fluent_popover_surface(t, &cfg, body)"#,
        app.popover_cfg.placement,
        app.popover_cfg.offset_px,
        app.popover_cfg.with_arrow,
        app.popover_cfg.follow_window
    );

    let typical_code = r#"// Enable follow_window: true only when you want the popover to track window drags live:
let opts = PopupWindowOptions {
    placement: PopoverPlacement::Bottom,
    gap_px: 6.0,
    follow_window: false, // default false for minimal overhead
    surface_bg: Some(t.bg_popup),
    motion: t.motion,
    ..Default::default()
};
self.popups.open("filters", window, cx.entity().clone(), opts, None, render_body, on_close, cx);"#;

    let preview = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.0))
        .child(
            Center::new()
                .h(px(100.0))
                .child(popover_anchor(
                    &app.popups.anchors,
                    ActivePopover::FluentPopover.anchor_key(),
                    push_button(
                        t,
                        "ov-pop-trig",
                        if open {
                            "Close Popover"
                        } else {
                            "Toggle Popover"
                        },
                        ButtonVariant::Primary,
                        cx.listener(|this, _, win, cx| {
                            this.toggle_popover(ActivePopover::FluentPopover, win, cx);
                        }),
                    ),
                ))
                .build(),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(if app.popover_cfg.follow_window {
                    "follow_window ON — drag the application window while the popover is open to see it follow smoothly."
                } else {
                    "follow_window OFF (default) — toggle it On in Properties to test dynamic window tracking."
                }),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "placement",
            Some(format!("{:?}", app.popover_cfg.placement).into()),
            param_segment(
                t,
                "pop-pl",
                &[
                    ("bs", "Bottom"),
                    ("ts", "Top"),
                    ("rs", "Right"),
                    ("ls", "Left"),
                ],
                match app.popover_cfg.placement {
                    PopoverPlacement::Top | PopoverPlacement::TopStart => "ts",
                    PopoverPlacement::Right | PopoverPlacement::RightStart => "rs",
                    PopoverPlacement::Left | PopoverPlacement::LeftStart => "ls",
                    _ => "bs",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.popover_cfg.placement = match v.as_str() {
                        "ts" => PopoverPlacement::Top,
                        "rs" => PopoverPlacement::RightStart,
                        "ls" => PopoverPlacement::LeftStart,
                        _ => PopoverPlacement::Bottom,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "follow_window",
            param_switch(
                t,
                "pop-follow",
                app.popover_cfg.follow_window,
                cx.listener(|this, _, _, cx| {
                    this.popover_cfg.follow_window = !this.popover_cfg.follow_window;
                    this.popup_follow_window = this.popover_cfg.follow_window;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "with_arrow",
            param_switch(
                t,
                "pop-arr",
                app.popover_cfg.with_arrow,
                cx.listener(|this, _, _, cx| {
                    this.popover_cfg.with_arrow = !this.popover_cfg.with_arrow;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "offset_px",
            param_slider(
                t,
                "pop-off",
                app.popover_cfg.offset_px,
                0.0,
                16.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.popover_cfg.offset_px = *v;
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
            "OVERLAYS",
            "Popover",
            "General-purpose floating popover surface with 12 placements, rich interactive content, and optional parent-window tracking.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "ov-popover",
                title: "fluent_popover_surface & PopoverConfig",
                qt_equiv: "FluentPopover",
                summary: "Hosts arbitrary forms, sliders, toggles, or actions outside parent scroll clipping.",
                props: &[
                    PropDoc::new("placement", "PopoverPlacement", "BottomStart", "Top/Bottom/Left/Right × Start/Center/End."),
                    PropDoc::new("follow_window", "bool", "false", "Opt-in dynamic tracking that keeps the popover anchored while moving the parent window."),
                    PropDoc::new("width", "PopoverWidth", "Px(270.0)", "Auto, Target, or fixed pixel width."),
                    PropDoc::new("offset_px", "f32", "6.0", "Gap between trigger and popover surface."),
                    PropDoc::new("with_arrow", "bool", "true", "Adds an accent top bar pointer cue."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Popover surface"),
                    StyleTokenDoc::color("t.border_control", t.border_control, "Perimeter stroke"),
                ],
                style_notes: &["Also offers `fluent_popover_inline` when you want an in-window deferred overlay."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
