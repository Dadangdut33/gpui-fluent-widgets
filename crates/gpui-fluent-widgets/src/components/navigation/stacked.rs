use crate::common::anim::FluentAnimationType;
use crate::common::theme::FluentTheme;
use gpui::*;

/// Transition curve style for `StackedWidget` page switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StackedTransition {
    None,
    #[default]
    Opacity,
    PopUp,
    Entrance,
    DrillIn,
}

/// Transition-ready container (`OpacityAniStackedWidget` / `PopUpAniStackedWidget` / `DrillInTransitionStackedWidget`).
/// Pass `progress` in `0.0..=1.0` from `UiAnimator`, or use [`animated_stacked_widget`] for
/// automatic integrated `t.motion` transitions keyed by page id.
pub fn stacked_widget(
    progress: f32,
    transition: StackedTransition,
    content: impl IntoElement,
) -> Div {
    let p = progress.clamp(0.0, 1.0);
    let base = div().w_full().min_w(px(0.0));
    match transition {
        StackedTransition::None => base.child(content),
        StackedTransition::Opacity => base.opacity(p).child(content),
        StackedTransition::PopUp | StackedTransition::Entrance => base
            .opacity(0.35 + 0.65 * p)
            .pt(px((1.0 - p) * 14.0))
            .child(content),
        StackedTransition::DrillIn => base
            .opacity(0.35 + 0.65 * p)
            .pl(px((1.0 - p) * 18.0))
            .child(content),
    }
}

/// Automatically animated stacked view container driven by `t.motion`.
///
/// Pass a unique `page_id` per active view (e.g. `format!("stk-page-{idx}")`) so every page
/// switch automatically triggers the configured `StackedTransition` animation.
pub fn animated_stacked_widget(
    t: FluentTheme,
    page_id: impl Into<ElementId>,
    transition: StackedTransition,
    content: impl IntoElement,
) -> Div {
    if !t.motion.is_enabled() || transition == StackedTransition::None {
        return div().w_full().min_w(px(0.0)).child(content);
    }
    let anim = t.motion.animation(220.0, FluentAnimationType::FastInvoke);
    div().w_full().min_w(px(0.0)).child(
        div()
            .w_full()
            .min_w(px(0.0))
            .child(content)
            .with_animation(page_id, anim, move |d, p| match transition {
                StackedTransition::None => d,
                StackedTransition::Opacity => d.opacity(p),
                StackedTransition::PopUp | StackedTransition::Entrance => {
                    d.opacity(0.2 + 0.8 * p).mt(px((1.0 - p) * 14.0))
                }
                StackedTransition::DrillIn => {
                    d.opacity(0.2 + 0.8 * p).ml(px((1.0 - p) * 20.0))
                }
            }),
    )
}
