use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

// ---------------------------------------------------------------------------
// 1. Pill & PillGroup
// ---------------------------------------------------------------------------

/// Size preset for [`fluent_pill`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PillSize {
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
}

impl PillSize {
    fn metrics(self) -> (f32, f32, f32, f32) {
        // (height, pad_x, font_size, icon_size)
        match self {
            Self::Xs => (18.0, 6.0, 10.0, 9.0),
            Self::Sm => (22.0, 8.0, 11.0, 10.0),
            Self::Md => (26.0, 10.0, 12.0, 11.0),
            Self::Lg => (30.0, 12.0, 12.5, 12.0),
        }
    }
}

/// Visual tone for [`fluent_pill`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PillVariant {
    #[default]
    Default,
    Subtle,
    Accent,
    Contrast,
}

/// Compact removable pill chip (`Pill`), usable standalone or inside [`pills_input`],
/// [`fluent_multi_select`](super::fluent_multi_select), and [`fluent_tags_input`](super::fluent_tags_input).
#[allow(clippy::too_many_arguments)]
pub fn fluent_pill(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    size_preset: PillSize,
    variant: PillVariant,
    disabled: bool,
    with_remove: bool,
    on_remove: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let (h, px_pad, fs, ic_sz) = size_preset.metrics();
    let (bg, border, fg) = match variant {
        PillVariant::Default => (t.bg_control, t.border_control, t.text_primary),
        PillVariant::Subtle => (
            rgba_with_alpha(t.accent, if t.is_dark { 0.18 } else { 0.12 }),
            rgba_with_alpha(t.accent, 0.35),
            t.accent,
        ),
        PillVariant::Accent => (t.accent, t.accent, t.accent_text),
        PillVariant::Contrast => (t.bg_card, t.border_subtle, t.text_primary),
    };
    let id_el = id.into();
    div()
        .h(px(h))
        .px(px(px_pad))
        .rounded(px(999.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(5.0))
        .when(disabled, |d| d.opacity(0.48))
        .child(
            div()
                .text_size(px(fs))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .child(label.into()),
        )
        .when(with_remove && !disabled, |d| {
            d.when_some(on_remove, |d, rm| {
                d.child(
                    div()
                        .id(id_el)
                        .w(px(h - 6.0))
                        .h(px(h - 6.0))
                        .rounded(px(999.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgba_with_alpha(fg, 0.18)))
                        .child(fluent_icon("close", ic_sz, fg))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |ev, win, cx| {
                            cx.stop_propagation();
                            rm(ev, win, cx);
                        }),
                )
            })
        })
}

/// Wrapping row container for multiple [`fluent_pill`] chips (`Pill.Group`).
pub fn pill_group(gap_px: f32, children: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(gap_px))
        .children(children)
}

// ---------------------------------------------------------------------------
// 2. PillsInput
// ---------------------------------------------------------------------------

/// Configuration for [`pills_input`].
#[derive(Debug, Clone, Default)]
pub struct PillsInputConfig {
    pub label: Option<SharedString>,
    pub description: Option<SharedString>,
    pub error: Option<SharedString>,
    pub disabled: bool,
    pub is_open: bool,
    pub clearable: bool,
    pub has_value: bool,
    pub pill_gap_px: f32,
}

impl PillsInputConfig {
    pub fn new() -> Self {
        Self {
            pill_gap_px: 5.0,
            ..Self::default()
        }
    }
}

/// Fluent input shell hosting a [`pill_group`] alongside an inline bare text field (`PillsInput`).
#[allow(clippy::too_many_arguments)]
pub fn pills_input(
    t: FluentTheme,
    id_prefix: &'static str,
    cfg: &PillsInputConfig,
    pills: Vec<AnyElement>,
    inline_input: Option<AnyElement>,
    left_section: Option<AnyElement>,
    right_section: Option<AnyElement>,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let border_col = if cfg.error.is_some() {
        t.danger
    } else if cfg.is_open {
        t.accent
    } else {
        t.border_control
    };

    let mut shell = div()
        .w_full()
        .min_h(px(34.0))
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(border_col)
        .flex()
        .items_center()
        .gap(px(6.0))
        .when(cfg.disabled, |d| d.opacity(0.55))
        .when_some(left_section, |d, el| {
            d.child(div().flex_shrink_0().child(el))
        });

    let mut inner = div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(cfg.pill_gap_px.max(3.0)))
        .children(pills);

    if let Some(inp) = inline_input {
        inner = inner.child(div().flex_1().min_w(px(72.0)).child(inp));
    }

    shell = shell.child(inner);

    if cfg.clearable
        && cfg.has_value
        && !cfg.disabled
        && let Some(clear_cb) = on_clear
    {
        shell = shell.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-clear")))
                .w(px(20.0))
                .h(px(20.0))
                .rounded(px(4.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("close", 11.0, t.text_muted))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |ev, win, cx| {
                    cx.stop_propagation();
                    clear_cb(ev, win, cx);
                }),
        );
    }

    if let Some(right) = right_section {
        shell = shell.child(div().flex_shrink_0().child(right));
    }

    let mut wrap = div().w_full().flex().flex_col().gap(px(4.0));
    if let Some(lbl) = &cfg.label {
        wrap = wrap.child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_primary)
                .child(lbl.clone()),
        );
    }
    if let Some(desc) = &cfg.description {
        wrap = wrap.child(
            div()
                .text_size(px(11.0))
                .text_color(t.text_muted)
                .child(desc.clone()),
        );
    }
    wrap = wrap.child(shell);
    if let Some(err) = &cfg.error {
        wrap = wrap.child(
            div()
                .text_size(px(11.0))
                .text_color(t.danger)
                .child(err.clone()),
        );
    }
    wrap
}
