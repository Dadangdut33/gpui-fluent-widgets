use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 7. FLIP VIEW PAGE
// ===========================================================================
pub(crate) fn render_flip_view_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let slides = [
        "Slide 1 — Fluent Design",
        "Slide 2 — Integrated Motion",
        "Slide 3 — Floating Popups",
    ];
    let cur_slide = slides[app.flip_idx % slides.len()];
    let slide_el = Center::new()
        .h(px(120.0))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(cur_slide),
        )
        .build()
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle);

    let code = format!(
        r#"flip_view(t, "hfv", 3, {}, slide_content, on_change)"#,
        app.flip_idx
    );

    let typical_code = r#"flip_view(
    t,
    "onboarding-slides",
    slides.len(),
    self.slide_idx,
    render_slide(t, self.slide_idx),
    cx.listener(|this, idx: &usize, _, cx| { this.slide_idx = *idx; cx.notify(); }),
)"#;

    let preview = flip_view(
        t,
        "demo-hfv",
        slides.len(),
        app.flip_idx,
        slide_el,
        cx.listener(|this, idx: &usize, _, cx| {
            this.flip_idx = *idx;
            cx.notify();
        }),
    );

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "DATA DISPLAY",
            "FlipView",
            "Horizontal slide flip container with prev/next overlays and dot indicators.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-flip",
                title: "flip_view",
                qt_equiv: "HorizontalFlipView / VerticalFlipView",
                summary: "Steps smoothly through arbitrary element slides.",
                props: &[
                    PropDoc::new(
                        "active_index",
                        "usize",
                        "0",
                        "Currently visible slide index.",
                    ),
                    PropDoc::new(
                        "count",
                        "usize",
                        "—",
                        "Total slide count for pagination dots.",
                    ),
                ],
                style_tokens: &[StyleTokenDoc::color(
                    "t.accent",
                    t.accent,
                    "Active page dot",
                )],
                style_notes: &[
                    "Use `flip_view` for feature banners, onboarding steps, or card decks.",
                ],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
