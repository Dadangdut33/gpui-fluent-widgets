use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 1. Frameless Window page
pub(crate) fn render_frameless_window_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"let opts = fluent_frameless_window_options(
    "My Fluent App",
    WindowBounds::Windowed(bounds),
    Some(size(px(960.0), px(640.0))),
);

let title_bar = fluent_frameless_title_bar(
    t,
    window.is_maximized(),
    FluentTitleBarConfig::new("My Fluent App")
        .with_icon("sparkles"){}
        .with_back_button({}, can_go_back)
        .with_height({:.0}),
    Some(Box::new(on_back)),
    None,
);

fluent_frameless_window(
    t,
    window.is_maximized(),
    title_bar,
    Some(sidebar.into_any_element()),
    content,
    {},
)"#,
        if app.frame_show_subtitle {
            "\n        .with_subtitle(\"v0.1.0\")"
        } else {
            ""
        },
        app.frame_show_back,
        app.frame_title_height,
        if app.frame_show_status_bar {
            "Some(status_bar.into_any_element())"
        } else {
            "None"
        }
    );

    let typical_code = r#"fn main() {
    application().with_assets(FluentAssets).run(|cx| {
        let bounds = WindowBounds::Windowed(Bounds::centered(None, size(px(1200.0), px(780.0)), cx));
        let opts = fluent_frameless_window_options("Fluent App", bounds, Some(size(px(860.0), px(560.0))));
        cx.open_window(opts, |window, cx| cx.new(|cx| MyApp::new(window, cx))).detach();
        cx.activate(true);
    });
}"#;

    let preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .w_full()
                .h(px(210.0))
                .rounded(px(8.0))
                .overflow_hidden()
                .child(fluent_frameless_window(
                    t,
                    false,
                    fluent_frameless_title_bar(
                        t,
                        false,
                        {
                            let mut cfg = FluentTitleBarConfig::new("Screen Translate v3.8.2")
                                .with_icon("translate")
                                .with_back_button(app.frame_show_back, true)
                                .with_height(app.frame_title_height);
                            if app.frame_show_subtitle {
                                cfg = cfg.with_subtitle("Fluent");
                            }
                            cfg
                        },
                        None,
                        None,
                    ),
                    Some(
                        div()
                            .w(px(46.0))
                            .h_full()
                            .bg(t.bg_window)
                            .py(px(8.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(10.0))
                            .child(fluent_icon("menu", 14.0, t.text_secondary))
                            .child(
                                div()
                                    .w(px(32.0))
                                    .h(px(28.0))
                                    .rounded(px(5.0))
                                    .bg(t.bg_control_hover)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(fluent_icon("edit", 13.0, t.accent)),
                            )
                            .child(fluent_icon("grid", 14.0, t.text_muted))
                            .into_any_element(),
                    ),
                    div().p(px(14.0)).child(
                        div()
                            .text_xs()
                            .text_color(t.text_secondary)
                            .child("Controls on the right modify BOTH this miniature frame and the live application window."),
                    ),
                    app.frame_show_status_bar.then(|| {
                        div()
                            .text_size(px(10.5))
                            .text_color(t.text_muted)
                            .child("Ready • Client-drawn frameless Fluent window")
                            .into_any_element()
                    }),
                )),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "show_back",
            param_switch(
                t,
                "fw-back",
                app.frame_show_back,
                cx.listener(|this, _, _, cx| {
                    this.frame_show_back = !this.frame_show_back;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "subtitle",
            param_switch(
                t,
                "fw-sub",
                app.frame_show_subtitle,
                cx.listener(|this, _, _, cx| {
                    this.frame_show_subtitle = !this.frame_show_subtitle;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "status_bar",
            param_switch(
                t,
                "fw-stat",
                app.frame_show_status_bar,
                cx.listener(|this, _, _, cx| {
                    this.frame_show_status_bar = !this.frame_show_status_bar;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "backdrop",
            Some(app.window_backdrop.label().into()),
            param_segment(
                t,
                "fw-bdrop",
                &[
                    ("opq", "Opaque"),
                    ("mica", "Mica"),
                    ("malt", "MicaAlt"),
                    ("acr", "Acrylic"),
                ],
                match app.window_backdrop {
                    WindowBackdrop::Mica => "mica",
                    WindowBackdrop::MicaAlt => "malt",
                    WindowBackdrop::Acrylic => "acr",
                    WindowBackdrop::Opaque => "opq",
                    WindowBackdrop::Transparent => "",
                },
                cx.listener(|this, v: &String, win, cx| {
                    this.window_backdrop = match v.as_str() {
                        "mica" => WindowBackdrop::Mica,
                        "malt" => WindowBackdrop::MicaAlt,
                        "acr" => WindowBackdrop::Acrylic,
                        _ => WindowBackdrop::Opaque,
                    };
                    let next_t = this.theme();
                    apply_window_backdrop(win, next_t);
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "sidebar_scroll",
            param_switch(
                t,
                "fw-sbscr",
                app.sidebar_scrollable,
                cx.listener(|this, _, _, cx| {
                    this.sidebar_scrollable = !this.sidebar_scrollable;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "title_height",
            Some(format!("{:.0} px", app.frame_title_height).into()),
            param_segment(
                t,
                "fw-h",
                &[("32", "32px"), ("38", "38px"), ("44", "44px")],
                match app.frame_title_height as i32 {
                    32 => "32",
                    44 => "44",
                    _ => "38",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.frame_title_height = v.parse().unwrap_or(38.0);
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
            "WINDOW",
            "Frameless Window",
            "Client-drawn borderless Fluent window shell with custom caption controls, navigation rail integration, and optional status strip.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "frameless-window",
                title: "fluent_frameless_window + fluent_frameless_title_bar",
                qt_equiv: "FluentWindow / SplitTitleBar",
                summary: "Preserves native Windows 11 rounded corners, drop shadow, Snap Layouts, and edge resize hit-testing while drawing 100% custom chrome.",
                props: &[
                    PropDoc::new("fluent_frameless_window_options", "(title, bounds, min_size)", "—", "Configures transparent titlebar while preserving native resize & shadow."),
                    PropDoc::new("FluentTitleBarConfig", "struct", "height: 38px", "Title, icon, subtitle, back button, and Min/Max/Close caption buttons."),
                    PropDoc::new("status_bar", "Option<AnyElement>", "None", "Optional bottom status strip flush with window chrome."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_window", t.bg_window, "Titlebar, sidebar, and status strip backdrop"),
                    StyleTokenDoc::color("t.bg_canvas", t.bg_canvas, "Inset rounded top-left content viewport"),
                    StyleTokenDoc::color("t.border_subtle", t.border_subtle, "Perimeter window border & canvas seam"),
                ],
                style_notes: &[
                    "Pair with `navigation_panel_frameless(...)` so the sidebar blends seamlessly into the top-left 8px canvas radius.",
                    "Pass `window.is_maximized()` so the maximize icon switches to Restore and the outer 1px border clears when maximized.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
