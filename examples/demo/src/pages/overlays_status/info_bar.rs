use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_info_bar_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let dur_opt = if app.toast_auto_close {
        Some(app.toast_duration_ms)
    } else {
        None
    };

    let code = format!(
        r#"// 1. Global toast configuration carried on FluentTheme (just like theme & motion!)
let t = FluentTheme::dark().with_toast(FluentToastConfig {{
    position: InfoBarPosition::{:?},
    duration_ms: {:?},
    show_progress: {},
}});

// 2. Push a toast inheriting global defaults OR overriding position per launch:
self.toasts.push_with_theme(
    t,
    InfoBarSeverity::Success,
    "Changes saved",
    "Auto-dismisses cleanly when the bottom progress bar finishes.",
    {:?}, // None = inherit global, Some(pos) = per-toast override
);

// 3. Render inside your canvas container so toasts never collide with titlebar buttons:
info_bar_overlay_themed(t, &self.toasts, on_dismiss)"#,
        app.toast_pos, dur_opt, app.toast_show_progress, app.toast_override_pos
    );

    let typical_code = r#"// Configure global toast placement once on FluentTheme:
let theme = FluentTheme::dark()
    .with_toast_position(InfoBarPosition::BottomRight)
    .with_toast_duration(Some(4000));

// Launch a normal toast (uses global BottomRight):
self.toasts.push_with_theme(theme, InfoBarSeverity::Info, "Synced", "Workspace is up to date.", None);

// Override position for a single high-priority alert:
self.toasts.push_with_theme(
    theme,
    InfoBarSeverity::Error,
    "Offline",
    "Reconnecting to server...",
    Some(InfoBarPosition::Top),
);"#;

    let pos_override = app.toast_override_pos;
    let active_launch_label = match pos_override {
        Some(p) => format!("Per-toast override: {}", p.label()),
        None => format!("Inheriting global: {}", app.toast_pos.label()),
    };

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            group_layout()
                .gap(SpacingSize::Sm)
                .child(push_button(
                    t,
                    "ib-info",
                    "Info Toast",
                    ButtonVariant::Standard,
                    cx.listener(move |this, _, _, cx| {
                        this.push_toast_with_position(
                            InfoBarSeverity::Info,
                            "Sync started",
                            "Background indexing is running.",
                            pos_override,
                            cx,
                        );
                    }),
                ))
                .child(push_button(
                    t,
                    "ib-ok",
                    "Success Toast",
                    ButtonVariant::Primary,
                    cx.listener(move |this, _, _, cx| {
                        this.push_toast_with_position(
                            InfoBarSeverity::Success,
                            "Saved successfully",
                            "All workspace settings were persisted.",
                            pos_override,
                            cx,
                        );
                    }),
                ))
                .child(push_button(
                    t,
                    "ib-warn",
                    "Warning Toast",
                    ButtonVariant::Standard,
                    cx.listener(move |this, _, _, cx| {
                        this.push_toast_with_position(
                            InfoBarSeverity::Warning,
                            "Rate limit near",
                            "85% of hourly API quota consumed.",
                            pos_override,
                            cx,
                        );
                    }),
                ))
                .child(push_button(
                    t,
                    "ib-err",
                    "Error Toast",
                    ButtonVariant::Danger,
                    cx.listener(move |this, _, _, cx| {
                        this.push_toast_with_position(
                            InfoBarSeverity::Error,
                            "Connection failed",
                            "Unable to reach remote worker endpoint.",
                            pos_override,
                            cx,
                        );
                    }),
                ))
                .build(),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(badge(
                    rgba_with_alpha(t.accent, 0.14),
                    t.accent,
                    active_launch_label,
                ))
                .child(push_button(
                    t,
                    "ib-demo-multi",
                    "Launch TopLeft + BottomRight Pair",
                    ButtonVariant::Outlined,
                    cx.listener(|this, _, _, cx| {
                        this.push_toast_with_position(
                            InfoBarSeverity::Info,
                            "Override: Top Left",
                            "Explicit per-toast position override.",
                            Some(InfoBarPosition::TopLeft),
                            cx,
                        );
                        this.push_toast_with_position(
                            InfoBarSeverity::Success,
                            "Override: Bottom Right",
                            "Simultaneous toast in a different corner.",
                            Some(InfoBarPosition::BottomRight),
                            cx,
                        );
                    }),
                )),
        )
        .child(info_bar_toast_card(
            t,
            9999,
            InfoBarSeverity::Info,
            "Inline Toast Preview",
            "Live toasts sit inside the canvas viewport with full hitbox occlusion so close clicks never bleed through.",
            dur_opt,
            Some(0.68),
            app.toast_show_progress,
            None,
        ));

    let pos_to_id = |p: InfoBarPosition| match p {
        InfoBarPosition::Top => "top",
        InfoBarPosition::Bottom => "bot",
        InfoBarPosition::TopLeft => "tl",
        InfoBarPosition::TopRight => "tr",
        InfoBarPosition::BottomLeft => "bl",
        InfoBarPosition::BottomRight => "br",
    };
    let id_to_pos = |s: &str| match s {
        "top" => InfoBarPosition::Top,
        "bot" => InfoBarPosition::Bottom,
        "tl" => InfoBarPosition::TopLeft,
        "bl" => InfoBarPosition::BottomLeft,
        "br" => InfoBarPosition::BottomRight,
        _ => InfoBarPosition::TopRight,
    };

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "global_position (t.toast)",
            Some(app.toast_pos.label().into()),
            param_segment(
                t,
                "ib-gpos",
                &[
                    ("tl", "TopL"),
                    ("top", "Top"),
                    ("tr", "TopR"),
                    ("bl", "BotL"),
                    ("bot", "Bot"),
                    ("br", "BotR"),
                ],
                pos_to_id(app.toast_pos),
                cx.listener(move |this, v: &String, _, cx| {
                    this.toast_pos = id_to_pos(v);
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "per_toast_override",
            Some(
                app.toast_override_pos
                    .map(|p| p.label())
                    .unwrap_or("Inherit")
                    .into(),
            ),
            param_segment(
                t,
                "ib-opos",
                &[
                    ("inh", "Inherit"),
                    ("tl", "TopL"),
                    ("tr", "TopR"),
                    ("bl", "BotL"),
                    ("br", "BotR"),
                    ("bot", "Bottom"),
                ],
                app.toast_override_pos.map(pos_to_id).unwrap_or("inh"),
                cx.listener(move |this, v: &String, _, cx| {
                    this.toast_override_pos = if v == "inh" {
                        None
                    } else {
                        Some(id_to_pos(v))
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "auto_close",
            param_switch(
                t,
                "ib-ac",
                app.toast_auto_close,
                cx.listener(|this, _, _, cx| {
                    this.toast_auto_close = !this.toast_auto_close;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "duration_ms",
            Some(format!("{} ms", app.toast_duration_ms).into()),
            param_segment(
                t,
                "ib-dur",
                &[("2000", "2s"), ("4000", "4s"), ("7000", "7s")],
                &app.toast_duration_ms.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.toast_duration_ms = v.parse().unwrap_or(4000);
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "show_progress",
            param_switch(
                t,
                "ib-prog",
                app.toast_show_progress,
                cx.listener(|this, _, _, cx| {
                    this.toast_show_progress = !this.toast_show_progress;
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
            "FEEDBACK & STATUS",
            "InfoBar & In-App Toasts",
            "Global `FluentToastConfig` on `FluentTheme` with per-toast position overrides, auto-close timeout, live countdown progress bar, and full hitbox occlusion.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "st-infobar",
                title: "InfoBarManager, FluentToastConfig & info_bar_overlay_themed",
                qt_equiv: "InfoBar / InfoBarManager",
                summary: "Set default toast placement globally on `FluentTheme`, then optionally override the corner on any individual toast launch.",
                props: &[
                    PropDoc::new("FluentTheme::toast", "FluentToastConfig", "TopRight / 4s", "Global position, default duration, and progress bar setting."),
                    PropDoc::new("InfoBarOptions::position", "Option<InfoBarPosition>", "None", "Optional per-toast position override (`None` inherits global)."),
                    PropDoc::new("duration_ms", "Option<u64>", "Some(4000)", "Auto-close timeout in ms (`None` keeps toast persistent)."),
                    PropDoc::new("show_progress", "bool", "true", "Displays an animated remaining-time bar along the bottom edge."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Info tone & countdown fill"),
                    StyleTokenDoc::color("t.success", t.success, "Success tone & countdown fill"),
                    StyleTokenDoc::color("t.warning", t.warning, "Warning tone & countdown fill"),
                    StyleTokenDoc::color("t.danger", t.danger, "Error tone & countdown fill"),
                ],
                style_notes: &[
                    "Mount `info_bar_overlay_themed` inside your content canvas so top-right toasts stay cleanly below the frameless titlebar.",
                    "Each toast card calls `.occlude()` and stops mouse-down propagation so clicking `×` never bleeds through.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
