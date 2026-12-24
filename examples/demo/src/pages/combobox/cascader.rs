use super::demo_cascader_tree;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 2. Cascader
// ---------------------------------------------------------------------------
pub(crate) fn render_cascader_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let open = app.is_popover_open(ActivePopover::Cascader);
    let nodes = demo_cascader_tree();
    let code = format!(
        r#"let cfg = CascaderConfig {{
    separator: "{}".into(),
    show_full_path: {},
    change_on_select: {},
    clearable: {},
    ..Default::default()
}};

popover_anchor(
    &self.popups.anchors,
    "cascader",
    fluent_cascader_trigger(t, "casc-trig", &nodes, &self.cascader_state, &cfg, is_open, on_toggle, on_clear),
);

fluent_cascader_dropdown(t, "casc-dd", &nodes, &self.cascader_state, &cfg, on_pick)"#,
        app.cascader_cfg.separator,
        app.cascader_cfg.show_full_path,
        app.cascader_cfg.change_on_select,
        app.cascader_cfg.clearable
    );

    let typical_code = r#"let regions = vec![
    CascaderNode::branch("asia", "Asia", vec![
        CascaderNode::branch("jp", "Japan", vec![
            CascaderNode::leaf("tokyo", "Tokyo"),
            CascaderNode::leaf("osaka", "Osaka"),
        ]),
    ]),
];

// In your popup render callback:
fluent_cascader_dropdown(t, "reg", &regions, &self.cascader_state, &self.cascader_cfg, cx.listener(|this, (path, commit), _, cx| {
    this.cascader_state.active_path = path.clone();
    if *commit {
        this.cascader_state.selected_path = path.clone();
    }
    cx.notify();
}))"#;

    let preview = div()
        .w(px(340.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::Cascader.anchor_key(),
            fluent_cascader_trigger(
                t,
                "casc-trigger",
                &nodes,
                &app.cascader_state,
                &app.cascader_cfg,
                open,
                cx.listener(|this, _, win, cx| {
                    this.toggle_popover(ActivePopover::Cascader, win, cx);
                }),
                Some(Box::new(cx.listener(|this, _, _, cx| {
                    this.cascader_state.selected_path.clear();
                    this.cascader_state.active_path.clear();
                    cx.notify();
                }))),
            ),
        ))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(format!(
                    "Committed path: {:?}",
                    app.cascader_state.selected_path
                )),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "show_full_path",
            param_switch(
                t,
                "casc-fp",
                app.cascader_cfg.show_full_path,
                cx.listener(|this, _, _, cx| {
                    this.cascader_cfg.show_full_path = !this.cascader_cfg.show_full_path;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "change_on_select",
            param_switch(
                t,
                "casc-cos",
                app.cascader_cfg.change_on_select,
                cx.listener(|this, _, _, cx| {
                    this.cascader_cfg.change_on_select = !this.cascader_cfg.change_on_select;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "separator",
            Some(app.cascader_cfg.separator.clone()),
            param_segment(
                t,
                "casc-sep",
                &[(" / ", " / "), (" > ", " > "), (" · ", " · ")],
                app.cascader_cfg.separator.as_ref(),
                cx.listener(|this, v: &String, _, cx| {
                    this.cascader_cfg.separator = v.clone().into();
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
            "Cascader",
            "Multi-column hierarchical cascading selector inside an auto-sizing floating popup.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-cascader",
                title: "fluent_cascader_trigger + fluent_cascader_dropdown",
                qt_equiv: "FluentCascader",
                summary: "Expands child columns seamlessly beside their parent inside a unified Fluent popup card.",
                props: &[
                    PropDoc::new("show_full_path", "bool", "true", "Displays full path (`Asia / Japan / Tokyo`) or leaf label only."),
                    PropDoc::new("change_on_select", "bool", "false", "Commits intermediate branch nodes immediately when clicked."),
                    PropDoc::new("separator", "SharedString", "\" / \"", "Delimiter joining path segments."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Unified multi-column card"),
                    StyleTokenDoc::color("t.border_subtle", t.border_subtle, "Inter-column vertical dividers"),
                ],
                style_notes: &["Set `fit_content_width: true` on `PopupWindowOptions` so the popup widens automatically as deeper columns open."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
