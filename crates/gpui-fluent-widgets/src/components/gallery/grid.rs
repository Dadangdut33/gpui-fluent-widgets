use super::card::{GalleryItem, image_card};
use crate::common::theme::FluentTheme;
use gpui::*;
use std::rc::Rc;

/// Multi-column grid gallery with equal-width cards and row balancing.
pub fn image_gallery_grid(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[GalleryItem],
    columns: usize,
    image_h_px: f32,
    selected_id: Option<&str>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cols = columns.max(1);
    let cb = Rc::new(on_select);
    let mut grid = div().w_full().flex().flex_col().gap(px(12.0));
    let mut idx = 0usize;
    while idx < items.len() {
        let mut row = div().w_full().flex().items_stretch().gap(px(12.0));
        for col in 0..cols {
            if let Some(item) = items.get(idx + col) {
                let item_id = item.id.clone();
                let active = selected_id == Some(item.id.as_str());
                let cb_c = Rc::clone(&cb);
                row = row.child(div().flex_1().min_w(px(0.0)).child(image_card(
                    t,
                    SharedString::from(format!("{id_prefix}-g-{}", idx + col)),
                    item,
                    image_h_px,
                    active,
                    move |_, w, cx| cb_c(&item_id, w, cx),
                )));
            } else {
                row = row.child(div().flex_1().min_w(px(0.0)));
            }
        }
        grid = grid.child(row);
        idx += cols;
    }
    grid
}

/// Balanced masonry gallery preserving each item's `aspect_ratio` height.
pub fn masonry_gallery(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[GalleryItem],
    columns: usize,
    base_h_px: f32,
    selected_id: Option<&str>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cols = columns.max(1);
    let cb = Rc::new(on_select);
    let mut col_divs: Vec<Div> = (0..cols)
        .map(|_| {
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
        })
        .collect();
    let mut col_heights = vec![0.0_f32; cols];
    for (idx, item) in items.iter().enumerate() {
        let target = col_heights
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
            .unwrap_or(0);
        let h = (base_h_px * item.aspect_ratio).clamp(72.0, 260.0);
        let item_id = item.id.clone();
        let active = selected_id == Some(item.id.as_str());
        let cb_c = Rc::clone(&cb);
        col_divs[target] = std::mem::replace(
            &mut col_divs[target],
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(12.0)),
        )
        .child(image_card(
            t,
            SharedString::from(format!("{id_prefix}-m-{idx}")),
            item,
            h,
            active,
            move |_, w, cx| cb_c(&item_id, w, cx),
        ));
        col_heights[target] += h + 56.0;
    }
    div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(12.0))
        .children(col_divs)
}
