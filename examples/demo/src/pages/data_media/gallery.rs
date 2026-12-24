use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 5. GALLERY PAGE
// ===========================================================================
pub(crate) fn render_gallery_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"{}(
    t, "gal", &self.items, {}, {:.0},
    self.selected.as_deref(),
    on_select,
)"#,
        if app.gallery_masonry {
            "masonry_gallery"
        } else {
            "image_gallery_grid"
        },
        app.gallery_cols,
        app.gallery_card_h
    );

    let typical_code = r#"let items = vec![
    GalleryItem::poster("img-1", "Coastal", Some("Photo".into()), "image", rgb(0x2d4a5a), 1.35)
        .with_image(photo_arc),
];
masonry_gallery(t, "photos", &items, 3, 130.0, self.selected.as_deref(), on_open_lightbox)"#;

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(if app.gallery_masonry {
            masonry_gallery(
                t,
                "demo-gal",
                &app.gallery_items,
                app.gallery_cols,
                app.gallery_card_h,
                app.gallery_selected_id.as_deref(),
                cx.listener(|this, id: &String, _, cx| {
                    this.gallery_selected_id = Some(id.clone());
                    this.lightbox_open = true;
                    cx.notify();
                }),
            )
        } else {
            image_gallery_grid(
                t,
                "demo-gal",
                &app.gallery_items,
                app.gallery_cols,
                app.gallery_card_h,
                app.gallery_selected_id.as_deref(),
                cx.listener(|this, id: &String, _, cx| {
                    this.gallery_selected_id = Some(id.clone());
                    this.lightbox_open = true;
                    cx.notify();
                }),
            )
        })
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child("Click any card to open the blocking Image Lightbox."),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "columns",
            Some(format!("{} cols", app.gallery_cols).into()),
            param_segment(
                t,
                "gal-cols",
                &[("2", "2"), ("3", "3"), ("4", "4")],
                &app.gallery_cols.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.gallery_cols = v.parse().unwrap_or(3);
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "masonry",
            param_switch(
                t,
                "gal-mas",
                app.gallery_masonry,
                cx.listener(|this, _, _, cx| {
                    this.gallery_masonry = !this.gallery_masonry;
                    cx.notify();
                }),
            ),
        ))
        .into_any_element();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "DATA DISPLAY",
            "Gallery & Lightbox",
            "Uniform or masonry photo gallery grid paired with a full-screen zoomable lightbox.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-gallery",
                title: "masonry_gallery, image_gallery_grid & image_lightbox",
                qt_equiv: "ImageGallery / Lightbox",
                summary: "Supports aspect-ratio masonry columns, selection borders, and modal zoom inspection.",
                props: &[
                    PropDoc::new("columns", "usize", "3", "Number of columns."),
                    PropDoc::new("masonry", "bool", "true", "Alternates card heights naturally for waterfall flow."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.accent", t.accent, "Selected card outline")],
                style_notes: &["Lightbox overlay uses `.occlude()` so clicks never pass through to underlying cards."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
