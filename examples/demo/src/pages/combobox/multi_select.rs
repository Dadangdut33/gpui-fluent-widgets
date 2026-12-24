use super::demo_combobox_options;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 5. MultiSelect
// ---------------------------------------------------------------------------
pub(crate) fn render_multi_select_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let open = app.is_popover_open(ActivePopover::MultiSelect);
    let opts = demo_combobox_options();
    let code = format!(
        r#"let cfg = MultiSelectConfig {{
    max_values: {:?},
    hide_picked_options: {},
    searchable: {},
    clearable: {},
    pill_variant: PillVariant::{:?},
    ..Default::default()
}};

fluent_multi_select(
    t, "ms", &self.selected_values, &options, &cfg, is_open,
    Some(self.ms_search.clone().into_any_element()),
    on_open, on_remove, on_clear,
)"#,
        app.ms_cfg.max_values,
        app.ms_cfg.hide_picked_options,
        app.ms_cfg.searchable,
        app.ms_cfg.clearable,
        app.ms_cfg.pill_variant
    );

    let typical_code = r#"// Subscribe to inline search changes so typing opens & filters the dropdown:
cx.subscribe_in(&ms_search, window, |this, _, ev: &TextInputEvent, win, cx| {
    if let TextInputEvent::Changed(_) = ev {
        if !this.popups.is_open("multi-select") {
            this.open_multiselect_popup(win, cx);
        }
        cx.notify();
    }
});"#;

    let preview = div()
        .w(px(400.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::MultiSelect.anchor_key(),
            div()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, win, cx| {
                        cx.stop_propagation();
                        if !this.is_popover_open(ActivePopover::MultiSelect) {
                            this.open_popover(ActivePopover::MultiSelect, win, cx);
                        }
                    }),
                )
                .child(fluent_multi_select(
                    t,
                    "demo-ms",
                    &app.ms_selected,
                    &opts,
                    &app.ms_cfg,
                    open,
                    Some(app.ms_search_input.clone().into_any_element()),
                    cx.listener(|this, _, win, cx| {
                        this.toggle_popover(ActivePopover::MultiSelect, win, cx);
                    }),
                    cx.listener(|this, val: &String, _, cx| {
                        this.ms_selected.retain(|v| v != val);
                        cx.notify();
                    }),
                    Some(Box::new(cx.listener(|this, _, _, cx| {
                        this.ms_selected.clear();
                        cx.notify();
                    }))),
                )),
        ))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(format!("Selected values: {:?}", app.ms_selected)),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "hide_picked",
            param_switch(
                t,
                "ms-hp",
                app.ms_cfg.hide_picked_options,
                cx.listener(|this, _, _, cx| {
                    this.ms_cfg.hide_picked_options = !this.ms_cfg.hide_picked_options;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "searchable",
            param_switch(
                t,
                "ms-srch",
                app.ms_cfg.searchable,
                cx.listener(|this, _, _, cx| {
                    this.ms_cfg.searchable = !this.ms_cfg.searchable;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "max_values",
            Some(
                app.ms_cfg
                    .max_values
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| "Unlimited".into())
                    .into(),
            ),
            param_segment(
                t,
                "ms-max",
                &[("none", "∞"), ("2", "2"), ("4", "4")],
                match app.ms_cfg.max_values {
                    Some(2) => "2",
                    Some(4) => "4",
                    _ => "none",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.ms_cfg.max_values = v.parse().ok();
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
            "MultiSelect",
            "Multi-value combobox rendering selected items as removable Fluent pills with search filtering and max-count limits.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-multiselect",
                title: "fluent_multi_select + fluent_multi_select_dropdown",
                qt_equiv: "FluentMultiSelect",
                summary: "Click the chevron or type in the field to filter options; toggle checkable items inside the dropdown.",
                props: &[
                    PropDoc::new("max_values", "Option<usize>", "None", "Locks unselected options once the cap is reached."),
                    PropDoc::new("hide_picked_options", "bool", "false", "Hides already chosen items from the dropdown list."),
                    PropDoc::new("searchable", "bool", "true", "Embeds an inline bare `FluentTextInput` beside the pills."),
                    PropDoc::new("clearable", "bool", "true", "Clears all selected pills in one click."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "PillsInput container background"),
                    StyleTokenDoc::color("t.accent", t.accent, "Subtle pill tint & checkmark"),
                ],
                style_notes: &["Customize chip appearance via `MultiSelectConfig::pill_variant` (`Default`, `Subtle`, `Accent`, `Contrast`)."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
