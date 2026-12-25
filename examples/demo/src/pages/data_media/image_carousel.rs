use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_slider,
    variant_section,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 6. IMAGE CAROUSEL / COMPARE PAGE
// ===========================================================================
pub(crate) fn render_image_carousel_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"image_carousel(t, "car", &self.items, {}, {:.0}, on_index, on_open);
image_comparison_slider(t, "cmp", &before, &after, {:.2}, 180.0, on_split);"#,
        app.carousel_idx, app.carousel_h, app.compare_split
    );

    let typical_code = r#"image_carousel(
    t, "hero-carousel", &self.slides, self.active_slide, 240.0,
    cx.listener(|this, idx: &usize, _, cx| { this.active_slide = *idx; cx.notify(); }),
    cx.listener(|this, idx: &usize, _, cx| { this.open_lightbox(*idx, cx); }),
)"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(variant_section(
            t,
            "Image Carousel",
            format!(
                "Slide {} of {}",
                app.carousel_idx + 1,
                app.gallery_items.len()
            ),
            image_carousel(
                t,
                "demo-car",
                &app.gallery_items,
                app.carousel_idx,
                app.carousel_h,
                cx.listener(|this, idx: &usize, _, cx| {
                    this.carousel_idx = *idx;
                    cx.notify();
                }),
                cx.listener(|this, idx: &usize, _, cx| {
                    if let Some(it) = this.gallery_items.get(*idx) {
                        this.gallery_selected_id = Some(it.id.clone());
                        this.lightbox_open = true;
                        cx.notify();
                    }
                }),
            ),
        ))
        .child(variant_section(
            t,
            "Before / After Comparison Slider",
            format!("Split: {:.0}%", app.compare_split * 100.0),
            image_comparison_slider(
                t,
                "demo-cmp",
                &app.gallery_items[0],
                &app.gallery_items[1],
                app.compare_split,
                180.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.compare_split = *v;
                    cx.notify();
                }),
            ),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "height_px",
            param_slider(
                t,
                "car-h",
                app.carousel_h,
                160.0,
                320.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.carousel_h = *v;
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
            "ImageCarousel & Compare",
            "Slide carousel with indicator dots and interactive before/after split comparison.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-carousel",
                title: "image_carousel & image_comparison_slider",
                qt_equiv: "ImageCarousel / ImageCompare",
                summary: "Smooth slide switching and draggable split comparison curtain.",
                props: &[
                    PropDoc::new(
                        "active_index",
                        "usize",
                        "0",
                        "Currently displayed image index.",
                    ),
                    PropDoc::new(
                        "split",
                        "f32",
                        "0.5",
                        "Before/after divider ratio (`0.0..=1.0`).",
                    ),
                ],
                style_tokens: &[StyleTokenDoc::color(
                    "t.accent",
                    t.accent,
                    "Active slide dot & compare divider",
                )],
                style_notes: &[
                    "Drag the compare slider directly over the image to inspect differences.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
