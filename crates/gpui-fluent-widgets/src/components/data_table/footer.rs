use super::state::FluentDataTable;
use super::types::{DataColumnAlign, DataSelectionMode};
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use gpui::prelude::FluentBuilder;
use gpui::*;

impl FluentDataTable {
    /// Optional sticky aggregation summary footer row.
    pub(super) fn render_summary_row(&self, vis_cols: &[usize], total_width: f32) -> Option<Div> {
        if !self.show_footer {
            return None;
        }
        let t = self.theme;
        let mut sr = div()
            .w(px(total_width.max(400.0)))
            .min_w_full()
            .h(px(32.0))
            .bg(t.bg_control)
            .border_t_1()
            .border_color(t.border_control)
            .flex()
            .items_center();
        if self.selection_mode != DataSelectionMode::None {
            sr = sr.child(div().w(px(38.0)).flex_shrink_0());
        }
        if self.expandable {
            sr = sr.child(div().w(px(30.0)).flex_shrink_0());
        }
        for &ci in vis_cols {
            let col = &self.columns[ci];
            let agg_str = self.cached_aggs.get(&ci).cloned().unwrap_or_default();
            sr = sr.child(
                div()
                    .w(px(col.width_px))
                    .h_full()
                    .flex_shrink_0()
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .when(col.align == DataColumnAlign::Right, |d| d.justify_end())
                    .when(col.align == DataColumnAlign::Center, |d| d.justify_center())
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.accent)
                    .truncate()
                    .child(agg_str),
            );
        }
        if self.show_row_actions {
            sr = sr.child(div().w(px(84.0)).flex_shrink_0());
        }
        Some(sr)
    }

    /// Bottom pagination controls and row-count status bar.
    pub(super) fn render_bottom_bar(
        &self,
        total_items_for_paging: usize,
        cur_page: usize,
        page_count: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let total_filtered = self.cached_filtered.len();
        let total_all = self.rows.len();

        let start_disp = if total_items_for_paging == 0 {
            0
        } else if self.virtualized {
            1
        } else {
            cur_page * self.page_size + 1
        };
        let end_disp = if self.virtualized {
            total_filtered
        } else {
            ((cur_page + 1) * self.page_size).min(total_items_for_paging)
        };

        let mut page_size_bar = div().flex().items_center().gap(px(4.0));
        for &ps in &[10usize, 25, 50, 100] {
            let active = self.page_size == ps;
            page_size_bar = page_size_bar.child(
                div()
                    .id(SharedString::from(format!("dt-ps-{ps}")))
                    .px(px(7.0))
                    .py(px(2.0))
                    .rounded(px(4.0))
                    .bg(if active { t.accent } else { t.bg_control })
                    .text_size(px(10.5))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if active {
                        t.accent_text
                    } else {
                        t.text_secondary
                    })
                    .cursor_pointer()
                    .child(ps.to_string())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page_size = ps;
                        this.page = 0;
                        this.v_scroll.set_offset(point(px(0.0), px(0.0)));
                        cx.notify();
                    })),
            );
        }

        // Compute compact numbered page strip: [1, ..., cur-1, cur, cur+1, ..., last]
        let mut page_tokens: Vec<Option<usize>> = Vec::new();
        if page_count <= 7 {
            for p in 0..page_count {
                page_tokens.push(Some(p));
            }
        } else {
            page_tokens.push(Some(0));
            let win_start = cur_page.saturating_sub(1).max(1);
            let win_end = (cur_page + 1).min(page_count - 2);
            if win_start > 1 {
                page_tokens.push(None);
            }
            for p in win_start..=win_end {
                page_tokens.push(Some(p));
            }
            if win_end < page_count - 2 {
                page_tokens.push(None);
            }
            page_tokens.push(Some(page_count - 1));
        }

        let mut page_num_buttons = div().flex().items_center().gap(px(3.0));
        for (tok_idx, tok) in page_tokens.into_iter().enumerate() {
            match tok {
                None => {
                    page_num_buttons = page_num_buttons.child(
                        div()
                            .px(px(4.0))
                            .text_size(px(11.0))
                            .text_color(t.text_muted)
                            .child("…"),
                    );
                }
                Some(p) => {
                    let active = p == cur_page;
                    page_num_buttons = page_num_buttons.child(
                        div()
                            .id(SharedString::from(format!("dt-pg-num-{tok_idx}-{p}")))
                            .min_w(px(26.0))
                            .h(px(26.0))
                            .px(px(6.0))
                            .rounded(px(4.0))
                            .bg(if active { t.accent } else { t.bg_control })
                            .border_1()
                            .border_color(if active { t.accent } else { t.border_subtle })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.0))
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if active {
                                t.accent_text
                            } else {
                                t.text_primary
                            })
                            .cursor_pointer()
                            .when(!active, |d| d.hover(move |s| s.bg(t.bg_control_hover)))
                            .child((p + 1).to_string())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.page = p;
                                this.v_scroll.set_offset(point(px(0.0), px(0.0)));
                                cx.notify();
                            })),
                    );
                }
            }
        }

        div()
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .bg(t.bg_window)
            .border_t_1()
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
                    .gap(px(10.0))
                    .text_size(px(11.0))
                    .text_color(t.text_muted)
                    .child(format!(
                        "Showing {start_disp}–{end_disp} of {total_filtered} rows{}",
                        if total_filtered != total_all {
                            format!(" (filtered from {total_all})")
                        } else {
                            String::new()
                        }
                    ))
                    .when(!self.sorts.is_empty(), |d| {
                        d.child(format!("• {} sort(s) active", self.sorts.len()))
                    }),
            )
            .when(!self.virtualized, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(t.text_muted)
                                        .child("Rows:"),
                                )
                                .child(page_size_bar),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(3.0))
                                .child(
                                    div()
                                        .id("dt-pg-first")
                                        .px(px(6.0))
                                        .h(px(26.0))
                                        .rounded(px(4.0))
                                        .bg(t.bg_control)
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(10.5))
                                        .text_color(t.text_primary)
                                        .when(cur_page > 0, |d| {
                                            d.cursor_pointer()
                                                .hover(move |s| s.bg(t.bg_control_hover))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.page = 0;
                                                    this.v_scroll
                                                        .set_offset(point(px(0.0), px(0.0)));
                                                    cx.notify();
                                                }))
                                        })
                                        .when(cur_page == 0, |d| d.opacity(0.4))
                                        .child("«"),
                                )
                                .child(
                                    div()
                                        .id("dt-pg-prev")
                                        .w(px(26.0))
                                        .h(px(26.0))
                                        .rounded(px(4.0))
                                        .bg(t.bg_control)
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when(cur_page > 0, |d| {
                                            d.cursor_pointer()
                                                .hover(move |s| s.bg(t.bg_control_hover))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.page = this.page.saturating_sub(1);
                                                    this.v_scroll
                                                        .set_offset(point(px(0.0), px(0.0)));
                                                    cx.notify();
                                                }))
                                        })
                                        .when(cur_page == 0, |d| d.opacity(0.4))
                                        .child(fluent_icon("chevron-left", 12.0, t.text_primary)),
                                )
                                .child(page_num_buttons)
                                .child(
                                    div()
                                        .id("dt-pg-next")
                                        .w(px(26.0))
                                        .h(px(26.0))
                                        .rounded(px(4.0))
                                        .bg(t.bg_control)
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when(cur_page + 1 < page_count, |d| {
                                            d.cursor_pointer()
                                                .hover(move |s| s.bg(t.bg_control_hover))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.page = (this.page + 1)
                                                        .min(page_count.saturating_sub(1));
                                                    this.v_scroll
                                                        .set_offset(point(px(0.0), px(0.0)));
                                                    cx.notify();
                                                }))
                                        })
                                        .when(cur_page + 1 >= page_count, |d| d.opacity(0.4))
                                        .child(fluent_icon("chevron-right", 12.0, t.text_primary)),
                                )
                                .child(
                                    div()
                                        .id("dt-pg-last")
                                        .px(px(6.0))
                                        .h(px(26.0))
                                        .rounded(px(4.0))
                                        .bg(t.bg_control)
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(10.5))
                                        .text_color(t.text_primary)
                                        .when(cur_page + 1 < page_count, |d| {
                                            d.cursor_pointer()
                                                .hover(move |s| s.bg(t.bg_control_hover))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.page = page_count.saturating_sub(1);
                                                    this.v_scroll
                                                        .set_offset(point(px(0.0), px(0.0)));
                                                    cx.notify();
                                                }))
                                        })
                                        .when(cur_page + 1 >= page_count, |d| d.opacity(0.4))
                                        .child("»"),
                                ),
                        ),
                )
            })
            .when(self.virtualized, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(999.0))
                                .bg(rgba_with_alpha(t.accent, 0.14))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.accent)
                                .child(format!("Virtual Scroll · {total_filtered} rows")),
                        )
                        .child(
                            div()
                                .id("dt-switch-paginated")
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .bg(t.bg_control)
                                .border_1()
                                .border_color(t.border_control)
                                .text_size(px(10.5))
                                .text_color(t.text_primary)
                                .cursor_pointer()
                                .hover(move |s| s.bg(t.bg_control_hover))
                                .child("Switch to Paginated")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.virtualized = false;
                                    this.page = 0;
                                    cx.notify();
                                })),
                        ),
                )
            })
    }
}
