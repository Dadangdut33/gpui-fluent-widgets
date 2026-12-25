use super::table_data::build_sample_table_rows;
use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 1. HIGH-PERFORMANCE DATA TABLE PAGE
// ===========================================================================
pub(crate) fn render_data_table_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let dt = app.data_table.read(cx);
    let striped = dt.striped;
    let col_borders = dt.with_column_borders;
    let show_footer = dt.show_footer;
    let expandable = dt.expandable;
    let loading = dt.loading;
    let virtualized = dt.virtualized;
    let show_sx = dt.show_scrollbar_x;
    let show_sy = dt.show_scrollbar_y;
    let smooth_ov = dt.smooth_scroll;
    let density = dt.density;
    let sel_mode = dt.selection_mode;
    let row_cnt = dt.row_count();

    let code = format!(
        r#"let table = cx.new(|cx| {{
    let mut dt = FluentDataTable::new(t, columns, rows, cx);
    dt.density = TableDensity::{:?};
    dt.selection_mode = DataSelectionMode::{:?};
    dt.striped = {};
    dt.with_column_borders = {};
    dt.show_footer = {};
    dt.expandable = {};
    dt.virtualized = {};
    dt.show_scrollbar_x = {};
    dt.show_scrollbar_y = {};
    dt.smooth_scroll = {:?}; // None inherits t.scroll.smooth
    dt
}});"#,
        density,
        sel_mode,
        striped,
        col_borders,
        show_footer,
        expandable,
        virtualized,
        show_sx,
        show_sy,
        smooth_ov
    );

    let typical_code = r#"let columns = vec![
    DataTableColumn::new("name", "Engineer", 175.0).editable(true).aggregation(DataAggregation::Count),
    DataTableColumn::new("status", "Status", 110.0).kind(DataColumnKind::Badge),
    DataTableColumn::new("budget", "Budget", 110.0).kind(DataColumnKind::Currency).aggregation(DataAggregation::Sum),
];
let table = cx.new(|cx| FluentDataTable::new(t, columns, rows, cx));

cx.subscribe(&table, |this, _, ev: &DataTableEvent, cx| match ev {
    DataTableEvent::CellEdited { row_id, col_id, new_value } => { /* persist */ }
    DataTableEvent::RowsDeleted(ids) => { /* handle delete */ }
    _ => {}
});"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child("Click headers to sort (Shift+Click multi-sort) • Drag header dividers to resize • Double-click editable cells • Cached O(1) rendering for 5,000+ rows"),
                )
                .child(
                    group_layout()
                        .gap(SpacingSize::Xs)
                        .child(push_button(
                            t,
                            "dt-load-48",
                            "48 rows",
                            if row_cnt == 48 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Standard
                            },
                            cx.listener(|this, _, _, cx| {
                                this.data_table.update(cx, |dt, cx| {
                                    dt.set_rows(build_sample_table_rows(48), cx);
                                });
                                cx.notify();
                            }),
                        ))
                        .child(push_button(
                            t,
                            "dt-load-5000",
                            "Stress Test: 5,000 rows",
                            if row_cnt >= 5000 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Standard
                            },
                            cx.listener(|this, _, _, cx| {
                                this.data_table.update(cx, |dt, cx| {
                                    dt.set_rows(build_sample_table_rows(5000), cx);
                                });
                                this.push_toast(
                                    InfoBarSeverity::Success,
                                    "5,000 rows loaded",
                                    "Cached filtering, sorting & aggregation run smoothly in both Paginated and Virtual Scroll modes.",
                                    cx,
                                );
                                cx.notify();
                            }),
                        ))
                        .build(),
                ),
        )
        .child(app.data_table.clone());

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "view_mode",
            Some(
                if virtualized {
                    "Virtual Scroll"
                } else {
                    "Paginated"
                }
                .into(),
            ),
            param_segment(
                t,
                "dt-vm",
                &[("pag", "Paginated"), ("virt", "Virtual Scroll")],
                if virtualized { "virt" } else { "pag" },
                cx.listener(|this, v: &String, _, cx| {
                    let virt = v == "virt";
                    this.data_table.update(cx, |dt, cx| {
                        dt.virtualized = virt;
                        dt.page = 0;
                        cx.notify();
                    });
                }),
            ),
        ))
        .child(param_block(
            t,
            "selection",
            Some(format!("{:?}", sel_mode).into()),
            param_segment(
                t,
                "dt-sm",
                &[("mul", "Multi"), ("sng", "Single"), ("non", "None")],
                match sel_mode {
                    DataSelectionMode::Single => "sng",
                    DataSelectionMode::None => "non",
                    DataSelectionMode::Multiple => "mul",
                },
                cx.listener(|this, v: &String, _, cx| {
                    let next = match v.as_str() {
                        "sng" => DataSelectionMode::Single,
                        "non" => DataSelectionMode::None,
                        _ => DataSelectionMode::Multiple,
                    };
                    this.data_table.update(cx, |dt, cx| {
                        dt.selection_mode = next;
                        cx.notify();
                    });
                }),
            ),
        ))
        .child(param_block(
            t,
            "smooth_scroll",
            Some(
                match smooth_ov {
                    None => "Inherit",
                    Some(true) => "Smooth",
                    Some(false) => "Instant",
                }
                .into(),
            ),
            param_segment(
                t,
                "dt-smscr",
                &[("inh", "Inherit"), ("on", "Smooth"), ("off", "Instant")],
                match smooth_ov {
                    None => "inh",
                    Some(true) => "on",
                    Some(false) => "off",
                },
                cx.listener(|this, v: &String, _, cx| {
                    let next = match v.as_str() {
                        "on" => Some(true),
                        "off" => Some(false),
                        _ => None,
                    };
                    this.data_table.update(cx, |dt, cx| {
                        dt.set_smooth_scroll(next, cx);
                    });
                }),
            ),
        ))
        .child(param_row(
            t,
            "scrollbar_x",
            param_switch(
                t,
                "dt-sbx",
                show_sx,
                cx.listener(|this, _, _, cx| {
                    this.data_table.update(cx, |dt, cx| {
                        let next_x = !dt.show_scrollbar_x;
                        let cur_y = dt.show_scrollbar_y;
                        dt.set_show_scrollbars(next_x, cur_y, cx);
                    });
                }),
            ),
        ))
        .child(param_row(
            t,
            "scrollbar_y",
            param_switch(
                t,
                "dt-sby",
                show_sy,
                cx.listener(|this, _, _, cx| {
                    this.data_table.update(cx, |dt, cx| {
                        let cur_x = dt.show_scrollbar_x;
                        let next_y = !dt.show_scrollbar_y;
                        dt.set_show_scrollbars(cur_x, next_y, cx);
                    });
                }),
            ),
        ))
        .child(param_row(
            t,
            "striped",
            param_switch(
                t,
                "dt-str",
                striped,
                cx.listener(|this, _, _, cx| {
                    this.data_table.update(cx, |dt, cx| {
                        dt.striped = !dt.striped;
                        cx.notify();
                    });
                }),
            ),
        ))
        .child(param_row(
            t,
            "col_borders",
            param_switch(
                t,
                "dt-cb",
                col_borders,
                cx.listener(|this, _, _, cx| {
                    this.data_table.update(cx, |dt, cx| {
                        dt.with_column_borders = !dt.with_column_borders;
                        cx.notify();
                    });
                }),
            ),
        ))
        .child(param_row(
            t,
            "summary_footer",
            param_switch(
                t,
                "dt-ft",
                show_footer,
                cx.listener(|this, _, _, cx| {
                    this.data_table.update(cx, |dt, cx| {
                        dt.show_footer = !dt.show_footer;
                        cx.notify();
                    });
                }),
            ),
        ))
        .child(param_row(
            t,
            "expandable",
            param_switch(
                t,
                "dt-exp",
                expandable,
                cx.listener(|this, _, _, cx| {
                    this.data_table.update(cx, |dt, cx| {
                        dt.expandable = !dt.expandable;
                        cx.notify();
                    });
                }),
            ),
        ))
        .child(param_row(
            t,
            "loading",
            param_switch(
                t,
                "dt-ld",
                loading,
                cx.listener(|this, _, _, cx| {
                    this.data_table.update(cx, |dt, cx| {
                        dt.loading = !dt.loading;
                        cx.notify();
                    });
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
            "DataTable",
            "High-performance enterprise data grid with cached filtering/sorting/aggregation, numbered pagination, native virtualization, independent X & Y scrollbars, drag column resize, inline editing, grouping, and CSV/JSON export.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-datatable",
                title: "FluentDataTable",
                qt_equiv: "TableView / FluentDataTable",
                summary: "Self-contained GPUI Entity with O(1) steady-frame caching and typed `DataTableEvent` emissions.",
                props: &[
                    PropDoc::new("show_scrollbar_x / y", "bool", "true / true", "Independent toggles for visible horizontal and vertical Fluent scrollbars."),
                    PropDoc::new("virtualized", "bool", "false", "Switches between numbered Pagination (`10/25/50/100`) and native `uniform_list`."),
                    PropDoc::new("DataTableColumn", "struct", "—", "Width, kind (`Text`/`Number`/`Currency`/`Badge`/`Progress`/`Boolean`), pin, editable, aggregation."),
                    PropDoc::new("selection_mode", "DataSelectionMode", "Multiple", "None, Single, or Multiple with tri-state Select All & Shift+Click range."),
                    PropDoc::new("group_by_col", "Option<usize>", "None", "Groups rows dynamically with collapsible headers and subtotals."),
                    PropDoc::new("loading", "bool", "false", "Displays blocking `LoadingOverlay` over the grid."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_card", t.bg_card, "Grid card surface"),
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Sticky header & summary footer"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active sorts, pagination, pinned headers & aggregates"),
                ],
                style_notes: &[
                    "Pre-lowercased search indices and cached filtered/sorted/aggregated vectors keep 5,000+ rows responsive in both Paginated and Virtual Scroll modes.",
                    "Wire `handle_datatable_resize_move` and `end_datatable_resize` on your root window for smooth header resizing.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
