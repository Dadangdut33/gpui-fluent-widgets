use super::state::FluentDataTable;
use super::types::DisplayEntry;
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::components::scrollbar::handle_fluent_scroll_event;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::sync::Arc;

impl FluentDataTable {
    /// Table body: empty state, virtualized `uniform_list`, flat paginated list, or grouped list.
    pub(super) fn render_body(
        &self,
        vis_cols: &[usize],
        total_width: f32,
        cur_page: usize,
        use_vlist: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.theme;
        let filtered = Arc::clone(&self.cached_filtered);
        let entries_arc = Arc::clone(&self.cached_entries);
        let total_filtered = filtered.len();
        let is_grouped = self.group_by_col.is_some();

        if total_filtered == 0 {
            div()
                .w_full()
                .h(px(180.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(fluent_icon("search", 22.0, t.text_muted))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child("No matching records"),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.text_muted)
                        .child("Try adjusting your search query or column filters."),
                )
                .into_any_element()
        } else if use_vlist {
            // Native GPU-accelerated GPUI uniform_list virtualization for thousands of rows!
            let filtered_arc = Arc::clone(&filtered);
            let vis_cols_arc = Arc::new(vis_cols.to_vec());
            let vlist_base = self.vlist_handle.0.borrow().base_handle.clone();
            let smooth_ov = self.smooth_scroll;
            let dt_scroll_key = format!("dt-vlist-{:?}", self.focus_handle);
            uniform_list(
                "dt-vlist-body",
                total_filtered,
                cx.processor(move |this, range: std::ops::Range<usize>, _win, cx| {
                    range
                        .map(|ord| {
                            let row_idx = filtered_arc[ord];
                            this.render_data_row(
                                this.theme,
                                &vis_cols_arc,
                                &filtered_arc,
                                ord,
                                row_idx,
                                ord,
                                cx,
                            )
                            .into_any_element()
                        })
                        .collect()
                }),
            )
            .track_scroll(&self.vlist_handle)
            .w(px(total_width.max(400.0)))
            .min_w_full()
            .h(px(self.body_height_px))
            .on_scroll(move |ev, win, cx| {
                handle_fluent_scroll_event(
                    &dt_scroll_key,
                    &vlist_base,
                    ev,
                    win,
                    cx,
                    t,
                    smooth_ov,
                    false,
                    true,
                );
            })
            .into_any_element()
        } else if !is_grouped {
            let start = if self.virtualized {
                0
            } else {
                cur_page * self.page_size
            };
            let end = if self.virtualized {
                total_filtered.min(250)
            } else {
                (start + self.page_size).min(total_filtered)
            };
            let v_wheel = self.v_scroll.clone();
            let smooth_ov = self.smooth_scroll;
            let dt_scroll_key = format!("dt-body-v-{:?}", self.focus_handle);
            let mut list = div()
                .id("dt-body-scroll")
                .track_scroll(&self.v_scroll)
                .w(px(total_width.max(400.0)))
                .min_w_full()
                .max_h(px(self.body_height_px))
                .overflow_y_scroll()
                .on_scroll(move |ev, win, cx| {
                    handle_fluent_scroll_event(
                        &dt_scroll_key,
                        &v_wheel,
                        ev,
                        win,
                        cx,
                        t,
                        smooth_ov,
                        false,
                        true,
                    );
                })
                .flex()
                .flex_col();
            for (local_ord, pos) in (start..end).enumerate() {
                let row_idx = filtered[pos];
                list = list.child(self.render_data_row(
                    t,
                    vis_cols,
                    &filtered,
                    pos,
                    row_idx,
                    local_ord,
                    cx,
                ));
            }
            list.into_any_element()
        } else {
            let start = if self.virtualized {
                0
            } else {
                cur_page * self.page_size
            };
            let end = if self.virtualized {
                entries_arc.len().min(250)
            } else {
                (start + self.page_size).min(entries_arc.len())
            };
            let v_wheel = self.v_scroll.clone();
            let smooth_ov = self.smooth_scroll;
            let dt_scroll_key = format!("dt-grp-v-{:?}", self.focus_handle);
            let mut list = div()
                .id("dt-body-scroll")
                .track_scroll(&self.v_scroll)
                .w(px(total_width.max(400.0)))
                .min_w_full()
                .max_h(px(self.body_height_px))
                .overflow_y_scroll()
                .on_scroll(move |ev, win, cx| {
                    handle_fluent_scroll_event(
                        &dt_scroll_key,
                        &v_wheel,
                        ev,
                        win,
                        cx,
                        t,
                        smooth_ov,
                        false,
                        true,
                    );
                })
                .flex()
                .flex_col();
            for (ord, entry) in entries_arc[start..end].iter().enumerate() {
                match entry {
                    DisplayEntry::GroupHeader {
                        key,
                        count,
                        sum_hint,
                        collapsed,
                    } => {
                        let gkey_toggle = key.clone();
                        list = list.child(
                            div()
                                .id(SharedString::from(format!("dt-grp-{ord}-{key}")))
                                .w_full()
                                .h(px(32.0))
                                .px(px(12.0))
                                .bg(rgba_with_alpha(t.accent, if t.is_dark { 0.12 } else { 0.08 }))
                                .border_b_1()
                                .border_color(t.border_subtle)
                                .flex()
                                .items_center()
                                .justify_between()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if !this.collapsed_groups.remove(&gkey_toggle) {
                                        this.collapsed_groups.insert(gkey_toggle.clone());
                                    }
                                    this.cache_dirty = true;
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(7.0))
                                        .child(fluent_icon(
                                            if *collapsed {
                                                "chevron-right"
                                            } else {
                                                "chevron-down"
                                            },
                                            11.0,
                                            t.accent,
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(t.text_primary)
                                                .child(key.clone()),
                                        )
                                        .child(
                                            div()
                                                .px(px(6.0))
                                                .py(px(1.0))
                                                .rounded(px(999.0))
                                                .bg(t.bg_control)
                                                .text_size(px(10.0))
                                                .text_color(t.text_secondary)
                                                .child(format!("{count} rows")),
                                        ),
                                )
                                .when_some(sum_hint.clone(), |d, hint| {
                                    d.child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.accent)
                                            .child(format!("Subtotal: {hint}")),
                                    )
                                }),
                        );
                    }
                    DisplayEntry::Row { row_idx } => {
                        let visible_pos = filtered
                            .iter()
                            .position(|&ri| ri == *row_idx)
                            .unwrap_or(0);
                        list = list.child(self.render_data_row(
                            t,
                            vis_cols,
                            &filtered,
                            visible_pos,
                            *row_idx,
                            ord,
                            cx,
                        ));
                    }
                }
            }
            list.into_any_element()
        }
    }
}
