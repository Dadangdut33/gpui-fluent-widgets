mod center;
mod flex;
mod frameless_window;
mod grid;
mod group;
mod home;
mod popup_window;
mod simple_grid;
mod space;
mod splitter;
mod stack;

pub(crate) use center::*;
pub(crate) use flex::*;
pub(crate) use frameless_window::*;
pub(crate) use grid::*;
pub(crate) use group::*;
pub(crate) use home::*;
pub(crate) use popup_window::*;
pub(crate) use simple_grid::*;
pub(crate) use space::*;
pub(crate) use splitter::*;
pub(crate) use stack::*;

use gpui::*;
use gpui_fluent_widgets::prelude::*;

fn demo_box(t: FluentTheme, label: &str) -> Div {
    div()
        .px(px(14.0))
        .py(px(10.0))
        .rounded(px(6.0))
        .bg(rgba_with_alpha(t.accent, 0.16))
        .border_1()
        .border_color(rgba_with_alpha(t.accent, 0.35))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.accent)
        .child(label.to_string())
}
