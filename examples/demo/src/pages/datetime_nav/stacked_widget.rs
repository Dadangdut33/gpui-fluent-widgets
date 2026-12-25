use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_segment,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

pub(crate) fn render_stacked_widget_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"animated_stacked_widget(
    t,
    SharedString::from(format!("stack-panel-{{}}", {})),
    StackedTransition::{:?},
    panel_content,
)"#,
        app.stacked_idx, app.stacked_transition
    );

    let typical_code = r#"let body = match self.active_tab {
    0 => render_overview(t),
    1 => render_analytics(t),
    _ => render_deployments(t),
};
animated_stacked_widget(
    t,
    SharedString::from(format!("view-{}", self.active_tab)),
    StackedTransition::PopUp,
    body,
)"#;

    let panels = [
        (
            "Overview Panel",
            "First stacked view with smooth GPU entrance transition.",
        ),
        (
            "Analytics Panel",
            "Second stacked view — notice the motion honors `t.motion` preset.",
        ),
        (
            "Deployments Panel",
            "Third stacked view with PopUp / DrillIn / Opacity transitions.",
        ),
    ];
    let (ptitle, pdesc) = panels[app.stacked_idx % panels.len()];

    let preview = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(exclusive_lite_filter(
            t,
            "stk-sw",
            &[("0", "Overview"), ("1", "Analytics"), ("2", "Deployments")],
            &app.stacked_idx.to_string(),
            cx.listener(|this, v: &String, _, cx| {
                this.stacked_idx = v.parse().unwrap_or(0);
                cx.notify();
            }),
        ))
        .child(animated_stacked_widget(
            t,
            SharedString::from(format!(
                "demo-stacked-{}-{:?}",
                app.stacked_idx, app.stacked_transition
            )),
            app.stacked_transition,
            div()
                .p(px(16.0))
                .rounded(px(8.0))
                .bg(t.bg_card)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(ptitle),
                )
                .child(div().text_xs().text_color(t.text_secondary).child(pdesc)),
        ));

    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "transition",
            Some(format!("{:?}", app.stacked_transition).into()),
            param_segment(
                t,
                "stk-tr",
                &[("pop", "PopUp"), ("drill", "DrillIn"), ("op", "Opacity")],
                match app.stacked_transition {
                    StackedTransition::DrillIn => "drill",
                    StackedTransition::Opacity => "op",
                    _ => "pop",
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.stacked_transition = match v.as_str() {
                        "drill" => StackedTransition::DrillIn,
                        "op" => StackedTransition::Opacity,
                        _ => StackedTransition::PopUp,
                    };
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
            "NAVIGATION",
            "StackedWidget",
            "Animated view switcher supporting `PopUp`, `DrillIn`, and `Opacity` Fluent transitions.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "nav-stacked",
                title: "animated_stacked_widget",
                qt_equiv: "PopUpAniStackedWidget / OpacityAniStackedWidget",
                summary: "Keyed animation container that smoothly transitions whenever its active page key changes.",
                props: &[
                    PropDoc::new("key", "ElementId", "—", "Unique ID per view to trigger transition on change."),
                    PropDoc::new("transition", "StackedTransition", "PopUp", "PopUp, DrillIn, Opacity, or None."),
                ],
                style_tokens: &[StyleTokenDoc::motion("t.motion", "Controls duration & easing curve")],
                style_notes: &["Include the active page index in the `ElementId` so GPUI triggers a fresh entrance animation on switch."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
