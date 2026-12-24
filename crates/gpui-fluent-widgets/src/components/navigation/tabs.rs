use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Document tab descriptor for `TabBar` / `TabWidget`.
#[derive(Debug, Clone)]
pub struct TabItem {
    pub id: String,
    pub title: String,
    pub icon: Option<&'static str>,
    pub closable: bool,
}

/// Multi-document tab strip with optional add & close buttons (`TabBar`).
pub fn tab_bar(
    t: FluentTheme,
    id_prefix: &'static str,
    tabs: &[TabItem],
    active_id: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_add: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let cb_sel = Rc::new(on_select);
    let cb_cls = Rc::new(on_close);
    let mut row = div()
        .w_full()
        .h(px(36.0))
        .px(px(6.0))
        .bg(t.bg_window)
        .border_b_1()
        .border_color(t.border_subtle)
        .flex()
        .items_end()
        .gap(px(4.0));
    for (idx, tab) in tabs.iter().enumerate() {
        let active = tab.id == active_id;
        let id_sel = tab.id.clone();
        let id_cls = tab.id.clone();
        let sel_c = Rc::clone(&cb_sel);
        let cls_c = Rc::clone(&cb_cls);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .h(px(30.0))
                .px(px(10.0))
                .rounded_t(px(6.0))
                .flex()
                .items_center()
                .gap(px(7.0))
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(t.bg_card)
                        .border_t_1()
                        .border_l_1()
                        .border_r_1()
                        .border_color(t.border_subtle)
                        .text_color(t.text_primary)
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .when(!active, |d| {
                    d.text_color(t.text_secondary)
                        .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_primary))
                })
                .when_some(tab.icon, |d, ic| {
                    d.child(fluent_icon(
                        ic,
                        13.0,
                        if active { t.accent } else { t.text_muted },
                    ))
                })
                .child(div().text_xs().child(tab.title.clone()))
                .when(tab.closable, |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("{id_prefix}-close-{idx}")))
                            .w(px(18.0))
                            .h(px(18.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.12)))
                            .child(fluent_icon("close", 10.0, t.text_muted))
                            .on_click(move |_, win, cx| {
                                cx.stop_propagation();
                                cls_c(&id_cls, win, cx);
                            }),
                    )
                })
                .on_click(move |_, win, cx| sel_c(&id_sel, win, cx)),
        );
    }
    if let Some(add_cb) = on_add {
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-add")))
                .w(px(28.0))
                .h(px(28.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("plus", 13.0, t.text_secondary))
                .on_click(move |ev, win, cx| add_cb(ev, win, cx)),
        );
    }
    row
}
