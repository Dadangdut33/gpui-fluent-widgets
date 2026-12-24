use crate::common::color::{mix_rgba, rgba_with_alpha};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::cards::badge;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;
use std::sync::Arc;

/// Media item shared across grid galleries, masonry layouts, carousels, thumbnails, and lightboxes.
#[derive(Debug, Clone)]
pub struct GalleryItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub tag: Option<String>,
    pub icon: &'static str,
    pub tint: Rgba,
    pub image: Option<Arc<Image>>,
    /// Relative height ratio used by masonry layouts (`height = base_width * aspect_ratio`).
    pub aspect_ratio: f32,
}

impl GalleryItem {
    pub fn poster(
        id: impl Into<String>,
        title: impl Into<String>,
        subtitle: Option<String>,
        icon: &'static str,
        tint: Rgba,
        aspect_ratio: f32,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle,
            tag: None,
            icon,
            tint,
            image: None,
            aspect_ratio: aspect_ratio.clamp(0.45, 2.0),
        }
    }

    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn with_image(mut self, image: Arc<Image>) -> Self {
        self.image = Some(image);
        self
    }
}

/// Renders either the supplied raster `Image` (`ObjectFit::Cover`) or a layered tinted poster frame.
pub fn gallery_poster(t: FluentTheme, item: &GalleryItem, height_px: f32) -> Div {
    let base_bg = mix_rgba(
        if t.is_dark {
            rgb(0x181a1f)
        } else {
            rgb(0xeff2f6)
        },
        item.tint,
        if t.is_dark { 0.22 } else { 0.14 },
    );
    let corner_glow = rgba_with_alpha(item.tint, if t.is_dark { 0.28 } else { 0.20 });
    let ring_col = rgba_with_alpha(item.tint, if t.is_dark { 0.40 } else { 0.32 });
    div()
        .relative()
        .w_full()
        .h(px(height_px.max(48.0)))
        .overflow_hidden()
        .bg(base_bg)
        .flex()
        .items_center()
        .justify_center()
        .when_some(item.image.clone(), |d, img_data| {
            d.child(img(img_data).size_full().object_fit(ObjectFit::Cover))
        })
        .when(item.image.is_none(), |d| {
            d.child(
                div()
                    .absolute()
                    .right(px(-26.0))
                    .bottom(px(-26.0))
                    .w(px(120.0))
                    .h(px(120.0))
                    .rounded(px(999.0))
                    .bg(corner_glow),
            )
            .child(
                div()
                    .absolute()
                    .left(px(-18.0))
                    .top(px(-18.0))
                    .w(px(74.0))
                    .h(px(74.0))
                    .rounded(px(999.0))
                    .border_1()
                    .border_color(ring_col),
            )
            .child(fluent_icon(
                item.icon,
                (height_px * 0.24).clamp(20.0, 44.0),
                item.tint,
            ))
        })
        .when_some(item.tag.clone(), |d, tag| {
            d.child(div().absolute().top(px(8.0)).right(px(8.0)).child(badge(
                rgba_with_alpha(rgb(0x000000), 0.62),
                rgb(0xffffff),
                tag,
            )))
        })
}

/// Media card pairing a poster/image header with title, subtitle, and selected border state.
pub fn image_card(
    t: FluentTheme,
    id: impl Into<ElementId>,
    item: &GalleryItem,
    image_h_px: f32,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .rounded(px(8.0))
        .overflow_hidden()
        .bg(t.bg_card)
        .border_1()
        .border_color(if selected { t.accent } else { t.border_subtle })
        .flex()
        .flex_col()
        .cursor_pointer()
        .hover(move |s| {
            s.border_color(if selected { t.accent } else { t.border_control })
                .bg(t.bg_control)
        })
        .on_click(on_click)
        .child(gallery_poster(t, item, image_h_px))
        .child(
            div()
                .p(px(10.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if selected { t.accent } else { t.text_primary })
                        .truncate()
                        .child(item.title.clone()),
                )
                .when_some(item.subtitle.clone(), |d, sub| {
                    d.child(
                        div()
                            .text_size(px(11.0))
                            .text_color(t.text_muted)
                            .truncate()
                            .child(sub),
                    )
                }),
        )
}

/// Horizontal clickable thumbnail strip synchronized with a carousel or lightbox.
pub fn thumbnail_strip(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[GalleryItem],
    active_index: usize,
    on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut row = div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0));
    for (idx, item) in items.iter().enumerate() {
        let active = idx == active_index;
        let cb_c = Rc::clone(&cb);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-th-{idx}")))
                .w(px(84.0))
                .rounded(px(6.0))
                .overflow_hidden()
                .border_2()
                .border_color(if active { t.accent } else { rgba(0x00000000) })
                .opacity(if active { 1.0 } else { 0.65 })
                .cursor_pointer()
                .hover(move |s| s.opacity(1.0))
                .on_click(move |_, w, cx| cb_c(&idx, w, cx))
                .child(gallery_poster(t, item, 48.0)),
        );
    }
    row
}
