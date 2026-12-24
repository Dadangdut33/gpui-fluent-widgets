use crate::common::anim::FluentAnimationType;
use crate::common::color::{ColorTinter, rgba_with_alpha};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::common::tooltip::{ActionGuard, with_fluent_tooltip};
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Button visual variants supported across push buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Standard,
    Primary,
    Transparent,
    Outlined,
    Filled,
    Text,
    Glass,
    Lumina,
    Danger,
}

/// Core Fluent button primitive (`PushButton` / `PrimaryPushButton`).
pub fn fluent_btn(t: FluentTheme, primary: bool) -> Div {
    let variant = if primary {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Standard
    };
    styled_button(t, variant)
}

/// Variant-aware Fluent button container (`OutlinedPushButton`, `FilledPushButton`,
/// `TextPushButton`, `GlassPushButton`, `LuminaPushButton`, `TransparentPushButton`).
pub fn styled_button(t: FluentTheme, variant: ButtonVariant) -> Div {
    let base = div()
        .h(px(30.0))
        .px(px(12.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer();
    match variant {
        ButtonVariant::Primary => base
            .bg(t.accent)
            .text_color(t.accent_text)
            .hover(move |s| s.bg(t.accent_hover)),
        ButtonVariant::Standard => base
            .bg(t.bg_control)
            .border_1()
            .border_color(t.border_control)
            .text_color(t.text_primary)
            .hover(move |s| s.bg(t.bg_control_hover)),
        ButtonVariant::Transparent | ButtonVariant::Text => base
            .bg(rgba(0x00000000))
            .text_color(t.text_primary)
            .hover(move |s| s.bg(t.bg_control_hover)),
        ButtonVariant::Outlined => base
            .bg(rgba(0x00000000))
            .border_1()
            .border_color(t.accent)
            .text_color(t.accent)
            .hover(move |s| s.bg(rgba_with_alpha(t.accent, 0.12))),
        ButtonVariant::Filled => base
            .bg(rgba_with_alpha(t.accent, 0.16))
            .border_1()
            .border_color(rgba_with_alpha(t.accent, 0.35))
            .text_color(t.accent)
            .hover(move |s| s.bg(rgba_with_alpha(t.accent, 0.24))),
        ButtonVariant::Glass => base
            .bg(rgba_with_alpha(
                if t.is_dark {
                    rgb(0xffffff)
                } else {
                    rgb(0x000000)
                },
                if t.is_dark { 0.08 } else { 0.05 },
            ))
            .border_1()
            .border_color(rgba_with_alpha(t.text_primary, 0.18))
            .text_color(t.text_primary)
            .hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.14))),
        ButtonVariant::Lumina => base
            .bg(ColorTinter::tint(
                t.accent,
                if t.is_dark { 0.06 } else { 0.10 },
            ))
            .border_1()
            .border_color(ColorTinter::tint(t.accent, 0.38))
            .text_color(t.accent_text)
            .shadow_sm()
            .hover(move |s| s.bg(t.accent_hover)),
        ButtonVariant::Danger => base
            .bg(t.danger)
            .text_color(rgb(0xffffff))
            .hover(move |s| s.bg(ColorTinter::shade(t.danger, 0.12))),
    }
}

/// Compact `32x32` monochrome icon toolbar button (`ToolButton`).
pub fn toolbar_icon_btn(t: FluentTheme, icon_name: &str, active: bool) -> Div {
    div()
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(active, |d| {
            d.bg(t.accent)
                .child(fluent_icon(icon_name, 15.0, t.accent_text))
        })
        .when(!active, |d| {
            d.bg(t.bg_control)
                .border_1()
                .border_color(t.border_control)
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon(icon_name, 15.0, t.text_primary))
        })
}

/// Guarded `32x32` toolbar icon button: dims when disabled, ignores clicks, always displays tooltip.
pub fn guarded_icon_btn(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon_name: &str,
    active: bool,
    guard: ActionGuard,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let enabled = guard.enabled;
    let tip = guard.tooltip;
    let base = div()
        .id(id)
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center();
    let base = if !enabled {
        base.bg(t.bg_control)
            .border_1()
            .border_color(t.border_subtle)
            .opacity(0.45)
            .cursor_not_allowed()
            .child(fluent_icon(icon_name, 15.0, t.text_muted))
    } else if active {
        base.bg(t.accent)
            .cursor_pointer()
            .child(fluent_icon(icon_name, 15.0, t.accent_text))
            .on_click(on_click)
    } else {
        base.bg(t.bg_control)
            .border_1()
            .border_color(t.border_control)
            .cursor_pointer()
            .hover(move |s| s.bg(t.bg_control_hover))
            .child(fluent_icon(icon_name, 15.0, t.text_primary))
            .on_click(on_click)
    };
    with_fluent_tooltip(base, t, tip, !enabled)
}

/// Guarded text/icon button: dims visibly when preconditions fail, prevents clicks, shows tooltip.
pub fn guarded_btn(
    t: FluentTheme,
    id: impl Into<ElementId>,
    primary: bool,
    guard: ActionGuard,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let enabled = guard.enabled;
    let tip = guard.tooltip;
    let base = div()
        .id(id)
        .h(px(30.0))
        .px(px(12.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .text_xs()
        .font_weight(FontWeight::MEDIUM);
    let base = if !enabled {
        base.bg(t.bg_control)
            .border_1()
            .border_color(t.border_subtle)
            .text_color(t.text_muted)
            .opacity(0.50)
            .cursor_not_allowed()
    } else if primary {
        base.bg(t.accent)
            .text_color(t.accent_text)
            .cursor_pointer()
            .hover(move |s| s.bg(t.accent_hover))
            .on_click(on_click)
    } else {
        base.bg(t.bg_control)
            .border_1()
            .border_color(t.border_control)
            .text_color(t.text_primary)
            .cursor_pointer()
            .hover(move |s| s.bg(t.bg_control_hover))
            .on_click(on_click)
    };
    with_fluent_tooltip(base, t, tip, !enabled)
}

/// Convenience labeled push button (`PushButton` / `PrimaryPushButton`).
pub fn push_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    styled_button(t, variant)
        .id(id)
        .active(|s| s.opacity(0.84))
        .child(label.into())
        .on_click(on_click)
}

/// Toggle push button (`TogglePushButton` / `TransparentTogglePushButton`).
pub fn toggle_push_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    transparent: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let variant = if checked {
        ButtonVariant::Primary
    } else if transparent {
        ButtonVariant::Transparent
    } else {
        ButtonVariant::Standard
    };
    styled_button(t, variant)
        .id(id)
        .child(label.into())
        .on_click(on_click)
}

/// Toggle icon tool button (`ToggleToolButton` / `TransparentToggleToolButton`).
pub fn toggle_tool_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon_name: &str,
    checked: bool,
    transparent: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let fg = if checked {
        t.accent_text
    } else {
        t.text_primary
    };
    div()
        .id(id)
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(checked, |d| d.bg(t.accent))
        .when(!checked && !transparent, |d| {
            d.bg(t.bg_control)
                .border_1()
                .border_color(t.border_control)
                .hover(move |s| s.bg(t.bg_control_hover))
        })
        .when(!checked && transparent, |d| {
            d.hover(move |s| s.bg(t.bg_control_hover))
        })
        .child(fluent_icon(icon_name, 15.0, fg))
        .on_click(on_click)
}

/// Pill-shaped button (`PillPushButton` / `PillToolButton`).
pub fn pill_push_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    styled_button(
        t,
        if selected {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Standard
        },
    )
    .id(id)
    .h(px(28.0))
    .px(px(14.0))
    .rounded(px(999.0))
    .child(label.into())
    .on_click(on_click)
}

/// Hyperlink-styled action button (`HyperlinkButton`).
pub fn hyperlink_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(6.0))
        .py(px(3.0))
        .rounded(px(4.0))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.accent)
        .cursor_pointer()
        .hover(move |s| s.bg(rgba_with_alpha(t.accent, 0.10)))
        .child(label.into())
        .on_click(on_click)
}

/// Button with trailing dropdown chevron (`DropDownPushButton` / `PrimaryDropDownPushButton`).
pub fn dropdown_push_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let fg = if primary {
        t.accent_text
    } else {
        t.text_primary
    };
    fluent_btn(t, primary)
        .id(id)
        .child(label.into())
        .child(fluent_icon("chevron-down", 12.0, fg))
        .on_click(on_click)
}

/// Two-part split action button (`SplitPushButton` / `PrimarySplitPushButton`).
pub fn split_push_button(
    t: FluentTheme,
    id_main: impl Into<ElementId>,
    id_drop: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    on_main: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_drop: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let bg = if primary { t.accent } else { t.bg_control };
    let hover_bg = if primary {
        t.accent_hover
    } else {
        t.bg_control_hover
    };
    let fg = if primary {
        t.accent_text
    } else {
        t.text_primary
    };
    let border = if primary { t.accent } else { t.border_control };
    let div_col = if primary {
        rgba_with_alpha(t.accent_text, 0.25)
    } else {
        t.border_subtle
    };
    div()
        .flex()
        .items_center()
        .rounded(px(5.0))
        .overflow_hidden()
        .border_1()
        .border_color(border)
        .bg(bg)
        .child(
            div()
                .id(id_main)
                .h(px(28.0))
                .px(px(11.0))
                .flex()
                .items_center()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .child(label.into())
                .on_click(on_main),
        )
        .child(div().w(px(1.0)).h(px(18.0)).bg(div_col))
        .child(
            div()
                .id(id_drop)
                .h(px(28.0))
                .w(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .child(fluent_icon("chevron-down", 12.0, fg))
                .on_click(on_drop),
        )
}

/// Fluent radio button (`RadioButton`) with integrated `t.motion` selection dot animation.
pub fn radio_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    selected: bool,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let dot_id = SharedString::from(format!("rb-dot-{id:?}"));
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(8.0))
        .cursor_pointer()
        .on_click(on_click)
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(999.0))
                .border_1()
                .border_color(if selected { t.accent } else { t.border_control })
                .bg(if selected { t.accent } else { t.bg_input })
                .flex()
                .items_center()
                .justify_center()
                .when(selected, |d| {
                    d.child(
                        div()
                            .rounded(px(999.0))
                            .bg(t.accent_text)
                            .with_animation(
                                dot_id,
                                t.motion.animation(130.0, FluentAnimationType::FastInvoke),
                                |el, p| {
                                    let sz = 2.0 + 4.0 * p;
                                    el.w(px(sz)).h(px(sz)).opacity(p)
                                },
                            ),
                    )
                }),
        )
        .child(
            div()
                .text_xs()
                .text_color(t.text_primary)
                .child(label.into()),
        )
}

/// Action button with spring-animated inline execution progress fill driven by `t.motion`.
pub fn progress_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    fraction: f32,
    running: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let fill_id = SharedString::from(format!("pbtn-fill-{id:?}"));
    let frac = fraction.clamp(0.0, 1.0);
    div()
        .id(id)
        .relative()
        .h(px(30.0))
        .min_w(px(116.0))
        .px(px(14.0))
        .rounded(px(5.0))
        .overflow_hidden()
        .bg(t.bg_control)
        .border_1()
        .border_color(if running { t.accent } else { t.border_control })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .active(|s| s.opacity(0.86))
        .on_click(on_click)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .bottom_0()
                .bg(rgba_with_alpha(t.accent, if running { 0.35 } else { 0.22 }))
                .with_spring(fill_id, t.motion.spring(frac), |d, v| {
                    d.w(relative(v.clamp(0.0, 1.0)))
                }),
        )
        .child(
            div()
                .relative()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(t.text_primary)
                .child(label.into()),
        )
}

/// Icon-only button with trailing dropdown chevron (`DropDownToolButton` / `PrimaryDropDownToolButton`).
pub fn dropdown_tool_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon_name: &str,
    primary: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let fg = if primary {
        t.accent_text
    } else {
        t.text_primary
    };
    fluent_btn(t, primary)
        .id(id)
        .h(px(30.0))
        .px(px(9.0))
        .child(fluent_icon(icon_name, 14.0, fg))
        .child(fluent_icon("chevron-down", 11.0, fg))
        .on_click(on_click)
}

/// Icon-only split button (`SplitToolButton` / `PrimarySplitToolButton`).
pub fn split_tool_button(
    t: FluentTheme,
    id_main: impl Into<ElementId>,
    id_drop: impl Into<ElementId>,
    icon_name: &str,
    primary: bool,
    on_main: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_drop: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let bg = if primary { t.accent } else { t.bg_control };
    let hover_bg = if primary {
        t.accent_hover
    } else {
        t.bg_control_hover
    };
    let fg = if primary {
        t.accent_text
    } else {
        t.text_primary
    };
    let border = if primary { t.accent } else { t.border_control };
    let div_col = if primary {
        rgba_with_alpha(t.accent_text, 0.25)
    } else {
        t.border_subtle
    };
    div()
        .flex()
        .items_center()
        .rounded(px(5.0))
        .overflow_hidden()
        .border_1()
        .border_color(border)
        .bg(bg)
        .child(
            div()
                .id(id_main)
                .h(px(28.0))
                .w(px(32.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .child(fluent_icon(icon_name, 14.0, fg))
                .on_click(on_main),
        )
        .child(div().w(px(1.0)).h(px(18.0)).bg(div_col))
        .child(
            div()
                .id(id_drop)
                .h(px(28.0))
                .w(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .child(fluent_icon("chevron-down", 11.0, fg))
                .on_click(on_drop),
        )
}

/// Pill-shaped icon toggle button (`PillToolButton`).
pub fn pill_tool_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon_name: &str,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let fg = if selected {
        t.accent_text
    } else {
        t.text_primary
    };
    styled_button(
        t,
        if selected {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Standard
        },
    )
    .id(id)
    .h(px(28.0))
    .px(px(12.0))
    .rounded(px(999.0))
    .child(fluent_icon(icon_name, 14.0, fg))
    .on_click(on_click)
}

/// Circular rounded push button with icon + label.
pub fn round_push_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon_name: Option<&'static str>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let fg = match variant {
        ButtonVariant::Primary | ButtonVariant::Lumina => t.accent_text,
        ButtonVariant::Danger => rgb(0xffffff),
        ButtonVariant::Outlined | ButtonVariant::Filled => t.accent,
        _ => t.text_primary,
    };
    styled_button(t, variant)
        .id(id)
        .h(px(32.0))
        .px(px(16.0))
        .rounded(px(999.0))
        .when_some(icon_name, |d, ic| d.child(fluent_icon(ic, 14.0, fg)))
        .child(label.into())
        .on_click(on_click)
}

/// Circular icon-only action button.
pub fn round_tool_button(
    t: FluentTheme,
    id: impl Into<ElementId>,
    icon_name: &str,
    variant: ButtonVariant,
    size_px: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let fg = match variant {
        ButtonVariant::Primary | ButtonVariant::Lumina => t.accent_text,
        ButtonVariant::Danger => rgb(0xffffff),
        ButtonVariant::Outlined | ButtonVariant::Filled => t.accent,
        _ => t.text_primary,
    };
    styled_button(t, variant)
        .id(id)
        .w(px(size_px))
        .h(px(size_px))
        .px(px(0.0))
        .rounded(px(999.0))
        .child(fluent_icon(
            icon_name,
            (size_px * 0.44).clamp(12.0, 20.0),
            fg,
        ))
        .on_click(on_click)
}

/// Interactive chip pill with optional leading icon and dismiss button.
pub fn chip(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    icon: Option<&'static str>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let fg = if selected { t.accent } else { t.text_primary };
    div()
        .id(id)
        .h(px(26.0))
        .px(px(10.0))
        .rounded(px(999.0))
        .bg(if selected {
            rgba_with_alpha(t.accent, 0.16)
        } else {
            t.bg_control
        })
        .border_1()
        .border_color(if selected { t.accent } else { t.border_control })
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_size(px(11.5))
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(fg)
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .when_some(icon, |d, ic| d.child(fluent_icon(ic, 12.0, fg)))
        .child(label.into())
        .on_click(on_click)
}

/// Compact dismissible or static metadata tag.
pub fn tag(
    t: FluentTheme,
    id_close: impl Into<ElementId>,
    label: impl Into<SharedString>,
    tint: Rgba,
    on_close: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    div()
        .h(px(22.0))
        .px(px(8.0))
        .rounded(px(4.0))
        .bg(rgba_with_alpha(tint, 0.15))
        .border_1()
        .border_color(rgba_with_alpha(tint, 0.35))
        .flex()
        .items_center()
        .gap(px(4.0))
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tint)
        .child(label.into())
        .when_some(on_close, |d, cb| {
            d.child(
                div()
                    .id(id_close)
                    .w(px(14.0))
                    .h(px(14.0))
                    .rounded(px(3.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgba_with_alpha(t.text_primary, 0.12)))
                    .child(fluent_icon("close", 10.0, tint))
                    .on_click(move |ev, w, cx| cb(ev, w, cx)),
            )
        })
}
