use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::buttons::fluent_btn;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Compact pagination footer (`<<  <  Page X of Y  >  >>`) for tables.
#[allow(clippy::too_many_arguments)]
pub fn fluent_pagination_bar(
    t: FluentTheme,
    id_prefix: &'static str,
    page: usize,
    page_size: usize,
    total_items: usize,
    on_first: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_prev: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_next: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_last: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let total_pages = total_items.div_ceil(page_size.max(1)).max(1);
    let safe_page = page.min(total_pages - 1);
    let start_num = if total_items == 0 {
        0
    } else {
        safe_page * page_size + 1
    };
    let end_num = ((safe_page + 1) * page_size).min(total_items);
    let can_prev = safe_page > 0;
    let can_next = safe_page + 1 < total_pages;

    let pg_btn = |suffix: &str, label: &'static str, enabled: bool| {
        fluent_btn(t, false)
            .id(SharedString::from(format!("{id_prefix}-{suffix}")))
            .h(px(24.0))
            .px(px(8.0))
            .when(!enabled, |d| d.opacity(0.4).cursor_not_allowed())
            .child(label)
    };

    div()
        .w_full()
        .pt(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(11.0))
        .text_color(t.text_muted)
        .child(format!("Showing {start_num}-{end_num} of {total_items}"))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(pg_btn("first", "<<", can_prev).when(can_prev, |d| d.on_click(on_first)))
                .child(pg_btn("prev", "<", can_prev).when(can_prev, |d| d.on_click(on_prev)))
                .child(
                    div()
                        .px(px(8.0))
                        .text_color(t.text_secondary)
                        .child(format!("Page {} of {}", safe_page + 1, total_pages)),
                )
                .child(pg_btn("next", ">", can_next).when(can_next, |d| d.on_click(on_next)))
                .child(pg_btn("last", ">>", can_next).when(can_next, |d| d.on_click(on_last))),
        )
}

/// Simple styled tabular view with header and rows (`TableWidget` / `TableView`).
pub fn simple_table_view(t: FluentTheme, headers: &[&str], rows: &[Vec<String>]) -> Div {
    let mut table = div()
        .w_full()
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(12.0))
                .py(px(8.0))
                .bg(t.bg_control)
                .border_b_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .gap(px(10.0))
                .children(headers.iter().map(|h| {
                    div()
                        .flex_1()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_secondary)
                        .child((*h).to_string())
                })),
        );
    let len = rows.len();
    for (idx, row) in rows.iter().enumerate() {
        let mut r = div()
            .px(px(12.0))
            .py(px(7.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .hover(move |s| s.bg(t.bg_control_hover));
        if idx + 1 < len {
            r = r.border_b_1().border_color(t.border_subtle);
        }
        table = table.child(r.children(row.iter().map(|cell| {
            div()
                .flex_1()
                .text_xs()
                .text_color(t.text_primary)
                .truncate()
                .child(cell.clone())
        })));
    }
    table
}

/// Sort direction for `sortable_table_view` headers (`TableView`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Tabular view with clickable sortable column headers (`TableWidget` / `TableView`).
#[allow(clippy::too_many_arguments)]
pub fn sortable_table_view(
    t: FluentTheme,
    id_prefix: &'static str,
    headers: &[&str],
    rows: &[Vec<String>],
    sort_col: Option<usize>,
    sort_dir: SortDirection,
    on_sort: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_sort);
    let mut header_row = div()
        .px(px(12.0))
        .py(px(8.0))
        .bg(t.bg_control)
        .border_b_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .gap(px(10.0));
    for (idx, h) in headers.iter().enumerate() {
        let active = sort_col == Some(idx);
        let cb_c = Rc::clone(&cb);
        header_row = header_row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-col-{idx}")))
                .flex_1()
                .flex()
                .items_center()
                .gap(px(4.0))
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if active { t.accent } else { t.text_secondary })
                .cursor_pointer()
                .hover(move |s| s.text_color(t.text_primary))
                .child((*h).to_string())
                .when(active, |d| {
                    d.child(fluent_icon(
                        if sort_dir == SortDirection::Asc {
                            "chevron-up"
                        } else {
                            "chevron-down"
                        },
                        11.0,
                        t.accent,
                    ))
                })
                .on_click(move |_, win, cx| cb_c(&idx, win, cx)),
        );
    }

    let mut table = div()
        .w_full()
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(header_row);
    let len = rows.len();
    for (idx, row) in rows.iter().enumerate() {
        let mut r = div()
            .px(px(12.0))
            .py(px(7.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .hover(move |s| s.bg(t.bg_control_hover));
        if idx + 1 < len {
            r = r.border_b_1().border_color(t.border_subtle);
        }
        table = table.child(r.children(row.iter().map(|cell| {
            div()
                .flex_1()
                .text_xs()
                .text_color(t.text_primary)
                .truncate()
                .child(cell.clone())
        })));
    }
    table
}
