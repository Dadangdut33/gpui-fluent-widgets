use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_tooltip_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let cfg = TooltipConfig {
        label: if app.tip_multiline {
            "Multi-line Fluent tooltip that wraps gracefully across lines to explain complex controls.".into()
        } else {
            "Quick Command Palette".into()
        },
        shortcut: Some("Ctrl+K".into()),
        position: app.tip_pos,
        variant: app.tip_variant,
        with_arrow: app.tip_with_arrow,
        multiline: app.tip_multiline,
        max_width_px: 230.0,
        disabled: app.tip_disabled,
        opened: if app.tip_always_open {
            Some(true)
        } else {
            None
        },
        follow_cursor: app.tip_follow_cursor,
    };

    let code = format!(
        r#"let cfg = TooltipConfig::new("Quick Command Palette")
    .shortcut("Ctrl+K")
    .position(ToolTipPosition::{:?})
    .variant(TooltipVariant::{:?})
    .with_arrow({})
    .multiline({}, 230.0)
    .disabled({})
    .follow_cursor({}) // false = anchors to component at `position` (default)
    .opened({:?});     // None = hover-only (default), Some(bool) = controlled

fluent_tooltip_host(t, "tip-host", &cfg, trigger_button)"#,
        cfg.position,
        cfg.variant,
        cfg.with_arrow,
        cfg.multiline,
        cfg.disabled,
        cfg.follow_cursor,
        cfg.opened
    );

    let typical_code = r#"// Default component-anchored hover tooltip (honors `position`):
fluent_tooltip_host(
    t,
    "copy-tip",
    &TooltipConfig::new("Copy to clipboard")
        .shortcut("Ctrl+C")
        .position(ToolTipPosition::Top),
    icon_button,
);

// Or opt into mouse-cursor tracking:
fluent_tooltip_host(
    t,
    "cursor-tip",
    &TooltipConfig::new("Follows pointer").follow_cursor(true),
    canvas_area,
)"#;

    let preview = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            Center::new()
                .h(px(140.0))
                .child(fluent_tooltip_host(
                    t,
                    "demo-tooltip-host",
                    &cfg,
                    push_button(
                        t,
                        "tip-btn",
                        if app.tip_always_open {
                            "Tooltip Controlled Open"
                        } else {
                            "Hover Me for Tooltip"
                        },
                        ButtonVariant::Primary,
                        |_, _, _| {},
                    ),
                ))
                .build(),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(if app.tip_always_open {
                    format!(
                        "Mode: Controlled (`opened: Some(true)`) anchored at {:?}.",
                        app.tip_pos
                    )
                } else if app.tip_follow_cursor {
                    "Mode: Hover (`follow_cursor: true`). Tooltip tracks the mouse pointer.".to_string()
                } else {
                    format!(
                        "Mode: Hover anchored to component (`position: {:?}`). Change Position in Properties and hover!",
                        app.tip_pos
                    )
                }),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "follow_cursor",
            param_switch(
                t,
                "tp-fcur",
                app.tip_follow_cursor,
                cx.listener(|this, _, _, cx| {
                    this.tip_follow_cursor = !this.tip_follow_cursor;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "controlled_open",
            param_switch(
                t,
                "tp-open",
                app.tip_always_open,
                cx.listener(|this, _, _, cx| {
                    this.tip_always_open = !this.tip_always_open;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "position",
            Some(format!("{:?}", app.tip_pos).into()),
            param_segment(
                t,
                "tp-pos",
                &[("t", "Top"), ("b", "Bottom"), ("l", "Left"), ("r", "Right")],
                match app.tip_pos {
                    ToolTipPosition::Bottom => "b",
                    ToolTipPosition::Left => "l",
                    ToolTipPosition::Right => "r",
                    _ => "t",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.tip_pos = match v.as_str() {
                        "b" => ToolTipPosition::Bottom,
                        "l" => ToolTipPosition::Left,
                        "r" => ToolTipPosition::Right,
                        _ => ToolTipPosition::Top,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "variant",
            Some(format!("{:?}", app.tip_variant).into()),
            param_segment(
                t,
                "tp-var",
                &[
                    ("def", "Default"),
                    ("acc", "Accent"),
                    ("drk", "Dark"),
                    ("ok", "Success"),
                ],
                match app.tip_variant {
                    TooltipVariant::Accent => "acc",
                    TooltipVariant::Dark => "drk",
                    TooltipVariant::Success => "ok",
                    _ => "def",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.tip_variant = match v.as_str() {
                        "acc" => TooltipVariant::Accent,
                        "drk" => TooltipVariant::Dark,
                        "ok" => TooltipVariant::Success,
                        _ => TooltipVariant::Default,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "with_arrow",
            param_switch(
                t,
                "tp-arr",
                app.tip_with_arrow,
                cx.listener(|this, _, _, cx| {
                    this.tip_with_arrow = !this.tip_with_arrow;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "multiline",
            param_switch(
                t,
                "tp-ml",
                app.tip_multiline,
                cx.listener(|this, _, _, cx| {
                    this.tip_multiline = !this.tip_multiline;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "disabled",
            param_switch(
                t,
                "tp-dis",
                app.tip_disabled,
                cx.listener(|this, _, _, cx| {
                    this.tip_disabled = !this.tip_disabled;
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
            "Tooltip",
            "Hover-triggered by default with an optional controlled visibility mode, directional pointer arrow, shortcut badge, multiline wrapping, and semantic variants.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "ov-tooltip",
                title: "fluent_tooltip_host & TooltipConfig",
                qt_equiv: "ToolTip / FluentTooltip",
                summary: "Hover-only out of the box (`opened: None`), or controlled programmatically via `opened: Some(bool)`.",
                props: &[
                    PropDoc::new("position", "ToolTipPosition", "Top", "Top, Bottom, Left, Right, and corner placements anchored to the target component."),
                    PropDoc::new("follow_cursor", "bool", "false", "When `false`, hover tooltip anchors to the component at `position`; when `true`, tracks the mouse pointer."),
                    PropDoc::new("opened", "Option<bool>", "None", "`None` = hover trigger (default), `Some(true)` / `Some(false)` = controlled visibility."),
                    PropDoc::new("variant", "TooltipVariant", "Default", "Default, Accent, Dark, Success, Warning, or Danger."),
                    PropDoc::new("with_arrow", "bool", "true", "Draws a vector triangle arrow pointing at the target."),
                    PropDoc::new("shortcut", "Option<SharedString>", "None", "Renders an inline keyboard shortcut pill."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Default tooltip bubble"),
                    StyleTokenDoc::color("t.accent", t.accent, "Accent variant bubble"),
                ],
                style_notes: &["Defaults to hover mode — toggle `controlled_open` in Properties to lock the tooltip open while tuning placement or style."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
