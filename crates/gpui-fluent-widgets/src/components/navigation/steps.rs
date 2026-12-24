use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Wizard / setup stepper circle + label item.
pub fn stepper_step(
    t: FluentTheme,
    index: usize,
    title: impl Into<SharedString>,
    done: bool,
    current: bool,
) -> Div {
    let bg = if done || current {
        t.accent
    } else {
        t.bg_control
    };
    let fg = if done || current {
        t.accent_text
    } else {
        t.text_muted
    };
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .w(px(22.0))
                .h(px(22.0))
                .rounded(px(999.0))
                .bg(bg)
                .border_1()
                .border_color(if done || current {
                    t.accent
                } else {
                    t.border_control
                })
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(fg)
                .when(done, |d| d.child(fluent_icon("check", 12.0, fg)))
                .when(!done, |d| d.child(format!("{index}"))),
        )
        .child(
            div()
                .text_xs()
                .font_weight(if current {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if current || done {
                    t.text_primary
                } else {
                    t.text_muted
                })
                .child(title.into()),
        )
}
