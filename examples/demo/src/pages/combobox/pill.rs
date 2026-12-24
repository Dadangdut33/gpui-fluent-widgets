use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ---------------------------------------------------------------------------
// 6. Pill
// ---------------------------------------------------------------------------
pub(crate) fn render_pill_page(app: &DemoApp, t: FluentTheme, cx: &mut Context<DemoApp>) -> Div {
    let code = format!(
        r#"pill_group(
    6.0,
    vec![
        fluent_pill(
            t, "pill-1", "GPUI 0.3",
            PillSize::{:?}, PillVariant::{:?},
            {}, {}, Some(Box::new(on_remove)),
        ).into_any_element(),
    ],
)"#,
        app.pill_demo_size, app.pill_demo_variant, app.pill_demo_disabled, app.pill_demo_removable
    );

    let typical_code = r#"let chips: Vec<AnyElement> = self.tags.iter().enumerate().map(|(i, tag)| {
    fluent_pill(
        t,
        SharedString::from(format!("tag-{i}")),
        tag.clone(),
        PillSize::Sm,
        PillVariant::Subtle,
        false,
        true,
        Some(Box::new(cx.listener(move |this, _, _, cx| {
            this.tags.remove(i);
            cx.notify();
        }))),
    ).into_any_element()
}).collect();

pill_group(6.0, chips)"#;

    let pills: Vec<AnyElement> = app
        .pill_demo_items
        .iter()
        .enumerate()
        .map(|(idx, label)| {
            fluent_pill(
                t,
                SharedString::from(format!("pill-demo-rm-{idx}")),
                label.clone(),
                app.pill_demo_size,
                app.pill_demo_variant,
                app.pill_demo_disabled,
                app.pill_demo_removable,
                Some(Box::new(cx.listener(move |this, _, _, cx| {
                    if idx < this.pill_demo_items.len() {
                        this.pill_demo_items.remove(idx);
                        cx.notify();
                    }
                }))),
            )
            .into_any_element()
        })
        .collect();

    let preview = div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(12.0))
        .child(if pills.is_empty() {
            div()
                .text_xs()
                .text_color(t.text_muted)
                .child("All pills removed — click Restore Defaults to bring them back.")
                .into_any_element()
        } else {
            pill_group(6.0, pills).into_any_element()
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(push_button(
                    t,
                    "pill-reset",
                    "Restore Defaults",
                    ButtonVariant::Standard,
                    cx.listener(|this, _, _, cx| {
                        this.pill_demo_items = vec![
                            "GPUI 0.3".into(),
                            "Fluent Design".into(),
                            "DirectX 11".into(),
                            "Windows 11".into(),
                        ];
                        cx.notify();
                    }),
                ))
                .child(push_button(
                    t,
                    "pill-add-one",
                    "Add Pill",
                    ButtonVariant::Outlined,
                    cx.listener(|this, _, _, cx| {
                        let n = this.pill_demo_items.len() + 1;
                        this.pill_demo_items.push(format!("Item {n}"));
                        cx.notify();
                    }),
                )),
        );

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "size",
            Some(format!("{:?}", app.pill_demo_size).into()),
            param_segment(
                t,
                "pl-sz",
                &[("xs", "XS"), ("sm", "SM"), ("md", "MD"), ("lg", "LG")],
                match app.pill_demo_size {
                    PillSize::Xs => "xs",
                    PillSize::Md => "md",
                    PillSize::Lg => "lg",
                    _ => "sm",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.pill_demo_size = match v.as_str() {
                        "xs" => PillSize::Xs,
                        "md" => PillSize::Md,
                        "lg" => PillSize::Lg,
                        _ => PillSize::Sm,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_block(
            t,
            "variant",
            Some(format!("{:?}", app.pill_demo_variant).into()),
            param_segment(
                t,
                "pl-var",
                &[
                    ("def", "Default"),
                    ("sub", "Subtle"),
                    ("acc", "Accent"),
                    ("con", "Contrast"),
                ],
                match app.pill_demo_variant {
                    PillVariant::Subtle => "sub",
                    PillVariant::Accent => "acc",
                    PillVariant::Contrast => "con",
                    _ => "def",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.pill_demo_variant = match v.as_str() {
                        "sub" => PillVariant::Subtle,
                        "acc" => PillVariant::Accent,
                        "con" => PillVariant::Contrast,
                        _ => PillVariant::Default,
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "with_remove",
            param_switch(
                t,
                "pl-rm",
                app.pill_demo_removable,
                cx.listener(|this, _, _, cx| {
                    this.pill_demo_removable = !this.pill_demo_removable;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "disabled",
            param_switch(
                t,
                "pl-dis",
                app.pill_demo_disabled,
                cx.listener(|this, _, _, cx| {
                    this.pill_demo_disabled = !this.pill_demo_disabled;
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
            "Pill",
            "Removable chip primitive used standalone or composed inside `PillGroup`, `PillsInput`, `MultiSelect`, and `TagsInput`.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "cb-pill",
                title: "fluent_pill & pill_group",
                qt_equiv: "FluentPill / PillGroup",
                summary: "Supports 4 sizes, 4 visual variants, disabled styling, and click-isolated remove buttons.",
                props: &[
                    PropDoc::new("size_preset", "PillSize", "Sm", "Xs, Sm, Md, or Lg height and typography scale."),
                    PropDoc::new("variant", "PillVariant", "Default", "Default, Subtle, Accent, or Contrast palette."),
                    PropDoc::new("with_remove", "bool", "true", "Displays the interactive `×` remove icon."),
                    PropDoc::new("disabled", "bool", "false", "Dims pill and hides remove action."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.bg_control", t.bg_control, "Default pill surface"),
                    StyleTokenDoc::color("t.accent", t.accent, "Subtle & Accent pill highlight"),
                ],
                style_notes: &["Click events on the remove `×` button automatically call `cx.stop_propagation()` so host inputs won't toggle unexpectedly."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
