use super::state::FluentDataTable;
use super::types::{DataColumnKind, DataColumnPin, DataTableEvent, TableDensity};
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

fn toolbar_button(
    t: FluentTheme,
    id: &'static str,
    icon: &'static str,
    label: &str,
    active: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(28.0))
        .px(px(9.0))
        .rounded(px(5.0))
        .bg(if active {
            rgba_with_alpha(t.accent, 0.16)
        } else {
            t.bg_control
        })
        .border_1()
        .border_color(if active { t.accent } else { t.border_control })
        .flex()
        .items_center()
        .gap(px(5.0))
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .child(fluent_icon(
            icon,
            12.0,
            if active { t.accent } else { t.text_secondary },
        ))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if active { t.accent } else { t.text_primary })
                .child(label.to_string()),
        )
}

impl FluentDataTable {
    /// Top toolbar with search, filters, grouping, column manager, density, virtual scroll, and exports.
    pub(super) fn render_toolbar(&self, active_filter_count: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let group_label = self
            .group_by_col
            .and_then(|ci| self.columns.get(ci))
            .map(|c| format!("Group: {}", c.header))
            .unwrap_or_else(|| "Group: None".into());

        div()
            .w_full()
            .px(px(12.0))
            .py(px(9.0))
            .bg(t.bg_window)
            .border_b_1()
            .border_color(t.border_subtle)
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w(px(230.0))
                            .h(px(28.0))
                            .px(px(8.0))
                            .rounded(px(5.0))
                            .bg(t.bg_input)
                            .border_1()
                            .border_color(t.border_control)
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(fluent_icon("search", 12.0, t.text_muted))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .child(self.search_input.clone()),
                            ),
                    )
                    .child(
                        toolbar_button(
                            t,
                            "dt-btn-filters",
                            "filter",
                            if active_filter_count > 0 {
                                "Filters •"
                            } else {
                                "Filters"
                            },
                            self.show_column_filters || active_filter_count > 0,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_column_filters = !this.show_column_filters;
                            cx.notify();
                        })),
                    )
                    .when(active_filter_count > 0, |d| {
                        d.child(
                            toolbar_button(t, "dt-btn-clear-f", "close", "Clear", false).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.clear_filters(cx);
                                }),
                            ),
                        )
                    })
                    .child(
                        toolbar_button(
                            t,
                            "dt-btn-group",
                            "layers",
                            &group_label,
                            self.group_by_col.is_some(),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            // Cycle through categorical/text columns then None
                            let groupable: Vec<usize> = this
                                .columns
                                .iter()
                                .enumerate()
                                .filter(|(_, c)| {
                                    matches!(
                                        c.kind,
                                        DataColumnKind::Badge
                                            | DataColumnKind::Text
                                            | DataColumnKind::Boolean
                                    )
                                })
                                .map(|(i, _)| i)
                                .collect();
                            let next = match this.group_by_col {
                                None => groupable.first().copied(),
                                Some(cur) => groupable
                                    .iter()
                                    .position(|&i| i == cur)
                                    .and_then(|p| groupable.get(p + 1).copied()),
                            };
                            this.set_group_by(next, cx);
                        })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        toolbar_button(
                            t,
                            "dt-btn-cols",
                            "layout",
                            "Columns",
                            self.columns_panel_open,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.columns_panel_open = !this.columns_panel_open;
                            cx.notify();
                        })),
                    )
                    .child(
                        toolbar_button(t, "dt-btn-density", "sliders", self.density.label(), false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.density = match this.density {
                                    TableDensity::Compact => TableDensity::Standard,
                                    TableDensity::Standard => TableDensity::Comfortable,
                                    TableDensity::Comfortable => TableDensity::Compact,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        toolbar_button(
                            t,
                            "dt-btn-vmode",
                            "list",
                            if self.virtualized {
                                "Virtual Scroll"
                            } else {
                                "Paginated"
                            },
                            self.virtualized,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.virtualized = !this.virtualized;
                            cx.notify();
                        })),
                    )
                    .child(
                        toolbar_button(t, "dt-btn-csv", "download", "CSV", false).on_click(
                            cx.listener(|this, _, _, cx| {
                                let csv = this.export_csv(false);
                                let count = this.filtered_and_sorted_indices().len();
                                cx.write_to_clipboard(ClipboardItem::new_string(csv.clone()));
                                cx.emit(DataTableEvent::Exported {
                                    format: "CSV",
                                    row_count: count,
                                    payload: csv,
                                });
                            }),
                        ),
                    )
                    .child(
                        toolbar_button(t, "dt-btn-json", "code", "JSON", false).on_click(
                            cx.listener(|this, _, _, cx| {
                                let json = this.export_json(false);
                                let count = this.filtered_and_sorted_indices().len();
                                cx.write_to_clipboard(ClipboardItem::new_string(json.clone()));
                                cx.emit(DataTableEvent::Exported {
                                    format: "JSON",
                                    row_count: count,
                                    payload: json,
                                });
                            }),
                        ),
                    ),
            )
    }

    /// Contextual bulk action bar shown when one or more rows are selected.
    pub(super) fn render_bulk_bar(&self, sel_count: usize, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        div()
            .w_full()
            .px(px(12.0))
            .py(px(7.0))
            .bg(rgba_with_alpha(
                t.accent,
                if t.is_dark { 0.16 } else { 0.10 },
            ))
            .border_b_1()
            .border_color(rgba_with_alpha(t.accent, 0.35))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(fluent_icon("check-circle", 13.0, t.accent))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .child(format!(
                                "{sel_count} row{} selected (Shift+Click for range)",
                                if sel_count == 1 { "" } else { "s" }
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        toolbar_button(t, "dt-bulk-csv", "copy", "Copy Selected CSV", false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let csv = this.export_csv(true);
                                let cnt = this.selected_ids.len();
                                cx.write_to_clipboard(ClipboardItem::new_string(csv.clone()));
                                cx.emit(DataTableEvent::Exported {
                                    format: "CSV (selected)",
                                    row_count: cnt,
                                    payload: csv,
                                });
                            })),
                    )
                    .child(
                        toolbar_button(t, "dt-bulk-del", "trash", "Delete Selected", false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let removed = this.selected_ids();
                                this.rows.retain(|r| !this.selected_ids.contains(&r.id));
                                this.selected_ids.clear();
                                this.expanded_ids
                                    .retain(|id| this.rows.iter().any(|r| &r.id == id));
                                this.rebuild_row_search_cache();
                                cx.emit(DataTableEvent::RowsDeleted(removed));
                                cx.notify();
                            })),
                    )
                    .child(
                        toolbar_button(t, "dt-bulk-clr", "close", "Clear", false).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.selected_ids.clear();
                                cx.emit(DataTableEvent::SelectionChanged(Vec::new()));
                                cx.notify();
                            }),
                        ),
                    ),
            )
    }

    /// Collapsible column manager panel (visibility, pinning, ordering, layout reset).
    pub(super) fn render_columns_panel(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let mut rows_col = div().flex().flex_wrap().gap(px(6.0));
        let order_len = self.column_order.len();
        for (pos, &ci) in self.column_order.iter().enumerate() {
            let col = &self.columns[ci];
            let col_id = col.id.clone();
            let visible = !self.hidden_columns.contains(&col_id);
            let pin_lbl = match col.pin {
                DataColumnPin::None => "Pin",
                DataColumnPin::Left => "Left",
                DataColumnPin::Right => "Right",
            };
            let cid_vis = col_id.clone();
            rows_col = rows_col.child(
                div()
                    .px(px(8.0))
                    .py(px(5.0))
                    .rounded(px(6.0))
                    .bg(t.bg_input)
                    .border_1()
                    .border_color(if visible {
                        t.border_control
                    } else {
                        t.border_subtle
                    })
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id(SharedString::from(format!("dt-cm-vis-{ci}")))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.columns[ci].hideable {
                                    return;
                                }
                                if !this.hidden_columns.remove(&cid_vis) {
                                    this.hidden_columns.insert(cid_vis.clone());
                                }
                                cx.notify();
                            }))
                            .child(fluent_icon(
                                if visible { "eye" } else { "eye-off" },
                                11.0,
                                if visible { t.accent } else { t.text_muted },
                            ))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(if visible {
                                        t.text_primary
                                    } else {
                                        t.text_muted
                                    })
                                    .child(col.header.clone()),
                            ),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("dt-cm-pin-{ci}")))
                            .px(px(5.0))
                            .py(px(1.0))
                            .rounded(px(4.0))
                            .bg(if col.pin != DataColumnPin::None {
                                rgba_with_alpha(t.accent, 0.18)
                            } else {
                                t.bg_control
                            })
                            .text_size(px(9.5))
                            .text_color(if col.pin != DataColumnPin::None {
                                t.accent
                            } else {
                                t.text_muted
                            })
                            .cursor_pointer()
                            .child(pin_lbl)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.columns[ci].pin = match this.columns[ci].pin {
                                    DataColumnPin::None => DataColumnPin::Left,
                                    DataColumnPin::Left => DataColumnPin::Right,
                                    DataColumnPin::Right => DataColumnPin::None,
                                };
                                cx.notify();
                            })),
                    )
                    .when(pos > 0, |d| {
                        d.child(
                            div()
                                .id(SharedString::from(format!("dt-cm-l-{ci}")))
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-left", 10.0, t.text_secondary))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if pos > 0 && pos < this.column_order.len() {
                                        this.column_order.swap(pos - 1, pos);
                                        cx.notify();
                                    }
                                })),
                        )
                    })
                    .when(pos + 1 < order_len, |d| {
                        d.child(
                            div()
                                .id(SharedString::from(format!("dt-cm-r-{ci}")))
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child(fluent_icon("chevron-right", 10.0, t.text_secondary))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if pos + 1 < this.column_order.len() {
                                        this.column_order.swap(pos, pos + 1);
                                        cx.notify();
                                    }
                                })),
                        )
                    }),
            );
        }

        div()
            .w_full()
            .px(px(12.0))
            .py(px(9.0))
            .bg(t.bg_card)
            .border_b_1()
            .border_color(t.border_subtle)
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_muted)
                            .child("COLUMN VISIBILITY, PINNING & ORDER"),
                    )
                    .child(
                        toolbar_button(t, "dt-cm-reset", "refresh", "Reset Layout", false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reset_layout(cx);
                            })),
                    ),
            )
            .child(rows_col)
    }
}
