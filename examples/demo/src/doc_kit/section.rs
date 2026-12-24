use super::types::{ComponentDoc, DocTab, PropDoc, StyleTokenDoc};
use crate::DemoApp;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// Interactive Fluent component documentation view:
/// - Component header with equivalent API badge
/// - Live interactive preview + redesigned Windows 11 Fluent Properties inspector
/// - Underlined Fluent tabbed navigation (`Rust Code` with BOTH Live Preview code AND Typical Usage,
///   `Parameters` API table, and `Styling & Tokens` live theme swatch guide)
pub(crate) fn doc_section(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
    doc: ComponentDoc<'_>,
    preview: impl IntoElement,
    controls: Option<AnyElement>,
) -> Div {
    let section_id = doc.id;
    let active_tab = app.doc_tab(section_id);
    let code_for_view = doc.code.clone();
    let typical_for_view = doc.typical_code.to_string();

    // Sync both syntax-highlighted selectable FluentCodeView entities with the active page & theme.
    app.doc_code_view.update(cx, |cv, cx| {
        cv.set_theme(t, cx);
        cv.set_code(code_for_view, cx);
    });
    app.doc_code_typical.update(cx, |cv, cx| {
        cv.set_theme(t, cx);
        cv.set_code(typical_for_view, cx);
    });

    let tab_body: AnyElement = match active_tab {
        DocTab::Code => div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .child(badge(
                                        rgba_with_alpha(t.accent, 0.16),
                                        t.accent,
                                        "CURRENT PREVIEW",
                                    ))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child("Live Component Code"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(t.text_muted)
                                    .child("Updates automatically as you adjust Properties"),
                            ),
                    )
                    .child(app.doc_code_view.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .child(badge(t.bg_control, t.text_secondary, "TYPICAL USAGE"))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child("Idiomatic Application Pattern"),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(t.text_muted)
                                    .child("Standard setup with state & event wiring"),
                            ),
                    )
                    .child(app.doc_code_typical.clone()),
            )
            .into_any_element(),
        DocTab::Parameters => render_props_table(t, doc.props).into_any_element(),
        DocTab::Styling => {
            render_styling_guide(t, doc.style_tokens, doc.style_notes).into_any_element()
        }
    };

    // Animated Fluent Pivot Tabbed Navigation Bar (spring-gliding bottom accent indicator!)
    let pivot_items = [
        PivotItem::new("code", "Rust Code").with_icon("code"),
        PivotItem::new("params", "Parameters").with_icon("sliders"),
        PivotItem::new("styling", "Styling & Tokens").with_icon("palette"),
    ];
    let tab_strip = pivot_bar(
        t,
        format!("doc-pivot-{section_id}"),
        &pivot_items,
        active_tab.as_id(),
        cx.listener(move |this, target_id: &String, _, cx| {
            this.set_doc_tab(section_id, DocTab::from_id(target_id));
            cx.notify();
        }),
    )
    .with_bottom_border(false);

    div()
        .w_full()
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .flex()
        .flex_col()
        // Header
        .child(
            div()
                .px(px(16.0))
                .py(px(12.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(doc.title.to_string()),
                        )
                        .child(badge(
                            t.bg_control,
                            t.text_secondary,
                            doc.qt_equiv.to_string(),
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(t.text_muted)
                        .child(doc.summary.to_string()),
                ),
        )
        // Live preview + redesigned Fluent Properties inspector panel
        .child(
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_stretch()
                .border_b_1()
                .border_color(t.border_subtle)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(320.0))
                        .p(px(18.0))
                        .bg(t.bg_canvas)
                        .flex()
                        .flex_col()
                        .justify_center()
                        .gap(px(12.0))
                        .child(preview),
                )
                .when_some(controls, |d, ctrl_el| {
                    d.child(
                        div()
                            .w(px(320.0))
                            .flex_shrink_0()
                            .bg(t.bg_window)
                            .border_l_1()
                            .border_color(t.border_subtle)
                            .flex()
                            .flex_col()
                            // Fluent Inspector Header Bar
                            .child(
                                div()
                                    .px(px(14.0))
                                    .py(px(10.0))
                                    .border_b_1()
                                    .border_color(t.border_subtle)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .w(px(22.0))
                                                    .h(px(22.0))
                                                    .rounded(px(5.0))
                                                    .bg(rgba_with_alpha(t.accent, 0.16))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(fluent_icon("sliders", 12.0, t.accent)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(t.text_primary)
                                                    .child("Properties"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px(px(7.0))
                                            .py(px(1.5))
                                            .rounded(px(999.0))
                                            .bg(rgba_with_alpha(t.success, 0.16))
                                            .text_size(px(9.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.success)
                                            .child("Live"),
                                    ),
                            )
                            // Structured Fluent property cards
                            .child(
                                div()
                                    .p(px(12.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(ctrl_el),
                            ),
                    )
                }),
        )
        // Fluent Underlined Tabbed Navigation Bar
        .child(
            div()
                .px(px(12.0))
                .bg(t.bg_window)
                .border_b_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(tab_strip)
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(t.text_muted)
                        .child(match active_tab {
                            DocTab::Code => "Select text or click Copy on either block",
                            DocTab::Parameters => "Public API reference",
                            DocTab::Styling => "Active FluentTheme tokens",
                        }),
                ),
        )
        // Active doc tab panel
        .child(div().p(px(14.0)).child(tab_body))
}

fn render_props_table(t: FluentTheme, props: &[PropDoc]) -> Div {
    let mut table = div()
        .w_full()
        .rounded(px(6.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_subtle)
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(12.0))
                .py(px(7.0))
                .bg(t.bg_control)
                .border_b_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .gap(px(10.0))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child(div().w(px(150.0)).flex_shrink_0().child("Parameter"))
                .child(div().w(px(175.0)).flex_shrink_0().child("Type"))
                .child(div().w(px(110.0)).flex_shrink_0().child("Default"))
                .child(div().flex_1().min_w(px(0.0)).child("Description")),
        );

    let len = props.len();
    for (idx, p) in props.iter().enumerate() {
        let mut row = div()
            .px(px(12.0))
            .py(px(7.0))
            .flex()
            .items_start()
            .gap(px(10.0))
            .text_size(px(11.0));
        if idx + 1 < len {
            row = row.border_b_1().border_color(t.border_subtle);
        }
        table = table.child(
            row.child(
                div()
                    .w(px(150.0))
                    .flex_shrink_0()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.accent)
                    .child(p.name),
            )
            .child(
                div()
                    .w(px(175.0))
                    .flex_shrink_0()
                    .text_color(t.text_secondary)
                    .child(p.ty),
            )
            .child(
                div()
                    .w(px(110.0))
                    .flex_shrink_0()
                    .text_color(t.text_muted)
                    .child(p.default),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .text_color(t.text_primary)
                    .child(p.description),
            ),
        );
    }
    table
}

fn render_styling_guide(t: FluentTheme, tokens: &[StyleTokenDoc], notes: &[&str]) -> Div {
    let mut token_list = div().flex().flex_wrap().gap(px(8.0));
    for tok in tokens {
        token_list = token_list.child(
            div()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .gap(px(8.0))
                .when_some(tok.swatch, |d, col| {
                    d.child(
                        div()
                            .w(px(14.0))
                            .h(px(14.0))
                            .rounded(px(4.0))
                            .bg(col)
                            .border_1()
                            .border_color(t.border_control)
                            .flex_shrink_0(),
                    )
                })
                .when(tok.swatch.is_none(), |d| {
                    d.child(fluent_icon("sparkles", 13.0, t.accent))
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(tok.token),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(t.text_muted)
                                .child(tok.usage),
                        ),
                ),
        );
    }

    let mut tips = div().flex().flex_col().gap(px(5.0));
    for note in notes {
        tips = tips.child(
            div()
                .flex()
                .items_start()
                .gap(px(7.0))
                .text_xs()
                .text_color(t.text_secondary)
                .child(div().pt(px(2.0)).child(fluent_icon("check", 11.0, t.accent)))
                .child(div().flex_1().child((*note).to_string())),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child("ACTIVE FLUENTTHEME TOKENS"),
        )
        .child(token_list)
        .child(
            div()
                .pt(px(4.0))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_muted)
                .child("HOW TO CUSTOMIZE & STYLE"),
        )
        .child(tips)
}
