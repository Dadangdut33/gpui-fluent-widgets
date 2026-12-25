use super::resize::{ColResizeSpec, end_datatable_resize, start_datatable_resize};
use super::state::FluentDataTable;
use super::types::{DataColumnAlign, DataColumnPin, DataSelectionMode, DataTableEvent};
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::components::views::SortDirection;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::sync::Arc;

impl FluentDataTable {
    /// Sticky column header row with tri-state select-all, expand-all, sorting, and column resize handles.
    pub(super) fn render_header_row(
        &self,
        vis_cols: &[usize],
        filtered: &Arc<Vec<usize>>,
        total_width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let total_filtered = filtered.len();

        // Selection summary for header tri-state checkbox (O(1) fast path when nothing selected)
        let selected_in_filtered = if self.selected_ids.is_empty() {
            0
        } else {
            filtered
                .iter()
                .filter(|&&ri| self.selected_ids.contains(&self.rows[ri].id))
                .count()
        };
        let all_selected = total_filtered > 0 && selected_in_filtered == total_filtered;
        let some_selected = selected_in_filtered > 0 && selected_in_filtered < total_filtered;

        let filtered_for_all = Arc::clone(filtered);
        let mut header_row = div()
            .w(px(total_width.max(400.0)))
            .min_w_full()
            .h(px(36.0))
            .bg(t.bg_control)
            .border_b_1()
            .border_color(t.border_control)
            .flex()
            .items_center();

        if self.selection_mode != DataSelectionMode::None {
            header_row = header_row.child(
                div()
                    .id("dt-hdr-sel-all")
                    .w(px(38.0))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(self.selection_mode == DataSelectionMode::Multiple, |d| {
                        d.cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if all_selected {
                                    for &ri in filtered_for_all.iter() {
                                        this.selected_ids.remove(&this.rows[ri].id);
                                    }
                                } else {
                                    for &ri in filtered_for_all.iter() {
                                        if !this.rows[ri].disabled {
                                            this.selected_ids.insert(this.rows[ri].id.clone());
                                        }
                                    }
                                }
                                cx.emit(DataTableEvent::SelectionChanged(this.selected_ids()));
                                cx.notify();
                            }))
                    })
                    .when(self.selection_mode == DataSelectionMode::Multiple, |d| {
                        d.child(
                            div()
                                .w(px(15.0))
                                .h(px(15.0))
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(if all_selected || some_selected {
                                    t.accent
                                } else {
                                    t.border_control
                                })
                                .bg(if all_selected || some_selected {
                                    t.accent
                                } else {
                                    t.bg_input
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(all_selected, |d| {
                                    d.child(fluent_icon("check", 10.0, t.accent_text))
                                })
                                .when(some_selected, |d| {
                                    d.child(div().w(px(8.0)).h(px(2.0)).bg(t.accent_text))
                                }),
                        )
                    }),
            );
        }

        if self.expandable {
            let all_exp = total_filtered > 0
                && !self.expanded_ids.is_empty()
                && filtered
                    .iter()
                    .all(|&ri| self.expanded_ids.contains(&self.rows[ri].id));
            let f_exp = Arc::clone(filtered);
            header_row = header_row.child(
                div()
                    .id("dt-hdr-exp-all")
                    .w(px(30.0))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .child(fluent_icon(
                        if all_exp {
                            "chevron-down"
                        } else {
                            "chevron-right"
                        },
                        11.0,
                        t.text_muted,
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if all_exp {
                            this.expanded_ids.clear();
                        } else {
                            for &ri in f_exp.iter() {
                                this.expanded_ids.insert(this.rows[ri].id.clone());
                            }
                        }
                        cx.notify();
                    })),
            );
        }

        let entity_for_resize = cx.entity().clone();
        for &ci in vis_cols {
            let col = &self.columns[ci];
            let sort_info = self
                .sorts
                .iter()
                .enumerate()
                .find(|(_, (c, _))| *c == ci)
                .map(|(prio, (_, dir))| (prio + 1, *dir));
            let multi_sort = self.sorts.len() > 1;
            let start_w = col.width_px;
            let min_w = col.min_width_px;
            let max_w = col.max_width_px;
            let default_w = col.default_width_px;
            let ent = entity_for_resize.clone();

            let mut hdr_cell = div()
                .id(SharedString::from(format!("dt-hdr-{ci}")))
                .relative()
                .w(px(col.width_px))
                .h_full()
                .flex_shrink_0()
                .px(px(10.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(4.0))
                .when(col.pin != DataColumnPin::None, |d| {
                    d.bg(rgba_with_alpha(t.accent, 0.08))
                })
                .when(col.sortable, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(t.bg_control_hover))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                this.toggle_sort(ci, ev.modifiers.shift, cx);
                            }),
                        )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .min_w(px(0.0))
                        .flex_1()
                        .when(col.align == DataColumnAlign::Right, |d| d.justify_end())
                        .when(col.align == DataColumnAlign::Center, |d| d.justify_center())
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if sort_info.is_some() {
                                    t.accent
                                } else {
                                    t.text_primary
                                })
                                .truncate()
                                .child(col.header.clone()),
                        )
                        .when(col.editable, |d| {
                            d.child(fluent_icon("edit", 9.5, t.text_muted))
                        })
                        .when_some(sort_info, |d, (prio, dir)| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(2.0))
                                    .child(fluent_icon(
                                        if dir == SortDirection::Asc {
                                            "chevron-up"
                                        } else {
                                            "chevron-down"
                                        },
                                        11.0,
                                        t.accent,
                                    ))
                                    .when(multi_sort, |d| {
                                        d.child(
                                            div()
                                                .px(px(3.5))
                                                .rounded(px(999.0))
                                                .bg(rgba_with_alpha(t.accent, 0.22))
                                                .text_size(px(9.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(t.accent)
                                                .child(prio.to_string()),
                                        )
                                    }),
                            )
                        }),
                );

            if col.resizable {
                hdr_cell = hdr_cell.child(
                    div()
                        .id(SharedString::from(format!("dt-col-res-{ci}")))
                        .absolute()
                        .right(px(0.0))
                        .top(px(4.0))
                        .bottom(px(4.0))
                        .w(px(7.0))
                        .cursor(CursorStyle::ResizeLeftRight)
                        .flex()
                        .justify_center()
                        .hover(move |s| s.bg(rgba_with_alpha(t.accent, 0.35)))
                        .child(div().w(px(1.0)).h_full().bg(t.border_subtle))
                        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
                            cx.stop_propagation();
                            if ev.click_count >= 2 {
                                end_datatable_resize();
                                ent.update(cx, |tbl, cx| tbl.set_column_width(ci, default_w, cx));
                                return;
                            }
                            let ent_cb = ent.clone();
                            start_datatable_resize(
                                ColResizeSpec {
                                    window: win.window_handle(),
                                    col_idx: ci,
                                    start_x: f32::from(ev.position.x),
                                    start_w,
                                    min_w,
                                    max_w,
                                },
                                move |idx, next_w, _, cx| {
                                    ent_cb.update(cx, |tbl, cx| {
                                        tbl.set_column_width(idx, next_w, cx);
                                    });
                                },
                            );
                        }),
                );
            }
            header_row = header_row.child(hdr_cell);
        }

        if self.show_row_actions {
            header_row = header_row.child(
                div()
                    .w(px(84.0))
                    .h_full()
                    .flex_shrink_0()
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_muted)
                    .child("Actions"),
            );
        }

        header_row
    }

    /// Optional per-column filter input row displayed beneath the header row.
    pub(super) fn render_filter_row(&self, vis_cols: &[usize], total_width: f32) -> Option<Div> {
        if !self.show_column_filters {
            return None;
        }
        let t = self.theme;
        let mut fr = div()
            .w(px(total_width.max(400.0)))
            .min_w_full()
            .h(px(34.0))
            .bg(t.bg_window)
            .border_b_1()
            .border_color(t.border_subtle)
            .flex()
            .items_center();
        if self.selection_mode != DataSelectionMode::None {
            fr = fr.child(div().w(px(38.0)).flex_shrink_0());
        }
        if self.expandable {
            fr = fr.child(div().w(px(30.0)).flex_shrink_0());
        }
        for &ci in vis_cols {
            let col = &self.columns[ci];
            let slot = if col.filterable
                && let Some(fi) = self.filter_inputs.get(&ci)
            {
                div()
                    .w_full()
                    .h(px(24.0))
                    .px(px(6.0))
                    .rounded(px(4.0))
                    .bg(t.bg_input)
                    .border_1()
                    .border_color(if self.column_filters.contains_key(&ci) {
                        t.accent
                    } else {
                        t.border_subtle
                    })
                    .flex()
                    .items_center()
                    .child(fi.clone())
                    .into_any_element()
            } else {
                div().into_any_element()
            };
            fr = fr.child(
                div()
                    .w(px(col.width_px))
                    .h_full()
                    .flex_shrink_0()
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .child(slot),
            );
        }
        if self.show_row_actions {
            fr = fr.child(div().w(px(84.0)).flex_shrink_0());
        }
        Some(fr)
    }
}
