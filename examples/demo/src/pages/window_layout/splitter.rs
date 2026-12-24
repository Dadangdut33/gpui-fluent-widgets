use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_segment, param_slider, param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// 10. Splitter page
pub(crate) fn render_splitter_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let code = format!(
        r#"fluent_splitter(
    t,
    "my-splitter",
    &self.splitter_state,
    SplitterConfig {{
        orientation: SplitterOrientation::{:?},
        line_size_px: {:.1},
        with_handle: {},
        height_px: 260.0,
    }},
    vec![pane_1, pane_2, pane_3],
    on_drag,
    on_toggle_collapse,
)"#,
        app.splitter_cfg.orientation, app.splitter_cfg.line_size_px, app.splitter_cfg.with_handle
    );

    let typical_code = r#"// 1. Initialize SplitterState once on your view:
let splitter_state = SplitterState::new(vec![
    SplitterPaneSpec::new(26.0, 14.0, 55.0).collapsible(true),
    SplitterPaneSpec::new(48.0, 20.0, 72.0),
    SplitterPaneSpec::new(26.0, 14.0, 55.0).collapsible(true),
]);

// 2. Wire root mouse handlers so fast pointer drags stay locked:
root.on_mouse_move(|ev, win, cx| { handle_splitter_drag_move(ev, win, cx); })
    .on_mouse_up(MouseButton::Left, |_, _, _| { end_splitter_drag(); })"#;

    let pane_card = |title: &str, pct: f32, hint: &str| {
        div()
            .size_full()
            .p(px(14.0))
            .bg(t.bg_canvas)
            .flex()
            .flex_col()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .child(title.to_string()),
                    )
                    .child(badge(
                        rgba_with_alpha(t.accent, 0.16),
                        t.accent,
                        format!("{:.0}%", pct),
                    )),
            )
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(t.text_muted)
                    .child(hint.to_string()),
            )
            .into_any_element()
    };

    let s = &app.splitter_state;
    let preview = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(fluent_splitter(
            t,
            "demo-split",
            s,
            app.splitter_cfg,
            vec![
                pane_card("Explorer", s.sizes_pct[0], "Collapsible (double-click handle)"),
                pane_card("Editor Canvas", s.sizes_pct[1], "Min 20% — Max 72%"),
                pane_card("Inspector", s.sizes_pct[2], "Collapsible right/bottom pane"),
            ],
            {
                let ent = cx.entity().clone();
                move |idx, pair, delta, _, cx| {
                    ent.update(cx, |this, cx| {
                        this.splitter_state.apply_drag(idx, pair, delta);
                        cx.notify();
                    });
                }
            },
            {
                let ent = cx.entity().clone();
                move |idx, _, cx| {
                    ent.update(cx, |this, cx| {
                        this.splitter_state.toggle_collapse(idx);
                        cx.notify();
                    });
                }
            },
        ))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child("Tip: Drag any separator bar smoothly, or double-click a handle to collapse/restore.")
                .child(push_button(
                    t,
                    "spl-reset",
                    "Reset panes",
                    ButtonVariant::Standard,
                    cx.listener(|this, _, _, cx| {
                        this.splitter_state.reset();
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
            "orientation",
            Some(format!("{:?}", app.splitter_cfg.orientation).into()),
            param_segment(
                t,
                "spl-orient",
                &[("h", "Horizontal"), ("v", "Vertical")],
                if app.splitter_cfg.orientation == SplitterOrientation::Horizontal {
                    "h"
                } else {
                    "v"
                },
                cx.listener(|this, v: &String, _, cx| {
                    this.splitter_cfg.orientation = if v == "v" {
                        SplitterOrientation::Vertical
                    } else {
                        SplitterOrientation::Horizontal
                    };
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "with_handle",
            param_switch(
                t,
                "spl-hdl",
                app.splitter_cfg.with_handle,
                cx.listener(|this, _, _, cx| {
                    this.splitter_cfg.with_handle = !this.splitter_cfg.with_handle;
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "line_size_px",
            param_slider(
                t,
                "spl-ls",
                app.splitter_cfg.line_size_px,
                2.0,
                12.0,
                cx.listener(|this, v: &f32, _, cx| {
                    this.splitter_cfg.line_size_px = *v;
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
            "LAYOUT",
            "Splitter",
            "Resizable multi-pane split layout with drag handles, min/max clamping, and collapsible panels.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "layout-splitter",
                title: "fluent_splitter + SplitterState",
                qt_equiv: "QSplitter / FluentSplitter",
                summary: "Wire `handle_splitter_drag_move` and `end_splitter_drag` on your root window so fast drags never lose pointer tracking.",
                props: &[
                    PropDoc::new("orientation", "SplitterOrientation", "Horizontal", "Horizontal side-by-side or Vertical top-to-bottom panes."),
                    PropDoc::new("with_handle", "bool", "true", "Displays the centered grip bar on every separator."),
                    PropDoc::new("line_size_px", "f32", "4.0", "Thickness of the draggable splitter separator."),
                    PropDoc::new("SplitterPaneSpec::collapsible", "bool", "false", "Allows dragging past threshold or double-clicking to collapse to 0%."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.border_subtle", t.border_subtle, "Resting separator track"),
                    StyleTokenDoc::color("t.accent", t.accent, "Active hover highlight on resize handle"),
                ],
                style_notes: &["Supports 2, 3, or N panes by pushing additional `SplitterPaneSpec` entries into `SplitterState::new`."],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
