use super::demo_tree_select_nodes;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 10. TreeSelect
// ---------------------------------------------------------------------------
pub(crate) fn render_tree_select_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let open = app.is_popover_open(ActivePopover::TreeSelect);
    let nodes = demo_tree_select_nodes();
    let code = format!(
        r#"let cfg = TreeSelectConfig {{
    multiple: {},
    searchable: {},
    clearable: true,
    ..Default::default()
}};

fluent_tree_select_trigger(
    t, "ts", &nodes, &self.tree_select_state, &cfg, is_open, on_toggle, on_remove, on_clear
);

fluent_tree_select_dropdown(
    t, "ts-dd", &nodes, &self.tree_select_state, &cfg, Some(search_input), query, on_expand, on_select
)"#,
        app.ts_cfg.multiple, app.ts_cfg.searchable
    );

    let typical_code = r#"let tree = vec![
    TreeSelectNode::branch("src", "src/", vec![
        TreeSelectNode::leaf("main.rs", "main.rs").with_icon("code"),
        TreeSelectNode::leaf("lib.rs", "lib.rs").with_icon("code"),
    ]),
];
let mut state = TreeSelectState::new();
state.expanded.insert("src".into());
state.toggle_select("main.rs", false);"#;

    let preview = div()
        .w(px(380.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::TreeSelect.anchor_key(),
            fluent_tree_select_trigger(
                t,
                "demo-ts",
                &nodes,
                &app.tree_select_state,
                &app.ts_cfg,
                open,
                cx.listener(|this, _, win, cx| {
                    this.toggle_popover(ActivePopover::TreeSelect, win, cx);
                }),
                cx.listener(|this, val: &String, _, cx| {
                    this.tree_select_state.selected.retain(|v| v != val);
                    cx.notify();
                }),
                Some(Box::new(cx.listener(|this, _, _, cx| {
                    this.tree_select_state.selected.clear();
                    cx.notify();
                }))),
            ),
        ))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(format!(
                    "Selected nodes: {:?}",
                    app.tree_select_state.selected
                )),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "multiple",
            param_switch(
                t,
                "ts-mul",
                app.ts_cfg.multiple,
                cx.listener(|this, _, _, cx| {
                    this.ts_cfg.multiple = !this.ts_cfg.multiple;
                    if !this.ts_cfg.multiple && this.tree_select_state.selected.len() > 1 {
                        this.tree_select_state.selected.truncate(1);
                    }
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "searchable",
            param_switch(
                t,
                "ts-srch",
                app.ts_cfg.searchable,
                cx.listener(|this, _, _, cx| {
                    this.ts_cfg.searchable = !this.ts_cfg.searchable;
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
            "TreeSelect",
            "Hierarchical tree dropdown supporting expand/collapse branches, live search auto-expansion, and single or multi-select pills.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-tree-select",
                title: "fluent_tree_select_trigger + fluent_tree_select_dropdown",
                qt_equiv: "FluentTreeSelect",
                summary: "Browse nested project trees directly inside a floating dropdown with optional checkboxes and search filtering.",
                props: &[
                    PropDoc::new("multiple", "bool", "false", "Switches between single-value trigger and multi-pill selection with checkboxes."),
                    PropDoc::new("searchable", "bool", "true", "Filters the tree live and auto-expands matching ancestor branches."),
                    PropDoc::new("clearable", "bool", "true", "Clears all selected nodes in one click."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Checkbox & active row checkmark"),
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Tree dropdown card"),
                ],
                style_notes: &["Search matches any descendant node and automatically expands parent folders so matching leaves are always visible."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
