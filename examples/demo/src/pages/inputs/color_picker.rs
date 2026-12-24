use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_color_picker_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let hex = format_hex(app.picker_color, false);
    let code = format!(
        r#"// Current color: {hex}
popover_anchor(
    &self.popups.anchors,
    "color-dialog",
    color_dialog_with_alpha(t, self.color, Some(hex_input), on_pick),
);"#
    );

    let typical_code = r#"// Apply a picked color directly onto your app's FluentTheme:
let theme = FluentTheme::dark().with_accent(self.picked_color);

// Or convert between hex strings and GPUI Rgba:
let hex = format_hex(self.picked_color, false);
let parsed = parse_hex_color(&hex, t.accent);"#;

    let preview = group_layout()
        .gap(SpacingSize::Md)
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::ColorDialog.anchor_key(),
            div()
                .id("cp-dialog-trig")
                .h(px(32.0))
                .px(px(10.0))
                .rounded(px(5.0))
                .bg(t.bg_control)
                .border_1()
                .border_color(t.border_control)
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .on_click(cx.listener(|this, _, win, cx| {
                    this.toggle_popover(ActivePopover::ColorDialog, win, cx);
                }))
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded(px(4.0))
                        .bg(app.picker_color)
                        .border_1()
                        .border_color(t.border_subtle),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_primary)
                        .child(format!("HSV Picker ({hex})")),
                ),
        ))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::ColorPalette.anchor_key(),
            push_button(
                t,
                "cp-pal-trig",
                "Swatch Palette Popup",
                ButtonVariant::Standard,
                cx.listener(|this, _, win, cx| {
                    this.toggle_popover(ActivePopover::ColorPalette, win, cx);
                }),
            ),
        ))
        .child(push_button(
            t,
            "cp-apply-accent",
            "Apply as App Accent",
            ButtonVariant::Primary,
            cx.listener(|this, _, _, cx| {
                this.custom_accent = Some(this.picker_color);
                this.use_custom_accent = true;
                this.sync_theme_to_inputs(cx);
                cx.notify();
            }),
        ))
        .build();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "INPUTS",
            "ColorPicker",
            "HSV spectrum color picker dialog, preset swatch palette, and live hex input inside floating popups.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "in-color-picker",
                title: "color_dialog_with_alpha / color_palette_popover",
                qt_equiv: "ColorPickerButton / ColorDialog",
                summary: "Pick any color via interactive HSV spectrum & opacity sliders or curated Fluent swatches and apply it live to `FluentTheme`.",
                props: &[
                    PropDoc::new("selected", "Rgba", "t.accent", "Current RGBA color value."),
                    PropDoc::new("format_hex / parse_hex_color", "helpers", "—", "Converts between `#rrggbb` hex strings and GPUI `Rgba`."),
                ],
                style_tokens: &[StyleTokenDoc::color("picked", app.picker_color, "Currently selected swatch")],
                style_notes: &["Click `Apply as App Accent` to re-skin the entire demo app with your chosen color."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
