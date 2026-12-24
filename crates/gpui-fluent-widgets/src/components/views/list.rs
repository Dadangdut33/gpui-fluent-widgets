use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::scrollbar::{fluent_v_scrollbar, handle_fluent_scroll_event};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;
use std::sync::Arc;

/// Paginated list row descriptor (`ListWidget` / `ListView`).
#[derive(Debug, Clone)]
pub struct ListItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: Option<&'static str>,
}

/// Fluent styled selectable list (`ListWidget` / `ListView`).
pub fn list_view(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[ListItem],
    selected_id: Option<&str>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut col = div()
        .w_full()
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .p(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0));
    for (idx, item) in items.iter().enumerate() {
        let active = selected_id == Some(item.id.as_str());
        let id = item.id.clone();
        let cb_c = Rc::clone(&cb);
        col = col.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .relative()
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .gap(px(9.0))
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(rgba_with_alpha(t.accent, 0.14)).child(
                        div()
                            .absolute()
                            .left(px(2.0))
                            .top(px(6.0))
                            .bottom(px(6.0))
                            .w(px(3.0))
                            .rounded(px(2.0))
                            .bg(t.accent),
                    )
                })
                .when(!active, |d| d.hover(move |s| s.bg(t.bg_control_hover)))
                .when_some(item.icon, |d, ic| {
                    d.child(fluent_icon(
                        ic,
                        14.0,
                        if active { t.accent } else { t.text_secondary },
                    ))
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(t.text_primary)
                                .child(item.title.clone()),
                        )
                        .when_some(item.subtitle.clone(), |d, sub| {
                            d.child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(t.text_muted)
                                    .child(sub),
                            )
                        }),
                )
                .on_click(move |_, win, cx| cb_c(&id, win, cx)),
        );
    }
    col
}

/// Windowed/virtualized list rendering only rows overlapping `[scroll_offset_px, scroll_offset_px + viewport_h_px]`.
#[allow(clippy::too_many_arguments)]
pub fn virtualized_list_view(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[ListItem],
    row_height_px: f32,
    scroll_offset_px: f32,
    viewport_h_px: f32,
    selected_id: Option<&str>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let row_h = row_height_px.max(24.0);
    let total = items.len();
    let scroll = scroll_offset_px.max(0.0);
    let first = ((scroll / row_h).floor() as usize).min(total);
    let count = ((viewport_h_px / row_h).ceil() as usize + 2).min(total.saturating_sub(first));
    let sub_row_offset = scroll - first as f32 * row_h;
    let slice = &items[first..first + count];
    div()
        .w_full()
        .h(px(viewport_h_px.max(row_h)))
        .overflow_hidden()
        .child(
            div()
                .w_full()
                .mt(px(-sub_row_offset))
                .child(list_view(t, id_prefix, slice, selected_id, on_select)),
        )
}

/// True scrollable virtualized list backed by GPUI's native `uniform_list` and Fluent scrollbar.
///
/// Only renders rows currently visible in the viewport, prioritizes wheel scrolling over any outer
/// page scroll container when hovered, and inherits global [`FluentTheme::scroll`] smooth scrolling.
#[allow(clippy::too_many_arguments)]
pub fn scrollable_virtualized_list(
    t: FluentTheme,
    id: impl Into<ElementId>,
    items: Arc<[ListItem]>,
    handle: &UniformListScrollHandle,
    height_px: f32,
    selected_id: Option<String>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    scrollable_virtualized_list_with_smooth(
        t,
        id,
        items,
        handle,
        height_px,
        selected_id,
        None,
        on_select,
    )
}

/// Scrollable virtualized list with an explicit per-component smooth-scroll override
/// (`None` inherits `t.scroll.smooth`, `Some(true)` forces smooth, `Some(false)` forces instant).
#[allow(clippy::too_many_arguments)]
pub fn scrollable_virtualized_list_with_smooth(
    t: FluentTheme,
    id: impl Into<ElementId>,
    items: Arc<[ListItem]>,
    handle: &UniformListScrollHandle,
    height_px: f32,
    selected_id: Option<String>,
    smooth_override: Option<bool>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let elem_id = id.into();
    let scroll_key = format!("uvlist-{elem_id:?}");
    let count = items.len();
    let cb = Rc::new(on_select);
    let sel_owned = selected_id;
    let base_scroll = handle.0.borrow().base_handle.clone();
    let wheel_handle = base_scroll.clone();

    let list = uniform_list(elem_id, count, move |range, _window, _cx| {
        range
            .map(|idx| {
                let item = &items[idx];
                let active = sel_owned.as_deref() == Some(item.id.as_str());
                let item_id = item.id.clone();
                let cb_c = Rc::clone(&cb);
                div()
                    .id(SharedString::from(format!("uvlist-row-{idx}")))
                    .relative()
                    .w_full()
                    .h(px(44.0))
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .cursor_pointer()
                    .when(active, |d| {
                        d.bg(rgba_with_alpha(t.accent, 0.14)).child(
                            div()
                                .absolute()
                                .left(px(2.0))
                                .top(px(7.0))
                                .bottom(px(7.0))
                                .w(px(3.0))
                                .rounded(px(2.0))
                                .bg(t.accent),
                        )
                    })
                    .when(!active, |d| d.hover(move |s| s.bg(t.bg_control_hover)))
                    .when_some(item.icon, |d, ic| {
                        d.child(fluent_icon(
                            ic,
                            14.0,
                            if active { t.accent } else { t.text_secondary },
                        ))
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(t.text_primary)
                                    .truncate()
                                    .child(item.title.clone()),
                            )
                            .when_some(item.subtitle.clone(), |d, sub| {
                                d.child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(t.text_muted)
                                        .truncate()
                                        .child(sub),
                                )
                            }),
                    )
                    .on_click(move |_, win, cx| cb_c(&item_id, win, cx))
            })
            .collect()
    })
    .track_scroll(handle)
    .size_full()
    .pr(px(14.0))
    .on_scroll(move |ev, win, cx| {
        handle_fluent_scroll_event(
            &scroll_key,
            &wheel_handle,
            ev,
            win,
            cx,
            t,
            smooth_override,
            false,
            true,
        );
    });

    div()
        .relative()
        .w_full()
        .h(px(height_px.max(64.0)))
        .p(px(4.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .child(list)
        .child(fluent_v_scrollbar(t, &base_scroll))
}
