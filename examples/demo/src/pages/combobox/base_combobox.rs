use super::{demo_combobox_options, demo_plain_combobox_options};
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
    variant_section,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 3. Combobox (Plain default + With Icons & Groups section)
// ---------------------------------------------------------------------------
pub(crate) fn render_combobox_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let open_plain = app.is_popover_open(ActivePopover::ComboboxPrimitive);
    let open_rich = app.is_popover_open(ActivePopover::ComboboxRich);
    let plain_opts = demo_plain_combobox_options();
    let rich_opts = demo_combobox_options();

    let plain_lbl = plain_opts
        .iter()
        .find(|o| o.value == app.cb_prim_selected)
        .map(|o| o.label.as_str())
        .unwrap_or("Choose language...");
    let rich_opt = rich_opts.iter().find(|o| o.value == app.cb_rich_selected);
    let rich_lbl = rich_opt.map(|o| o.label.as_str()).unwrap_or("Choose...");
    let rich_icon = rich_opt.and_then(|o| o.icon);

    let code = format!(
        r#"// Resolve dropdown width from PopoverWidth (Target / Auto / Px / MatchAnchor)
let width_policy = {:?};
let (popup_w, fit_content_w) = width_policy.resolve(&self.popups.anchors, "lang-combo", 260.0);

// 1. Plain Combobox (text-only options, no icons)
let plain_options = vec![
    ComboboxOption::new("rust", "Rust"),
    ComboboxOption::new("zig", "Zig"),
    ComboboxOption::new("ts", "TypeScript"),
];

combobox_dropdown(
    t,
    None,
    None,
    combobox_options_list(
        t, "cb-plain", &plain_options, &[selected.clone()],
        state.active_index, CheckIconPosition::{:?}, 210.0, "Nothing found", on_select,
    ),
    None,
);"#,
        app.cb_popover_width, app.cb_check_pos
    );

    let typical_code = r#"// Trigger + dropdown using PopupWindowManager:
popover_anchor(
    &self.popups.anchors,
    "lang-combo",
    div()
        .id("lang-btn")
        .h(px(32.0)).px(px(10.0)).rounded(px(5.0))
        .bg(t.bg_input).border_1().border_color(t.border_control)
        .flex().items_center().justify_between()
        .child(selected_label)
        .child(combobox_chevron(t, is_open))
        .on_click(cx.listener(|this, _, win, cx| this.toggle_combo(win, cx))),
);"#;

    let plain_trigger = div()
        .id("cb-plain-trig")
        .w(px(300.0))
        .max_w_full()
        .h(px(32.0))
        .px(px(10.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(if open_plain {
            t.accent
        } else {
            t.border_control
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .on_click(cx.listener(|this, _, win, cx| {
            this.toggle_popover(ActivePopover::ComboboxPrimitive, win, cx);
        }))
        .child(
            div()
                .text_xs()
                .text_color(t.text_primary)
                .truncate()
                .child(plain_lbl.to_string()),
        )
        .child(combobox_chevron(t, open_plain));

    let rich_trigger = div()
        .id("cb-rich-trig")
        .w(px(300.0))
        .max_w_full()
        .h(px(32.0))
        .px(px(10.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(if open_rich {
            t.accent
        } else {
            t.border_control
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .on_click(cx.listener(|this, _, win, cx| {
            this.toggle_popover(ActivePopover::ComboboxRich, win, cx);
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.0))
                .min_w(px(0.0))
                .flex_1()
                .children(rich_icon.map(|ic| fluent_icon(ic, 13.0, t.accent)))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_primary)
                        .truncate()
                        .child(rich_lbl.to_string()),
                ),
        )
        .child(combobox_chevron(t, open_rich));

    let preview =
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(variant_section(
                t,
                "Plain Combobox",
                "Clean text-only options without icons or subtitles",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(popover_anchor(
                        &app.popups.anchors,
                        ActivePopover::ComboboxPrimitive.anchor_key(),
                        plain_trigger,
                    ))
                    .child(
                        group_layout()
                            .gap(SpacingSize::Sm)
                            .child(push_button(
                                t,
                                "cb-prev",
                                "Move Prev",
                                ButtonVariant::Standard,
                                cx.listener(|this, _, _, cx| {
                                    this.cb_state.move_prev(demo_plain_combobox_options().len());
                                    cx.notify();
                                }),
                            ))
                            .child(push_button(
                                t,
                                "cb-next",
                                "Move Next",
                                ButtonVariant::Standard,
                                cx.listener(|this, _, _, cx| {
                                    this.cb_state.move_next(demo_plain_combobox_options().len());
                                    cx.notify();
                                }),
                            ))
                            .child(badge(
                                t.bg_control,
                                t.text_secondary,
                                format!("active_index: {:?}", app.cb_state.active_index),
                            ))
                            .build(),
                    ),
            ))
            .child(variant_section(
                t,
                "Combobox with Icons & Groups",
                "Optional leading icons, descriptions, header, and footer",
                popover_anchor(
                    &app.popups.anchors,
                    ActivePopover::ComboboxRich.anchor_key(),
                    rich_trigger,
                ),
            ))
            .child(popover_anchor(
                &app.popups.anchors,
                "cb-ref-width-box",
                div()
                    .w_full()
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgba_with_alpha(
                        t.accent,
                        if t.is_dark { 0.10 } else { 0.07 },
                    ))
                    .border_1()
                    .border_color(rgba_with_alpha(t.accent, 0.35))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text_primary)
                            .child("Reference Container (`cb-ref-width-box`)"),
                    )
                    .child(div().text_size(px(10.5)).text_color(t.accent).child(
                        "Select \"Ref Box\" in popover_width to match this container's width",
                    )),
            ));

    let width_mode_id = match &app.cb_popover_width {
        PopoverWidth::Auto => "auto",
        PopoverWidth::Px(_) => "px",
        PopoverWidth::MatchAnchor { .. } => "ref",
        PopoverWidth::Target => "tgt",
    };
    let width_hint = match &app.cb_popover_width {
        PopoverWidth::Target => "Follow Trigger",
        PopoverWidth::Auto => "Auto Content",
        PopoverWidth::Px(_) => "Custom 440px",
        PopoverWidth::MatchAnchor { .. } => "Match Ref Box",
    };

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "popover_width",
            Some(width_hint.into()),
            param_segment(
                t,
                "cb-pw",
                &[
                    ("tgt", "Trigger"),
                    ("auto", "Auto"),
                    ("px", "440px"),
                    ("ref", "Ref Box"),
                ],
                width_mode_id,
                cx.listener(|this, v: &String, _, cx| {
                    this.cb_popover_width = match v.as_str() {
                        "auto" => PopoverWidth::Auto,
                        "px" => PopoverWidth::Px(440.0),
                        "ref" => PopoverWidth::match_anchor("cb-ref-width-box", 500.0),
                        _ => PopoverWidth::Target,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "check_pos",
            Some(format!("{:?}", app.cb_check_pos).into()),
            param_segment(
                t,
                "cb-cp",
                &[("l", "Left"), ("r", "Right")],
                if app.cb_check_pos == CheckIconPosition::Left {
                    "l"
                } else {
                    "r"
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.cb_check_pos = if v == "r" {
                        CheckIconPosition::Right
                    } else {
                        CheckIconPosition::Left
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
            "COMBOBOX",
            "Combobox",
            "Standard Fluent combobox with clean plain text items by default, plus optional icons, group headers, and descriptions.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-primitive",
                title: "Combobox Primitives",
                qt_equiv: "ComboBox / EditableComboBox",
                summary: "Power plain dropdowns, icon-enriched selectors, and custom command lists with shared Fluent styling.",
                props: &[
                    PropDoc::new("PopoverWidth", "Target | Auto | Px | MatchAnchor", "Target", "Matches trigger width, sizes naturally to content, uses custom px, or matches another anchored component's width."),
                    PropDoc::new("ComboboxOption", "struct", "—", "Plain `(value, label)` by default; chain `.with_icon()`, `.with_group()`, `.with_description()` when needed."),
                    PropDoc::new("ComboboxState", "struct", "None", "Tracks keyboard-navigated `active_index` with `move_next`/`move_prev`."),
                    PropDoc::new("CheckIconPosition", "Left | Right", "Left", "Places active checkmarks on the leading or trailing side."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Dropdown container background"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active option accent bar & checkmark"),
                ],
                style_notes: &["Omit `.with_icon()` and `.with_description()` for a clean minimal Windows 11 combobox, or attach them per item."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
