use super::state::FluentDataTable;
use super::types::{
    DataColumnAlign, DataColumnKind, DataColumnPin, DataSelectionMode, DataTableColumn,
    DataTableEvent, parse_numeric, status_badge_tone,
};
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::status::{InfoBadgeLevel, progress_bar};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::sync::Arc;

impl FluentDataTable {
    fn render_cell_value(
        &self,
        t: FluentTheme,
        col: &DataTableColumn,
        val: &str,
        is_editing: bool,
    ) -> AnyElement {
        if is_editing {
            return div()
                .w_full()
                .h(px(24.0))
                .px(px(5.0))
                .rounded(px(4.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(t.accent)
                .flex()
                .items_center()
                .child(self.cell_editor.clone())
                .into_any_element();
        }
        match col.kind {
            DataColumnKind::Badge => {
                let tone = status_badge_tone(val);
                let fg = match tone {
                    InfoBadgeLevel::Success => t.success,
                    InfoBadgeLevel::Warning => t.warning,
                    InfoBadgeLevel::Error => t.danger,
                    _ => t.accent,
                };
                div()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(999.0))
                    .bg(rgba_with_alpha(fg, if t.is_dark { 0.18 } else { 0.13 }))
                    .border_1()
                    .border_color(rgba_with_alpha(fg, 0.35))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(val.to_string())
                    .into_any_element()
            }
            DataColumnKind::Progress => {
                let pct = parse_numeric(val).unwrap_or(0.0).clamp(0.0, 100.0) as f32;
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .child(div().flex_1().child(progress_bar(t, pct / 100.0, 5.0, false)))
                    .child(
                        div()
                            .w(px(32.0))
                            .text_size(px(10.5))
                            .text_color(t.text_muted)
                            .child(format!("{}%", pct.round() as i32)),
                    )
                    .into_any_element()
            }
            DataColumnKind::Boolean => {
                let yes = matches!(val.to_lowercase().as_str(), "true" | "yes" | "1" | "on");
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .child(fluent_icon(
                        if yes { "check-circle" } else { "x-circle" },
                        13.0,
                        if yes { t.success } else { t.text_muted },
                    ))
                    .child(
                        div()
                            .text_xs()
                            .text_color(if yes { t.text_primary } else { t.text_muted })
                            .child(if yes { "Yes" } else { "No" }),
                    )
                    .into_any_element()
            }
            DataColumnKind::Currency | DataColumnKind::Number => div()
                .w_full()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_primary)
                .truncate()
                .child(val.to_string())
                .into_any_element(),
            _ => div()
                .w_full()
                .text_xs()
                .text_color(t.text_primary)
                .truncate()
                .child(val.to_string())
                .into_any_element(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_data_row(
        &self,
        t: FluentTheme,
        vis_cols: &[usize],
        filtered_indices: &Arc<Vec<usize>>,
        visible_pos: usize,
        row_idx: usize,
        display_ordinal: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = &self.rows[row_idx];
        let row_id = row.id.clone();
        let is_selected = self.selected_ids.contains(&row_id);
        let is_expanded = self.expandable && self.expanded_ids.contains(&row_id);
        let is_focused = self.focused_row_id.as_deref() == Some(row_id.as_str());
        let row_h = self.density.row_height();

        let base_bg = if is_selected {
            rgba_with_alpha(t.accent, if t.is_dark { 0.16 } else { 0.11 })
        } else if self.striped && display_ordinal % 2 == 1 {
            rgba_with_alpha(t.bg_control, 0.45)
        } else {
            rgba(0x00000000)
        };

        let filtered_for_sel = Arc::clone(filtered_indices);
        let row_id_focus = row_id.clone();

        let mut line = div()
            .id(SharedString::from(format!("dt-row-{}", row.id)))
            .w_full()
            .h(px(row_h))
            .bg(base_bg)
            .when(self.with_row_borders, |d| {
                d.border_b_1().border_color(t.border_subtle)
            })
            .when(is_focused, |d| d.border_l_2().border_color(t.accent))
            .when(self.highlight_on_hover && !is_selected, |d| {
                d.hover(move |s| s.bg(t.bg_control_hover))
            })
            .flex()
            .items_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    this.focused_row_id = Some(row_id_focus.clone());
                    window.focus(&this.focus_handle, cx);
                    cx.notify();
                }),
            );

        // Selection checkbox column
        if self.selection_mode != DataSelectionMode::None {
            let f_sel = Arc::clone(&filtered_for_sel);
            line = line.child(
                div()
                    .id(SharedString::from(format!("dt-sel-{}", row.id)))
                    .w(px(38.0))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.toggle_row_selection(
                                visible_pos,
                                &f_sel,
                                ev.modifiers.shift,
                                cx,
                            );
                        }),
                    )
                    .child(
                        div()
                            .w(px(15.0))
                            .h(px(15.0))
                            .rounded(px(if self.selection_mode == DataSelectionMode::Single {
                                999.0
                            } else {
                                4.0
                            }))
                            .border_1()
                            .border_color(if is_selected {
                                t.accent
                            } else {
                                t.border_control
                            })
                            .bg(if is_selected { t.accent } else { t.bg_input })
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(is_selected, |d| {
                                d.child(fluent_icon("check", 10.0, t.accent_text))
                            }),
                    ),
            );
        }

        // Expand chevron column
        if self.expandable {
            let rid_exp = row_id.clone();
            line = line.child(
                div()
                    .id(SharedString::from(format!("dt-exp-{}", row.id)))
                    .w(px(30.0))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            if !this.expanded_ids.remove(&rid_exp) {
                                this.expanded_ids.insert(rid_exp.clone());
                            }
                            cx.notify();
                        }),
                    )
                    .child(fluent_icon(
                        if is_expanded {
                            "chevron-down"
                        } else {
                            "chevron-right"
                        },
                        11.0,
                        t.text_muted,
                    )),
            );
        }

        // Data cells
        for &ci in vis_cols {
            let col = &self.columns[ci];
            let val = row.cells.get(ci).map(String::as_str).unwrap_or("");
            let is_editing = self
                .editing_cell
                .as_ref()
                .is_some_and(|(rid, c)| rid == &row_id && *c == ci);
            let rid_edit = row_id.clone();

            let mut cell = div()
                .id(SharedString::from(format!("dt-c-{}-{ci}", row.id)))
                .w(px(col.width_px))
                .h_full()
                .flex_shrink_0()
                .px(px(10.0))
                .flex()
                .items_center()
                .overflow_hidden()
                .when(self.with_column_borders, |d| {
                    d.border_r_1().border_color(t.border_subtle)
                })
                .when(col.pin != DataColumnPin::None, |d| {
                    d.bg(rgba_with_alpha(t.bg_card, 0.72))
                })
                .when(col.align == DataColumnAlign::Center, |d| d.justify_center())
                .when(col.align == DataColumnAlign::Right, |d| d.justify_end())
                .when(col.editable, |d| {
                    d.cursor_text().on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, win, cx| {
                            if ev.click_count >= 2 {
                                cx.stop_propagation();
                                this.start_inline_edit(rid_edit.clone(), ci, win, cx);
                            }
                        }),
                    )
                })
                .child(self.render_cell_value(t, col, val, is_editing));

            if col.editable && !is_editing {
                cell = cell.hover(move |s| s.bg(rgba_with_alpha(t.accent, 0.06)));
            }
            line = line.child(cell);
        }

        // Quick row actions
        if self.show_row_actions {
            let rid_dup = row_id.clone();
            let rid_del = row_id.clone();
            let row_copy_csv = row.cells.join(", ");
            let rid_copy = row_id.clone();
            line = line.child(
                div()
                    .w(px(84.0))
                    .h_full()
                    .flex_shrink_0()
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(2.0))
                    .child(
                        div()
                            .id(SharedString::from(format!("dt-cp-{}", row.id)))
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(t.bg_control))
                            .child(fluent_icon("copy", 11.0, t.text_muted))
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    row_copy_csv.clone(),
                                ));
                                cx.emit(DataTableEvent::RowAction {
                                    action: "copy",
                                    row_id: rid_copy.clone(),
                                });
                            })),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("dt-dup-{}", row.id)))
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(t.bg_control))
                            .child(fluent_icon("plus", 11.0, t.text_muted))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(orig) =
                                    this.rows.iter().find(|r| r.id == rid_dup).cloned()
                                {
                                    let seq = this.next_clone_seq;
                                    this.next_clone_seq += 1;
                                    let mut cloned = orig;
                                    cloned.id = format!("{}-copy-{seq}", cloned.id);
                                    this.row_id_lower.push(cloned.id.to_lowercase());
                                    this.row_cells_lower.push(
                                        cloned.cells.iter().map(|c| c.to_lowercase()).collect(),
                                    );
                                    this.rows.push(cloned);
                                    this.cache_dirty = true;
                                    cx.emit(DataTableEvent::RowAction {
                                        action: "duplicate",
                                        row_id: rid_dup.clone(),
                                    });
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("dt-del-{}", row.id)))
                            .w(px(24.0))
                            .h(px(24.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgba_with_alpha(t.danger, 0.18)))
                            .child(fluent_icon("trash", 11.0, t.danger))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.rows.retain(|r| r.id != rid_del);
                                this.selected_ids.remove(&rid_del);
                                this.expanded_ids.remove(&rid_del);
                                this.rebuild_row_search_cache();
                                cx.emit(DataTableEvent::RowsDeleted(vec![rid_del.clone()]));
                                cx.notify();
                            })),
                    ),
            );
        }

        if !is_expanded {
            return div().w_full().child(line);
        }

        // Expanded detail sub-row card
        let mut detail_grid = div().flex().flex_wrap().gap(px(14.0));
        if row.detail_fields.is_empty() {
            for (ci, col) in self.columns.iter().enumerate() {
                let val = row.cells.get(ci).map(String::as_str).unwrap_or("—");
                detail_grid = detail_grid.child(
                    div()
                        .min_w(px(120.0))
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(t.text_muted)
                                .child(col.header.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .child(val.to_string()),
                        ),
                );
            }
        } else {
            for (k, v) in &row.detail_fields {
                detail_grid = detail_grid.child(
                    div()
                        .min_w(px(130.0))
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(t.text_muted)
                                .child(k.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .child(v.clone()),
                        ),
                );
            }
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(line)
            .child(
                div()
                    .w_full()
                    .px(px(46.0))
                    .py(px(10.0))
                    .bg(t.bg_window)
                    .border_b_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .when_some(row.detail_summary.clone(), |d, summary| {
                        d.child(
                            div()
                                .text_xs()
                                .text_color(t.text_secondary)
                                .child(summary),
                        )
                    })
                    .child(detail_grid),
            )
    }
}
