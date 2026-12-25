use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use crate::{ActivePopover, DemoApp};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 8. TagsInput (Unified Pills & Tags Entry + Suggestions Popover)
// ---------------------------------------------------------------------------
pub(crate) fn render_tags_input_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let open = app.is_popover_open(ActivePopover::TagsInput);
    let mut active_cfg = app.tags_cfg.clone();
    active_cfg.label = Some("Tags & Labels".into());
    active_cfg.description = Some(
        "Click or type to open suggestions, or press Enter / comma (`,`) to add a custom pill"
            .into(),
    );
    active_cfg.error = app
        .tags_show_error
        .then(|| SharedString::from("Please include at least 2 tags"));

    let code = format!(
        r#"let cfg = TagsInputConfig {{
    label: Some("Tags & Labels".into()),
    description: Some("Press Enter or comma to add a tag".into()),
    error: {},
    max_tags: {:?},
    allow_duplicates: {},
    clearable: {},
    disabled: {},
    split_chars: &[',', ';'],
    pill_variant: PillVariant::{:?},
}};

fluent_tags_input(
    t, "tags", &self.tags_items, &cfg, is_open,
    self.tags_field.clone().into_any_element(),
    on_remove_idx, on_clear,
)"#,
        if app.tags_show_error {
            "Some(\"Please include at least 2 tags\".into())"
        } else {
            "None"
        },
        app.tags_cfg.max_tags,
        app.tags_cfg.allow_duplicates,
        app.tags_cfg.clearable,
        app.tags_cfg.disabled,
        app.tags_cfg.pill_variant
    );

    let typical_code = r#"// Built on `pills_input` + `fluent_pill`: subscribe to focus & text changes for live suggestions:
cx.on_focus_in(&tags_field.focus_handle(cx), window, |this, win, cx| {
    if !this.popups.is_open("tags") {
        this.open_tags_popup(win, cx);
    }
});

cx.subscribe(&tags_field, |this, _, ev: &TextInputEvent, cx| match ev {
    TextInputEvent::Changed(txt) if txt.contains(',') => {
        for part in txt.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            this.push_unique_tag(part.to_string());
        }
        this.tags_field.update(cx, |i, cx| i.set_value("", cx));
    }
    TextInputEvent::Submit(txt) if !txt.trim().is_empty() => {
        this.push_unique_tag(txt.trim().to_string());
        this.tags_field.update(cx, |i, cx| i.set_value("", cx));
    }
    _ => {}
});"#;

    let preview = div()
        .w(px(440.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(popover_anchor(
            &app.popups.anchors,
            ActivePopover::TagsInput.anchor_key(),
            div()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, win, cx| {
                        cx.stop_propagation();
                        if !this.tags_cfg.disabled {
                            let fh = this.tags_field.focus_handle(cx);
                            win.focus(&fh, cx);
                            if !this.is_popover_open(ActivePopover::TagsInput) {
                                this.open_popover(ActivePopover::TagsInput, win, cx);
                            }
                        }
                    }),
                )
                .child(fluent_tags_input(
                    t,
                    "demo-tags",
                    &app.tags_input_items,
                    &active_cfg,
                    open,
                    div()
                        .h(px(24.0))
                        .flex()
                        .items_center()
                        .child(app.tags_field.clone())
                        .into_any_element(),
                    cx.listener(|this, idx: &usize, _, cx| {
                        if *idx < this.tags_input_items.len() {
                            this.tags_input_items.remove(*idx);
                            cx.notify();
                        }
                    }),
                    Some(Box::new(cx.listener(|this, _, _, cx| {
                        this.tags_input_items.clear();
                        cx.notify();
                    }))),
                )),
        ))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child("Powered by the `pills_input` primitive — click to browse suggestions, type to filter, or press Enter / comma to add custom tags."),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "max_tags",
            Some(
                app.tags_cfg
                    .max_tags
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| "Unlimited".into())
                    .into(),
            ),
            param_segment(
                t,
                "tg-max",
                &[("none", "∞"), ("4", "4"), ("6", "6")],
                match app.tags_cfg.max_tags {
                    Some(4) => "4",
                    Some(6) => "6",
                    _ => "none",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.tags_cfg.max_tags = v.parse().ok();
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "pill_variant",
            Some(format!("{:?}", app.tags_cfg.pill_variant).into()),
            param_segment(
                t,
                "tg-var",
                &[("def", "Default"), ("sub", "Subtle"), ("acc", "Accent")],
                match app.tags_cfg.pill_variant {
                    PillVariant::Subtle => "sub",
                    PillVariant::Accent => "acc",
                    _ => "def",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.tags_cfg.pill_variant = match v.as_str() {
                        "sub" => PillVariant::Subtle,
                        "acc" => PillVariant::Accent,
                        _ => PillVariant::Default,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "allow_duplicates",
            param_switch(
                t,
                "tg-dup",
                app.tags_cfg.allow_duplicates,
                cx.listener(|this, _, _, cx| {
                    this.tags_cfg.allow_duplicates = !this.tags_cfg.allow_duplicates;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "error_state",
            param_switch(
                t,
                "tg-err",
                app.tags_show_error,
                cx.listener(|this, _, _, cx| {
                    this.tags_show_error = !this.tags_show_error;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "disabled",
            param_switch(
                t,
                "tg-dis",
                app.tags_cfg.disabled,
                cx.listener(|this, _, _, cx| {
                    this.tags_cfg.disabled = !this.tags_cfg.disabled;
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
            "TagsInput",
            "Unified pills & freeform tags input supporting Enter / comma splitting, validation error states, max tag limits, and a live suggestions dropdown.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-tags-input",
                title: "fluent_tags_input + fluent_tags_input_dropdown (built on pills_input)",
                qt_equiv: "FluentTagsInput / PillsInput",
                summary: "Combines the `pills_input` shell (label, description, error border, wrapping chips, inline field) with freeform tag creation and floating autocomplete suggestions.",
                props: &[
                    PropDoc::new("label / description / error", "Option<SharedString>", "None", "Field header label, helper caption, and validation error border."),
                    PropDoc::new("max_tags", "Option<usize>", "None", "Caps tag count and shows a live `n/max` indicator."),
                    PropDoc::new("allow_duplicates", "bool", "false", "Rejects duplicate tags case-insensitively when false."),
                    PropDoc::new("split_chars", "&[char]", "[',', ';']", "Characters that automatically commit the current token as a tag."),
                    PropDoc::new("pill_variant", "PillVariant", "Default", "Default, Subtle, Accent, or Contrast chip styling."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_input", t.bg_input, "PillsInput field container"),
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Tag pill fill"),
                    StyleTokenDoc::color("t.danger", t.danger, "Error validation border"),
                ],
                style_notes: &[
                    "Lower-level `pills_input` & `PillsInputConfig` remain exported if you want to build a custom pill-based input directly.",
                    "Dropdown uses non-focus-stealing `PopupWindowOptions { focus: false, .. }` so typing stays smooth while suggestions filter live.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
