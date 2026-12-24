use super::demo_combobox_options;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 4. ComboboxPopover
// ---------------------------------------------------------------------------
pub(crate) fn render_combobox_popover_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let open = app.is_popover_open(ActivePopover::ComboboxPopover);
    let opts = demo_combobox_options();
    let sel_lbl = app
        .cb_popover_selected
        .as_deref()
        .and_then(|v| opts.iter().find(|o| o.value == v).map(|o| o.label.as_str()));

    let code = format!(
        r#"popover_anchor(
    &self.popups.anchors,
    "cb-popover",
    combobox_popover_trigger(
        t, "cbpop-trig", selected_label, "Search & pick inside popover...",
        is_open, true, on_toggle, on_clear,
    ),
);

// Inside popup window (search input auto-focused):
combobox_popover_dropdown(
    t, "cbpop-dd", self.search_input.clone(), &options, query, selected,
    Some("Grouped Technologies"), Some("Press Esc to close"),
    CheckIconPosition::{:?}, on_select,
)"#,
        app.cb_check_pos
    );

    let typical_code = r#"// Keep the trigger compact while auto-focusing the search box inside the popup:
let search = cx.new(|cx| FluentTextInput::new("", "Filter items...", false, cx).with_bare(true));
self.popups.open(
    "cb-popover",
    window,
    cx.entity().clone(),
    PopupWindowOptions { surface_bg: Some(t.bg_popup), ..Default::default() },
    Some(search.focus_handle(cx)),
    move |app, _win, cx| {
        combobox_popover_dropdown(t, "dd", app.search.clone(), &opts, q, sel, None, None, CheckIconPosition::Left, on_pick).into_any_element()
    },
    on_close,
    cx,
);"#;

    let preview = div().w(px(340.0)).max_w_full().child(popover_anchor(
        &app.popups.anchors,
        ActivePopover::ComboboxPopover.anchor_key(),
        combobox_popover_trigger(
            t,
            "cbpop-trig-btn",
            sel_lbl,
            "Search & pick inside popover...",
            open,
            true,
            cx.listener(|this, _, win, cx| {
                this.toggle_popover(ActivePopover::ComboboxPopover, win, cx);
            }),
            Some(Box::new(cx.listener(|this, _, _, cx| {
                this.cb_popover_selected = None;
                cx.notify();
            }))),
        ),
    ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "check_pos",
            Some(format!("{:?}", app.cb_check_pos).into()),
            param_segment(
                t,
                "cbpop-cp",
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
            "ComboboxPopover",
            "Button trigger that opens a floating dropdown hosting an auto-focused search box, header, grouped options, and footer.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-popover",
                title: "combobox_popover_trigger + combobox_popover_dropdown",
                qt_equiv: "FluentComboboxPopover",
                summary: "Keeps the trigger compact while placing the live search input directly inside the dropdown popup.",
                props: &[
                    PropDoc::new("search_input", "impl IntoElement", "—", "Bare `FluentTextInput` focused automatically when the popup opens."),
                    PropDoc::new("header_text / footer_text", "Option<&str>", "None", "Optional header & footer slots inside the popup."),
                    PropDoc::new("clearable", "bool", "true", "Inline clear action on the trigger."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Trigger button surface"),
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Popup dropdown surface"),
                ],
                style_notes: &["Pass `Some(search_input.focus_handle(cx))` as `initial_focus` in `PopupWindowManager::open` so typing starts immediately on click."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
