use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_slider, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_loading_overlay_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"let cfg = LoadingOverlayConfig {{
    visible: {},
    loader_variant: LoaderVariant::{:?},
    loader_size_px: {:.0},
    overlay_opacity: {:.2},
    radius_px: 8.0,
    label: Some("Syncing workspace...".into()),
    tint: None,
}};

loading_overlay_host(t, "form-loader", &cfg, target_card)"#,
        app.loading_ov_cfg.visible,
        app.loading_ov_cfg.loader_variant,
        app.loading_ov_cfg.loader_size_px,
        app.loading_ov_cfg.overlay_opacity
    );

    let typical_code = r#"// Wrap any card or form so loading blocks accidental duplicate submits:
let cfg = LoadingOverlayConfig {
    visible: self.is_saving,
    loader_variant: LoaderVariant::Ring,
    label: Some("Saving settings...".into()),
    ..Default::default()
};
loading_overlay_host(t, "save-overlay", &cfg, settings_form)"#;

    let sample_card = div()
        .w_full()
        .p(px(16.0))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child("Account Billing Settings"),
        )
        .child(
            div()
                .text_xs()
                .text_color(t.text_secondary)
                .child("Try clicking the button below while LoadingOverlay is visible — pointer events are safely occluded."),
        )
        .child(push_button(
            t,
            "lo-under-btn",
            format!("Underlying Button (clicks: {})", app.click_count),
            ButtonVariant::Primary,
            cx.listener(|this, _, _, cx| {
                this.click_count += 1;
                cx.notify();
            }),
        ));

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(10.0))
        .child(loading_overlay_host(
            t,
            "demo-lo",
            &app.loading_ov_cfg,
            sample_card,
        ))
        .child(push_button(
            t,
            "lo-toggle",
            if app.loading_ov_cfg.visible {
                "Hide LoadingOverlay"
            } else {
                "Show LoadingOverlay"
            },
            ButtonVariant::Standard,
            cx.listener(|this, _, _, cx| {
                this.loading_ov_cfg.visible = !this.loading_ov_cfg.visible;
                cx.notify();
            }),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "visible",
            param_switch(
                t,
                "lo-vis",
                app.loading_ov_cfg.visible,
                cx.listener(|this, _, _, cx| {
                    this.loading_ov_cfg.visible = !this.loading_ov_cfg.visible;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "loader_variant",
            Some(format!("{:?}", app.loading_ov_cfg.loader_variant).into()),
            param_segment(
                t,
                "lo-var",
                &[("ring", "Ring"), ("dots", "Dots"), ("bars", "Bars")],
                match app.loading_ov_cfg.loader_variant {
                    LoaderVariant::Dots => "dots",
                    LoaderVariant::Bars => "bars",
                    LoaderVariant::Ring => "ring",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.loading_ov_cfg.loader_variant = match v.as_str() {
                        "dots" => LoaderVariant::Dots,
                        "bars" => LoaderVariant::Bars,
                        _ => LoaderVariant::Ring,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "opacity",
            param_slider(
                t,
                "lo-op",
                app.loading_ov_cfg.overlay_opacity,
                0.2,
                0.95,
                cx.listener(|this, v: &f32, _, cx| {
                    this.loading_ov_cfg.overlay_opacity = *v;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "loader_size",
            param_slider(
                t,
                "lo-sz",
                app.loading_ov_cfg.loader_size_px,
                20.0,
                56.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.loading_ov_cfg.loader_size_px = *v;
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
            "OVERLAYS",
            "LoadingOverlay",
            "Occluding busy overlay with translucent backdrop and animated Ring, Dots, or Bars loaders.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "ov-loading",
                title: "loading_overlay & loading_overlay_host",
                qt_equiv: "FluentLoadingOverlay",
                summary: "Blocks pointer input over any relative container while displaying a centered Fluent loader.",
                props: &[
                    PropDoc::new("visible", "bool", "false", "Shows the blocking overlay and starts the loader animation."),
                    PropDoc::new("loader_variant", "LoaderVariant", "Ring", "Ring, Dots, or Bars animated indicator."),
                    PropDoc::new("overlay_opacity", "f32", "0.68", "Translucent dim backdrop opacity (`0.1..0.96`)."),
                    PropDoc::new("label", "Option<SharedString>", "None", "Optional status pill caption under the loader."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Animated loader color"),
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Status pill surface"),
                ],
                style_notes: &["Uses GPUI `.occlude()` + mouse-down stop propagation so underlying buttons cannot be clicked while loading."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
