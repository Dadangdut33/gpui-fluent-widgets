use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_slider,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 2. VIRTUALIZED LIST PAGE
// ===========================================================================
pub(crate) fn render_vlist_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"scrollable_virtualized_list_with_smooth(
    t, "vlist", self.items.clone(), &self.vlist_handle,
    {:.0}, self.selected.clone(), {:?}, on_select,
)"#,
        app.vlist_height, app.vlist_smooth_override
    );

    let typical_code = r#"let items: Arc<[ListItem]> = (1..=1000).map(|i| ListItem {
    id: format!("row-{i}"),
    title: format!("Item #{i}"),
    subtitle: Some("Virtualized row".into()),
    icon: Some("file"),
}).collect::<Vec<_>>().into();

scrollable_virtualized_list(t, "files", items, &self.vlist_handle, 260.0, self.selected.clone(), on_select)"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(scrollable_virtualized_list_with_smooth(
            t,
            "demo-vlist",
            app.vlist_items.clone(),
            &app.vlist_handle,
            app.vlist_height,
            app.selected_list.clone(),
            app.vlist_smooth_override,
            cx.listener(|this, id: &String, _, cx| {
                this.selected_list = Some(id.clone());
                cx.notify();
            }),
        ))
        .child(badge(
            t.bg_control,
            t.text_secondary,
            format!(
                "Total items: {} • Selected: {}",
                app.vlist_items.len(),
                app.selected_list.as_deref().unwrap_or("none")
            ),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "smooth_scroll",
            Some(
                match app.vlist_smooth_override {
                    None => "Inherit",
                    Some(true) => "Smooth",
                    Some(false) => "Instant",
                }
                .into(),
            ),
            param_segment(
                t,
                "vl-smscr",
                &[("inh", "Inherit"), ("on", "Smooth"), ("off", "Instant")],
                match app.vlist_smooth_override {
                    None => "inh",
                    Some(true) => "on",
                    Some(false) => "off",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.vlist_smooth_override = match v.as_str() {
                        "on" => Some(true),
                        "off" => Some(false),
                        _ => None,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "height_px",
            param_slider(
                t,
                "vl-h",
                app.vlist_height,
                140.0,
                340.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.vlist_height = *v;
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
            "DATA DISPLAY",
            "VirtualizedList",
            "Native GPUI `uniform_list` virtualized list rendering 500+ items at O(visible) cost.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-vlist",
                title: "scrollable_virtualized_list",
                qt_equiv: "ListView / ListWidget",
                summary: "Only lays out rows intersecting the viewport for lag-free scrolling.",
                props: &[
                    PropDoc::new(
                        "items",
                        "Arc<[ListItem]>",
                        "—",
                        "Shared slice of items with icon, label, and subtitle.",
                    ),
                    PropDoc::new(
                        "handle",
                        "&UniformListScrollHandle",
                        "—",
                        "Scroll state handle.",
                    ),
                    PropDoc::new(
                        "height_px",
                        "f32",
                        "220.0",
                        "Viewport height of the virtualized list.",
                    ),
                ],
                style_tokens: &[StyleTokenDoc::color(
                    "t.accent",
                    t.accent,
                    "Selected row indicator",
                )],
                style_notes: &[
                    "Pass `Arc<[ListItem]>` so re-renders clone only a reference count.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
