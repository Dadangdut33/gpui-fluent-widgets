use super::demo_combobox_options;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 7. Select
// ---------------------------------------------------------------------------
pub(crate) fn render_select_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let open = app.is_popover_open(ActivePopover::Select);
    let opts = demo_combobox_options();
    let sel_lbl = app
        .select_value
        .as_deref()
        .and_then(|v| opts.iter().find(|o| o.value == v).map(|o| o.label.as_str()));

    let code = format!(
        r#"let cfg = SelectConfig {{
    placeholder: "Pick a language".into(),
    searchable: {},
    clearable: {},
    allow_deselect: {},
    check_pos: CheckIconPosition::{:?},
    ..Default::default()
}};

fluent_select_trigger(t, "sel", selected_label, &cfg, is_open, on_toggle, on_clear)"#,
        app.select_cfg.searchable,
        app.select_cfg.clearable,
        app.select_cfg.allow_deselect,
        app.select_cfg.check_pos
    );

    let typical_code = r#"// Inside your popup builder:
fluent_select_dropdown(
    t,
    "select-dd",
    &options,
    self.selected.as_deref(),
    &self.select_cfg,
    Some(self.search_input.clone().into_any_element()),
    query,
    cx.listener(|this, val: &String, _, cx| {
        this.selected = Some(val.clone());
        this.popups.close(cx);
        cx.notify();
    }),
)"#;

    let preview = div()
        .w(px(340.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::Select.anchor_key(),
            fluent_select_trigger(
                t,
                "demo-select-trig",
                sel_lbl,
                &app.select_cfg,
                open,
                cx.listener(|this, _, win, cx| {
                    this.toggle_popover(ActivePopover::Select, win, cx);
                }),
                Some(Box::new(cx.listener(|this, _, _, cx| {
                    this.select_value = None;
                    cx.notify();
                }))),
            ),
        ))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(format!("Selected value: {:?}", app.select_value)),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "searchable",
            param_switch(
                t,
                "sel-srch",
                app.select_cfg.searchable,
                cx.listener(|this, _, _, cx| {
                    this.select_cfg.searchable = !this.select_cfg.searchable;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "clearable",
            param_switch(
                t,
                "sel-clr",
                app.select_cfg.clearable,
                cx.listener(|this, _, _, cx| {
                    this.select_cfg.clearable = !this.select_cfg.clearable;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "allow_deselect",
            param_switch(
                t,
                "sel-desel",
                app.select_cfg.allow_deselect,
                cx.listener(|this, _, _, cx| {
                    this.select_cfg.allow_deselect = !this.select_cfg.allow_deselect;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "check_pos",
            Some(format!("{:?}", app.select_cfg.check_pos).into()),
            param_segment(
                t,
                "sel-cp",
                &[("l", "Left"), ("r", "Right")],
                if app.select_cfg.check_pos == CheckIconPosition::Left {
                    "l"
                } else {
                    "r"
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.select_cfg.check_pos = if v == "r" {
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
            "Select",
            "Single-choice dropdown select with optional search inside the popup, grouped options, disabled items, and clearable state.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-select",
                title: "fluent_select_trigger + fluent_select_dropdown",
                qt_equiv: "FluentSelect",
                summary: "Supports grouped options with subtitles/icons, optional in-popup filtering, and click-again deselection.",
                props: &[
                    PropDoc::new("searchable", "bool", "false", "Mounts a live search input at the top of the dropdown."),
                    PropDoc::new("clearable", "bool", "true", "Adds a quick clear `×` button to reset to `None`."),
                    PropDoc::new("allow_deselect", "bool", "true", "Clicking the already selected option deselects it."),
                    PropDoc::new("check_pos", "CheckIconPosition", "Left", "Checkmark alignment inside option rows."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Trigger fill"),
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Popup dropdown fill"),
                ],
                style_notes: &["Notice `COBOL (Legacy)` is marked `.disabled(true)` and automatically blocks selection."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
