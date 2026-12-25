use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_row, param_slider,
    param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 4. AVATAR PAGE
// ===========================================================================
pub(crate) fn render_avatar_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"avatar_widget(t, "Alice Tanaka", None, {:.0});
avatar_widget(t, "Alice Tanaka", Some(self.photo.clone()), {:.0});"#,
        app.avatar_size, app.avatar_size
    );

    let typical_code = r#"let photo = Arc::new(Image::from_bytes(ImageFormat::Jpeg, bytes.to_vec()));
group_layout()
    .gap(SpacingSize::Sm)
    .child(avatar_widget(t, "Alice Tanaka", Some(photo), 44.0))
    .child(avatar_widget(t, "Bob Santoso", None, 44.0))
    .build()"#;

    let preview = group_layout()
        .gap(SpacingSize::Md)
        .child(avatar_widget(t, "Alice Tanaka", None, app.avatar_size))
        .child(avatar_widget(
            t,
            "Alice Tanaka",
            Some(app.avatar_photo.clone()),
            app.avatar_size,
        ))
        .build();

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "size_px",
            param_slider(
                t,
                "av-sz",
                app.avatar_size,
                28.0,
                84.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.avatar_size = *v;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "circular",
            param_switch(
                t,
                "av-cir",
                app.crop_circular,
                cx.listener(|this, _, _, cx| {
                    this.crop_circular = !this.crop_circular;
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
            "Avatar",
            "Circular user avatar supporting automatic initials fallback and raster images.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-avatar",
                title: "avatar_widget",
                qt_equiv: "AvatarWidget",
                summary: "Automatically formats initials or displays raster images smoothly.",
                props: &[
                    PropDoc::new(
                        "size_px",
                        "f32",
                        "44.0",
                        "Diameter / width & height in pixels.",
                    ),
                    PropDoc::new(
                        "image",
                        "Option<Arc<Image>>",
                        "None",
                        "Optional avatar photo with initials fallback.",
                    ),
                ],
                style_tokens: &[StyleTokenDoc::color(
                    "t.accent",
                    t.accent,
                    "Initials backdrop tint",
                )],
                style_notes: &["Pass `Arc<gpui::Image>` for zero-copy re-renders."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
