use super::font::interface_font;
use super::theme::FluentTheme;
use gpui::*;

/// Shared boxed click callback alias matching GPUI click listeners.
pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Preferred tooltip placement matching `ToolTipPosition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolTipPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Precondition guard attached to interactive buttons so unavailable actions render disabled
/// with a clear explanatory tooltip telling the user why the action cannot run yet.
#[derive(Debug, Clone)]
pub struct ActionGuard {
    pub enabled: bool,
    pub tooltip: SharedString,
}

impl ActionGuard {
    pub fn ready(tooltip: impl Into<SharedString>) -> Self {
        Self {
            enabled: true,
            tooltip: tooltip.into(),
        }
    }

    pub fn disabled(reason: impl Into<SharedString>) -> Self {
        Self {
            enabled: false,
            tooltip: reason.into(),
        }
    }

    pub fn check(
        ok: bool,
        ready_tip: impl Into<SharedString>,
        disabled_reason: impl Into<SharedString>,
    ) -> Self {
        if ok {
            Self::ready(ready_tip)
        } else {
            Self::disabled(disabled_reason)
        }
    }
}

/// Fluent Design themed hover tooltip card (`ToolTip`).
pub struct FluentTooltip {
    text: SharedString,
    theme: FluentTheme,
    disabled_hint: bool,
}

impl FluentTooltip {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(
        text: impl Into<SharedString>,
        theme: FluentTheme,
        disabled_hint: bool,
        cx: &mut App,
    ) -> AnyView {
        cx.new(|_| Self {
            text: text.into(),
            theme,
            disabled_hint,
        })
        .into()
    }
}

impl Render for FluentTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        div()
            .font_family(interface_font(cx))
            .max_w(px(320.0))
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(6.0))
            .bg(t.bg_popup)
            .border_1()
            .border_color(if self.disabled_hint {
                t.warning
            } else {
                t.border_control
            })
            .shadow_md()
            .text_xs()
            .text_color(t.text_primary)
            .child(self.text.clone())
    }
}

/// Attaches a Fluent Design tooltip to any stateful interactive element.
pub fn with_fluent_tooltip<E: StatefulInteractiveElement>(
    el: E,
    t: FluentTheme,
    text: impl Into<SharedString>,
    disabled_hint: bool,
) -> E {
    let text = text.into();
    if text.is_empty() {
        return el;
    }
    el.tooltip(move |_window, cx| {
        let text = text.clone();
        FluentTooltip::new(text, t, disabled_hint, cx)
    })
}
