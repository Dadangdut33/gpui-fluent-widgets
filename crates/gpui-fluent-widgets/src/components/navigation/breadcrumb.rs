use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::*;
use std::rc::Rc;

/// Horizontal breadcrumb trail (`BreadcrumbBar` / `BreadcrumbItem`).
pub fn breadcrumb_bar(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[&str],
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_click);
    let len = items.len();
    let mut row = div().flex().items_center().gap(px(4.0)).flex_wrap();
    for (idx, label) in items.iter().enumerate() {
        let is_last = idx + 1 == len;
        let cb_c = Rc::clone(&cb);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(4.0))
                .text_xs()
                .font_weight(if is_last {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if is_last {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_primary))
                .on_click(move |_, win, cx| cb_c(&idx, win, cx))
                .child((*label).to_string()),
        );
        if !is_last {
            row = row.child(fluent_icon("chevron-right", 12.0, t.text_muted));
        }
    }
    row
}

/// Auto-eliding breadcrumb bar collapsing middle segments into an ellipsis button (`BreadcrumbBar`).
pub fn breadcrumb_bar_elided(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[&str],
    max_visible: usize,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
    on_overflow: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let len = items.len();
    let cap = max_visible.max(2);
    if len <= cap {
        return breadcrumb_bar(t, id_prefix, items, on_click);
    }
    let cb = Rc::new(on_click);
    let tail_start = len - (cap - 1);
    let cb_first = Rc::clone(&cb);
    let mut row = div().flex().items_center().gap(px(4.0));
    row = row
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-el-0")))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(4.0))
                .text_xs()
                .text_color(t.text_secondary)
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_primary))
                .on_click(move |_, w, cx| cb_first(&0, w, cx))
                .child(items[0].to_string()),
        )
        .child(fluent_icon("chevron-right", 12.0, t.text_muted))
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-el-more")))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("more", 13.0, t.text_muted))
                .on_click(on_overflow),
        )
        .child(fluent_icon("chevron-right", 12.0, t.text_muted));
    for (idx, label) in items.iter().enumerate().skip(tail_start) {
        let is_last = idx + 1 == len;
        let cb_c = Rc::clone(&cb);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-el-{idx}")))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(4.0))
                .text_xs()
                .font_weight(if is_last {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if is_last {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_primary))
                .on_click(move |_, w, cx| cb_c(&idx, w, cx))
                .child((*label).to_string()),
        );
        if !is_last {
            row = row.child(fluent_icon("chevron-right", 12.0, t.text_muted));
        }
    }
    row
}
