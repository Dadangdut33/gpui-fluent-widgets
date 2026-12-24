use crate::common::color::{mix_rgba, rgba_with_alpha};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::buttons::{ButtonVariant, push_button};
use crate::components::popover::PopoverPlacement;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Tail placement for `TeachingTip` callouts (`TeachingTipTailPosition`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TeachingTipTailPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
    None,
}

impl TeachingTipTailPosition {
    /// Returns the paired [`PopoverPlacement`] so the TeachingTip popup opens on
    /// the side of its anchor that this directional beak tail points back toward.
    pub fn recommended_placement(self) -> PopoverPlacement {
        match self {
            // Tail on top edge -> popup sits below target pointing up at it
            Self::Top => PopoverPlacement::Bottom,
            // Tail on bottom edge -> popup sits above target pointing down at it
            Self::Bottom => PopoverPlacement::Top,
            // Tail on left edge -> popup sits to the right of target pointing left at it
            Self::Left => PopoverPlacement::Right,
            // Tail on right edge -> popup sits to the left of target pointing right at it
            Self::Right => PopoverPlacement::Left,
            Self::None => PopoverPlacement::BottomStart,
        }
    }
}

/// Rich guided onboarding callout bubble with accent hero header band, prominent directional
/// beak tail, step badge, and primary/secondary action footer (`TeachingTipView` / `TeachingTip`).
#[allow(clippy::too_many_arguments)]
pub fn teaching_tip_view_rich(
    t: FluentTheme,
    icon: Option<&'static str>,
    step_badge: Option<SharedString>,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    tail: TeachingTipTailPosition,
    primary_action: Option<(SharedString, crate::common::tooltip::ClickHandler)>,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let header_tint = rgba_with_alpha(t.accent, if t.is_dark { 0.16 } else { 0.10 });
    let fill_col = match tail {
        TeachingTipTailPosition::Top => {
            mix_rgba(t.bg_popup, t.accent, if t.is_dark { 0.16 } else { 0.10 })
        }
        _ => t.bg_popup,
    };
    let border_col = rgba_with_alpha(t.accent, 0.45);
    let tail_el = |pos: TeachingTipTailPosition| -> AnyElement {
        let (w, h) = match pos {
            TeachingTipTailPosition::Top | TeachingTipTailPosition::Bottom => (20.0, 11.0),
            TeachingTipTailPosition::Left | TeachingTipTailPosition::Right => (11.0, 20.0),
            TeachingTipTailPosition::None => (0.0, 0.0),
        };
        canvas(
            move |_b, _w, _cx| {},
            move |bounds, _, window, _cx| {
                if pos == TeachingTipTailPosition::None {
                    return;
                }
                let bx = f32::from(bounds.origin.x);
                let by = f32::from(bounds.origin.y);
                let bw = f32::from(bounds.size.width);
                let bh = f32::from(bounds.size.height);
                let (p0, p1, p2) = match pos {
                    TeachingTipTailPosition::Top => (
                        point(px(bx + bw * 0.5), px(by)),
                        point(px(bx), px(by + bh)),
                        point(px(bx + bw), px(by + bh)),
                    ),
                    TeachingTipTailPosition::Bottom => (
                        point(px(bx), px(by)),
                        point(px(bx + bw), px(by)),
                        point(px(bx + bw * 0.5), px(by + bh)),
                    ),
                    TeachingTipTailPosition::Left => (
                        point(px(bx), px(by + bh * 0.5)),
                        point(px(bx + bw), px(by)),
                        point(px(bx + bw), px(by + bh)),
                    ),
                    TeachingTipTailPosition::Right => (
                        point(px(bx), px(by)),
                        point(px(bx), px(by + bh)),
                        point(px(bx + bw), px(by + bh * 0.5)),
                    ),
                    TeachingTipTailPosition::None => return,
                };
                let mut tri = PathBuilder::fill();
                tri.move_to(p0);
                tri.line_to(p1);
                tri.line_to(p2);
                tri.close();
                if let Ok(path) = tri.build() {
                    window.paint_path(path, fill_col);
                }
                let mut edge = PathBuilder::stroke(px(1.2));
                edge.move_to(p1);
                edge.line_to(p0);
                edge.line_to(p2);
                if let Ok(path) = edge.build() {
                    window.paint_path(path, border_col);
                }
            },
        )
        .w(px(w))
        .h(px(h))
        .into_any_element()
    };

    let close_rc = on_close.map(Rc::new);
    let close_hdr = close_rc.clone();
    let close_ftr = close_rc.clone();

    let card = div()
        .w(px(344.0))
        .rounded(px(10.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(border_col)
        .shadow_lg()
        .overflow_hidden()
        .flex()
        .flex_col()
        // Accent hero header band — distinctly separates TeachingTip from lightweight Flyout
        .child(
            div()
                .w_full()
                .px(px(14.0))
                .py(px(11.0))
                .bg(header_tint)
                .border_b_1()
                .border_color(rgba_with_alpha(t.accent, 0.22))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .min_w(px(0.0))
                        .flex_1()
                        .child(
                            div()
                                .w(px(30.0))
                                .h(px(30.0))
                                .rounded(px(999.0))
                                .bg(rgba_with_alpha(t.accent, 0.22))
                                .border_1()
                                .border_color(rgba_with_alpha(t.accent, 0.40))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(fluent_icon(icon.unwrap_or("sparkles"), 15.0, t.accent)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .min_w(px(0.0))
                                .when_some(step_badge, |d, badge| {
                                    d.child(
                                        div()
                                            .text_size(px(9.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.accent)
                                            .child(badge),
                                    )
                                })
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.text_primary)
                                        .truncate()
                                        .child(title.into()),
                                ),
                        ),
                )
                .when_some(close_hdr, |d, cb| {
                    d.child(
                        div()
                            .id("teaching-tip-close")
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.10)))
                            .child(fluent_icon("close", 12.0, t.text_secondary))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |ev, win, cx| {
                                cx.stop_propagation();
                                cb(ev, win, cx);
                            }),
                    )
                }),
        )
        // Body copy
        .child(
            div()
                .px(px(14.0))
                .py(px(12.0))
                .text_xs()
                .text_color(t.text_secondary)
                .child(content.into()),
        )
        // Action footer (always present when primary action or dismiss is supplied)
        .when(primary_action.is_some() || close_ftr.is_some(), |d| {
            d.child(
                div()
                    .px(px(14.0))
                    .py(px(10.0))
                    .bg(t.bg_window)
                    .border_t_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .when_some(close_ftr, |row, cb| {
                        row.child(push_button(
                            t,
                            "tt-dismiss",
                            "Dismiss",
                            ButtonVariant::Standard,
                            move |ev, w, cx| {
                                cx.stop_propagation();
                                cb(ev, w, cx);
                            },
                        ))
                    })
                    .when_some(primary_action, |row, (lbl, cb)| {
                        row.child(push_button(
                            t,
                            "tt-primary",
                            lbl,
                            ButtonVariant::Primary,
                            move |ev, w, cx| {
                                cx.stop_propagation();
                                cb(ev, w, cx);
                            },
                        ))
                    }),
            )
        });

    match tail {
        TeachingTipTailPosition::Top => div()
            .flex()
            .flex_col()
            .items_center()
            .child(div().mb(px(-1.0)).child(tail_el(tail)))
            .child(card),
        TeachingTipTailPosition::Bottom => div()
            .flex()
            .flex_col()
            .items_center()
            .child(card)
            .child(div().mt(px(-1.0)).child(tail_el(tail))),
        TeachingTipTailPosition::Left => div()
            .flex()
            .flex_row()
            .items_center()
            .child(div().mr(px(-1.0)).child(tail_el(tail)))
            .child(card),
        TeachingTipTailPosition::Right => div()
            .flex()
            .flex_row()
            .items_center()
            .child(card)
            .child(div().ml(px(-1.0)).child(tail_el(tail))),
        TeachingTipTailPosition::None => card,
    }
}

/// Rich onboarding callout bubble with hero header band, triangular beak tail, and dismiss footer (`TeachingTipView` / `TeachingTip`).
pub fn teaching_tip_view(
    t: FluentTheme,
    icon: Option<&'static str>,
    title: impl Into<SharedString>,
    content: impl Into<SharedString>,
    tail: TeachingTipTailPosition,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    teaching_tip_view_rich(
        t,
        icon,
        Some("GUIDED TIP".into()),
        title,
        content,
        tail,
        None,
        on_close,
    )
}
