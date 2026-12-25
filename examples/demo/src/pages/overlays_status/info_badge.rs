use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
    variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_info_badge_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"// 1. Numeric InfoBadge
info_badge_overlay(btn, info_badge(t, InfoBadgeLevel::{:?}, "12"), InfoBadgePosition::{:?});

// 2. Dot InfoBadge
info_badge_overlay(btn, dot_info_badge(t, InfoBadgeLevel::{:?}, 9.0), InfoBadgePosition::{:?});

// 3. Icon InfoBadge
icon_info_badge(t, InfoBadgeLevel::{:?}, "check", 22.0);"#,
        app.badge_level, app.badge_pos, app.badge_level, app.badge_pos, app.badge_level
    );

    let typical_code = r#"info_badge_overlay(
    push_button(t, "inbox", "Messages", ButtonVariant::Standard, on_open),
    info_badge(t, InfoBadgeLevel::Attention, "4"),
    InfoBadgePosition::TopRight,
)"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Numeric InfoBadge",
            "Unread counter pill overlaid on a button",
            info_badge_overlay(
                push_button(
                    t,
                    "bdg-inbox",
                    "Inbox",
                    ButtonVariant::Standard,
                    |_, _, _| {},
                ),
                info_badge(t, app.badge_level, "12"),
                app.badge_pos,
            ),
        ))
        .child(variant_section(
            t,
            "Dot InfoBadge",
            "Minimal status indicator dot",
            info_badge_overlay(
                push_button(
                    t,
                    "bdg-sync",
                    "Sync Status",
                    ButtonVariant::Standard,
                    |_, _, _| {},
                ),
                dot_info_badge(t, app.badge_level, 9.0),
                app.badge_pos,
            ),
        ))
        .child(variant_section(
            t,
            "Icon InfoBadge",
            "Circular semantic icon badge",
            group_layout()
                .gap(SpacingSize::Md)
                .child(icon_info_badge(t, app.badge_level, "check", 22.0))
                .child(icon_info_badge(
                    t,
                    InfoBadgeLevel::Warning,
                    "alert-triangle",
                    22.0,
                ))
                .child(icon_info_badge(t, InfoBadgeLevel::Error, "close", 22.0))
                .build(),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "level",
            Some(format!("{:?}", app.badge_level).into()),
            param_segment(
                t,
                "bdg-lvl",
                &[
                    ("att", "Accent"),
                    ("ok", "Success"),
                    ("wrn", "Warn"),
                    ("err", "Error"),
                ],
                match app.badge_level {
                    InfoBadgeLevel::Success => "ok",
                    InfoBadgeLevel::Warning => "wrn",
                    InfoBadgeLevel::Error => "err",
                    _ => "att",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.badge_level = match v.as_str() {
                        "ok" => InfoBadgeLevel::Success,
                        "wrn" => InfoBadgeLevel::Warning,
                        "err" => InfoBadgeLevel::Error,
                        _ => InfoBadgeLevel::Attention,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "position",
            Some(format!("{:?}", app.badge_pos).into()),
            param_segment(
                t,
                "bdg-pos",
                &[("tr", "TopR"), ("br", "BotR"), ("tl", "TopL")],
                match app.badge_pos {
                    InfoBadgePosition::BottomRight => "br",
                    InfoBadgePosition::TopLeft => "tl",
                    _ => "tr",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.badge_pos = match v.as_str() {
                        "br" => InfoBadgePosition::BottomRight,
                        "tl" => InfoBadgePosition::TopLeft,
                        _ => InfoBadgePosition::TopRight,
                    };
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
            "InfoBadge",
            "Numeric, dot, and icon notification badges attachable to any target element.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "st-infobadge",
                title: "info_badge / dot_info_badge / icon_info_badge",
                qt_equiv: "InfoBadge / DotInfoBadge / IconInfoBadge",
                summary: "Compact corner overlays showing unread counts or status dots.",
                props: &[
                    PropDoc::new("level", "InfoBadgeLevel", "Attention", "Attention, Info, Success, Warning, or Error."),
                    PropDoc::new("position", "InfoBadgePosition", "TopRight", "Corner placement over the target widget."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.accent", t.accent, "Attention badge color")],
                style_notes: &["Contrast text automatically switches between black and white on dark/light themes."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
