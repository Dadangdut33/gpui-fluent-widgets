use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 1. Autocomplete (with Debounced Async Search!)
// ---------------------------------------------------------------------------
pub(crate) fn render_autocomplete_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let val = app.autocomplete_input.read(cx).value().to_string();
    let open = app.is_popover_open(ActivePopover::Autocomplete);
    let code = format!(
        r#"let cfg = AutocompleteConfig {{
    limit: {},
    clearable: {},
    select_first_option: {},
    debounce_ms: {},
    loading: {},
    async_mode: {},
    disabled: false,
}};

popover_anchor(
    &self.popups.anchors,
    "autocomplete",
    fluent_autocomplete(t, "ac-clr", self.ac_input.clone(), !val.is_empty(), is_open, &cfg, on_clear),
);

// Inside dropdown popup (non-focus-stealing so typing stays seamless):
fluent_autocomplete_dropdown(t, "ac-dd", &self.results, &val, &cfg, on_select)"#,
        app.ac_cfg.limit,
        app.ac_cfg.clearable,
        app.ac_cfg.select_first_option,
        app.ac_cfg.debounce_ms,
        app.ac_cfg.loading,
        app.ac_cfg.async_mode
    );

    let typical_code = r#"// Subscribe to TextInputEvent::Changed and debounce async searches with a generation counter:
cx.subscribe_in(&ac_input, window, |this, _, ev: &TextInputEvent, win, cx| {
    if let TextInputEvent::Changed(query) = ev {
        this.search_seq += 1;
        let seq = this.search_seq;
        let q = query.clone();
        this.ac_cfg.loading = true;
        this.open_autocomplete_popup(win, cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let matches = fetch_remote_suggestions(&q).await;
            let _ = this.update(cx, |app, cx| {
                if app.search_seq == seq {
                    app.results = matches;
                    app.ac_cfg.loading = false;
                    cx.notify();
                }
            });
        }).detach();
    }
});"#;

    let preview = div()
        .w(px(380.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::Autocomplete.anchor_key(),
            div()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, win, cx| {
                        cx.stop_propagation();
                        let fh = this.autocomplete_input.focus_handle(cx);
                        win.focus(&fh, cx);
                        if !this.is_popover_open(ActivePopover::Autocomplete) {
                            this.open_popover(ActivePopover::Autocomplete, win, cx);
                        }
                    }),
                )
                .child(fluent_autocomplete(
                    t,
                    "ac-clear-btn",
                    app.autocomplete_input.clone(),
                    !val.is_empty(),
                    open,
                    &app.ac_cfg,
                    Some(Box::new(cx.listener(|this, _, _, cx| {
                        this.autocomplete_input
                            .update(cx, |i, cx| i.set_value("", cx));
                        this.trigger_autocomplete_search(String::new(), cx);
                        this.close_popovers(cx);
                        cx.notify();
                    }))),
                )),
        ))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(badge(
                    t.bg_control,
                    t.text_secondary,
                    format!(
                        "Value: \"{}\"",
                        if val.is_empty() { "(empty)" } else { &val }
                    ),
                ))
                .child(badge(
                    rgba_with_alpha(t.accent, 0.14),
                    t.accent,
                    if app.ac_cfg.loading {
                        "Fetching async...".to_string()
                    } else if app.ac_cfg.async_mode {
                        format!(
                            "Async fetches: {} ({}ms debounce)",
                            app.ac_search_count, app.ac_cfg.debounce_ms
                        )
                    } else {
                        "Local instant filter".to_string()
                    },
                )),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_row(
            t,
            "async_mode",
            param_switch(
                t,
                "ac-async-sw",
                app.ac_cfg.async_mode,
                cx.listener(|this, _, _, cx| {
                    this.ac_cfg.async_mode = !this.ac_cfg.async_mode;
                    this.ac_cfg.loading = false;
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "debounce_ms",
            Some(format!("{} ms", app.ac_cfg.debounce_ms).into()),
            param_segment(
                t,
                "ac-deb",
                &[("0", "0ms"), ("250", "250ms"), ("500", "500ms")],
                &app.ac_cfg.debounce_ms.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.ac_cfg.debounce_ms = v.parse().unwrap_or(250);
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "limit",
            Some(app.ac_cfg.limit.to_string().into()),
            param_segment(
                t,
                "ac-lim",
                &[("3", "3"), ("6", "6"), ("10", "10")],
                &app.ac_cfg.limit.to_string(),
                cx.listener(|this, v: &String, _, cx| {
                    this.ac_cfg.limit = v.parse().unwrap_or(6);
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "clearable",
            param_switch(
                t,
                "ac-clr-sw",
                app.ac_cfg.clearable,
                cx.listener(|this, _, _, cx| {
                    this.ac_cfg.clearable = !this.ac_cfg.clearable;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "select_first",
            param_switch(
                t,
                "ac-sf-sw",
                app.ac_cfg.select_first_option,
                cx.listener(|this, _, _, cx| {
                    this.ac_cfg.select_first_option = !this.ac_cfg.select_first_option;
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
            "COMBOBOX",
            "Autocomplete",
            "Free-text input paired with debounced asynchronous or local filtered suggestions inside a floating dropdown.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-autocomplete",
                title: "fluent_autocomplete + fluent_autocomplete_dropdown",
                qt_equiv: "FluentAutocomplete",
                summary: "Type freely to trigger debounced async queries with an inline loading indicator, or switch to instant local filtering.",
                props: &[
                    PropDoc::new("debounce_ms", "u64", "250", "Delay in milliseconds before dispatching an async search query."),
                    PropDoc::new("async_mode", "bool", "false", "Uses externally fetched async results instead of local substring filtering."),
                    PropDoc::new("loading", "bool", "false", "Displays an animated progress ring inside the field and dropdown."),
                    PropDoc::new("limit", "usize", "6", "Maximum number of suggestions displayed in the dropdown."),
                    PropDoc::new("clearable", "bool", "true", "Displays an inline clear `×` button when input is non-empty."),
                    PropDoc::new("select_first_option", "bool", "true", "Highlights the first matching suggestion automatically."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "Text input surface"),
                    StyleTokenDoc::color("t.bg_popup", t.bg_popup, "Floating suggestions dropdown"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active border, spinner & highlight bar"),
                ],
                style_notes: &[
                    "Opens with `focus: false` in `PopupWindowOptions` so typing in the input never loses keyboard focus.",
                    "Pair with a monotonic sequence counter in `cx.spawn` to discard out-of-order async responses automatically.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
