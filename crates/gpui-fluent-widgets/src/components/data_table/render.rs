use super::state::FluentDataTable;
use super::types::DataSelectionMode;
use crate::components::overlays::{LoaderVariant, LoadingOverlayConfig, loading_overlay};
use crate::components::scrollbar::{
    fluent_h_scrollbar, fluent_v_scrollbar, handle_fluent_scroll_event,
};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::sync::Arc;

impl Render for FluentDataTable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_cache();
        let t = self.theme;
        let vis_cols = self.visible_column_indices();
        let filtered = Arc::clone(&self.cached_filtered);
        let total_filtered = filtered.len();
        let active_filter_count =
            self.column_filters.len() + usize::from(!self.global_query.trim().is_empty());

        // Calculate full row width for clean horizontal scrolling
        let mut total_width = 0.0_f32;
        if self.selection_mode != DataSelectionMode::None {
            total_width += 38.0;
        }
        if self.expandable {
            total_width += 30.0;
        }
        for &ci in &vis_cols {
            total_width += self.columns[ci].width_px;
        }
        if self.show_row_actions {
            total_width += 84.0;
        }

        let sel_count = self.selected_ids.len();
        let toolbar = self
            .show_toolbar
            .then(|| self.render_toolbar(active_filter_count, cx));
        let bulk_bar = (sel_count > 0).then(|| self.render_bulk_bar(sel_count, cx));
        let columns_panel = self
            .columns_panel_open
            .then(|| self.render_columns_panel(cx));

        let header_row = self.render_header_row(&vis_cols, &filtered, total_width, cx);
        let filter_row = self.render_filter_row(&vis_cols, total_width);

        let is_grouped = self.group_by_col.is_some();
        let total_items_for_paging = if is_grouped {
            self.cached_entries.len()
        } else {
            total_filtered
        };
        let page_count = if self.virtualized {
            1
        } else {
            total_items_for_paging
                .div_ceil(self.page_size.max(1))
                .max(1)
        };
        let cur_page = self.page.min(page_count.saturating_sub(1));
        let use_vlist =
            self.virtualized && !is_grouped && self.expanded_ids.is_empty() && total_filtered > 0;

        let body_el = self.render_body(&vis_cols, total_width, cur_page, use_vlist, cx);
        let summary_row = self.render_summary_row(&vis_cols, total_width);
        let bottom_bar = self.render_bottom_bar(total_items_for_paging, cur_page, page_count, cx);

        // Assemble complete table container with X/Y scrollbars & optional LoadingOverlay
        let load_cfg = LoadingOverlayConfig {
            visible: self.loading,
            loader_variant: LoaderVariant::Ring,
            loader_size_px: 34.0,
            overlay_opacity: 0.65,
            radius_px: 8.0,
            label: Some("Refreshing dataset...".into()),
            tint: None,
        };

        let active_v_handle = if use_vlist {
            self.vlist_handle.0.borrow().base_handle.clone()
        } else {
            self.v_scroll.clone()
        };
        let v_bar_top = 36.0 + if self.show_column_filters { 34.0 } else { 0.0 };
        let v_bar_bottom = (if self.show_footer { 32.0 } else { 0.0 })
            + if self.show_scrollbar_x { 12.0 } else { 0.0 };

        let h_wheel = self.h_scroll.clone();
        let smooth_ov_h = self.smooth_scroll;
        let dt_h_key = format!("dt-hscroll-{:?}", self.focus_handle);

        div()
            .id("fluent-data-table-root")
            .relative()
            .track_focus(&self.focus_handle)
            .w_full()
            .rounded(px(8.0))
            .bg(t.bg_card)
            .border_1()
            .border_color(t.border_subtle)
            .overflow_hidden()
            .flex()
            .flex_col()
            .on_key_down(cx.listener(Self::handle_key_down))
            .when_some(toolbar, |d, tb| d.child(tb))
            .when_some(bulk_bar, |d, bb| d.child(bb))
            .when_some(columns_panel, |d, cp| d.child(cp))
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(
                        div()
                            .id("dt-hscroll-frame")
                            .track_scroll(&self.h_scroll)
                            .w_full()
                            .overflow_x_scroll()
                            .restrict_scroll_to_axis()
                            .on_scroll(move |ev, win, cx| {
                                handle_fluent_scroll_event(
                                    &dt_h_key,
                                    &h_wheel,
                                    ev,
                                    win,
                                    cx,
                                    t,
                                    smooth_ov_h,
                                    true,
                                    false,
                                );
                            })
                            .when(self.show_scrollbar_x, |d| d.pb(px(12.0)))
                            .flex()
                            .flex_col()
                            .child(header_row)
                            .when_some(filter_row, |d, fr| d.child(fr))
                            .child(body_el)
                            .when_some(summary_row, |d, sr| d.child(sr)),
                    )
                    .when(self.show_scrollbar_y, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(v_bar_top))
                                .bottom(px(v_bar_bottom))
                                .right_0()
                                .w(px(14.0))
                                .child(fluent_v_scrollbar(t, &active_v_handle)),
                        )
                    })
                    .when(self.show_scrollbar_x, |d| {
                        d.child(fluent_h_scrollbar(t, &self.h_scroll))
                    }),
            )
            .child(bottom_bar)
            .when(self.loading, |d| {
                d.child(loading_overlay(t, "dt-loading", &load_cfg))
            })
    }
}
