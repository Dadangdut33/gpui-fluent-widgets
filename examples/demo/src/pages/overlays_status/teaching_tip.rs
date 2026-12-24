use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_teaching_tip_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let paired_placement = app.tip_tail.recommended_placement();
    let code = format!(
        r#"// Tail position pairs automatically with popover placement:
let tail = TeachingTipTailPosition::{:?};
let placement = tail.recommended_placement(); // PopoverPlacement::{:?}

teaching_tip_view_rich(
    t,
    Some("sparkles"),
    Some("TIP · {} OF 3".into()),
    "Feature Walkthrough",
    "Accent hero header, prominent directional beak tail, and multi-step action footer.",
    tail,
    Some(("Next tip".into(), Box::new(on_next))),
    Some(Box::new(on_close)),
)"#,
        app.tip_tail,
        paired_placement,
        (app.tip_step % 3) + 1
    );

    let typical_code = r#"// Pair tail direction with PopupWindowOptions::placement via recommended_placement():
let tail = TeachingTipTailPosition::Bottom;
let opts = PopupWindowOptions {
    placement: tail.recommended_placement(), // PopoverPlacement::Top (above target, beak pointing down)
    gap_px: 6.0,
    surface_bg: Some(t.bg_popup),
    ..Default::default()
};
self.popups.open("walkthrough", window, cx.entity().clone(), opts, None, render_tip, on_close, cx);"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.0))
        .child(
            Center::new()
                .h(px(110.0))
                .child(popover_anchor(
                    &app.popups.anchors,
                    ActivePopover::TeachingTip.anchor_key(),
                    push_button(
                        t,
                        "tt-demo-btn",
                        "Show TeachingTip",
                        ButtonVariant::Primary,
                        cx.listener(|this, _, win, cx| {
                            this.toggle_popover(ActivePopover::TeachingTip, win, cx);
                        }),
                    ),
                ))
                .build(),
        )
        .child(badge(
            rgba_with_alpha(t.accent, 0.14),
            t.accent,
            format!("Tail: {:?}  →  PopoverPlacement::{:?}", app.tip_tail, paired_placement),
        ))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child("TeachingTip automatically opens on the opposite side of its beak tail so the pointer always aims cleanly at the anchor."),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "tail_position",
            Some(format!("{:?}", app.tip_tail).into()),
            param_segment(
                t,
                "tt-tail",
                &[
                    ("top", "Top"),
                    ("bot", "Bottom"),
                    ("left", "Left"),
                    ("right", "Right"),
                    ("none", "None"),
                ],
                match app.tip_tail {
                    TeachingTipTailPosition::Bottom => "bot",
                    TeachingTipTailPosition::Left => "left",
                    TeachingTipTailPosition::Right => "right",
                    TeachingTipTailPosition::None => "none",
                    _ => "top",
                },
                cx.listener(|this, v: &String, win, cx| {
                    this.tip_tail = match v.as_str() {
                        "bot" => TeachingTipTailPosition::Bottom,
                        "left" => TeachingTipTailPosition::Left,
                        "right" => TeachingTipTailPosition::Right,
                        "none" => TeachingTipTailPosition::None,
                        _ => TeachingTipTailPosition::Top,
                    };
                    if this.is_popover_open(ActivePopover::TeachingTip) {
                        this.open_popover(ActivePopover::TeachingTip, win, cx);
                    } else {
                        cx.notify();
                    }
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
            "TeachingTip",
            "Guided onboarding callout featuring an accent hero banner, step badge, prominent vector beak tail, and primary/dismiss footer.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "ov-teaching-tip",
                title: "teaching_tip_view & teaching_tip_view_rich",
                qt_equiv: "TeachingTip / TeachingTipView",
                summary: "Clearly distinct from compact Flyout: designed for feature walkthroughs and contextual onboarding.",
                props: &[
                    PropDoc::new("tail", "TeachingTipTailPosition", "Top", "Top, Bottom, Left, Right, or None directional beak."),
                    PropDoc::new("step_badge", "Option<SharedString>", "None", "Optional eyebrow pill such as `TIP · 1 OF 3`."),
                    PropDoc::new("primary_action", "Option<(SharedString, ClickHandler)>", "None", "Primary CTA button rendered in the footer bar."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Hero header tint, icon emblem & perimeter border"),
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Callout body fill"),
                ],
                style_notes: &["Tail geometry is drawn natively via GPUI `PathBuilder` and tinted to blend seamlessly into the hero header when positioned on Top."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
