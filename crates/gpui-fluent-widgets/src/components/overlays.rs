//! Overlay components styled with Windows 11 Fluent Design:
//! - [`loading_overlay`] / [`loading_overlay_host`] (`LoadingOverlay`)
//! - [`fluent_popover_surface`] / [`fluent_popover_inline`] (`Popover`)
//! - [`fluent_tooltip_card`] / [`with_rich_tooltip`] / [`fluent_tooltip_host`] (`Tooltip`)

use crate::common::anim::fluent_fade_in;
use crate::common::color::rgba_with_alpha;
use crate::common::font::interface_font;
use crate::common::theme::FluentTheme;
use crate::common::tooltip::ToolTipPosition;
use crate::components::popover::{PopoverPlacement, PopupAnchorRegistry, anchored_popover};
use crate::components::status::indeterminate_progress_ring_animated;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::time::Duration;

// ---------------------------------------------------------------------------
// 1. LoadingOverlay
// ---------------------------------------------------------------------------

/// Animated loader style rendered inside [`loading_overlay`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoaderVariant {
    #[default]
    Ring,
    Dots,
    Bars,
}

/// Configuration for [`loading_overlay`] and [`loading_overlay_host`].
#[derive(Debug, Clone)]
pub struct LoadingOverlayConfig {
    pub visible: bool,
    pub loader_variant: LoaderVariant,
    pub loader_size_px: f32,
    pub overlay_opacity: f32,
    pub radius_px: f32,
    pub label: Option<SharedString>,
    pub tint: Option<Rgba>,
}

impl Default for LoadingOverlayConfig {
    fn default() -> Self {
        Self {
            visible: false,
            loader_variant: LoaderVariant::Ring,
            loader_size_px: 34.0,
            overlay_opacity: 0.68,
            radius_px: 8.0,
            label: None,
            tint: None,
        }
    }
}

/// Standalone animated Fluent loader (`Ring`, `Dots`, or `Bars`).
pub fn fluent_loader(
    t: FluentTheme,
    id: impl Into<ElementId>,
    variant: LoaderVariant,
    size_px: f32,
) -> Div {
    let sz = size_px.clamp(16.0, 96.0);
    let accent = t.accent;
    match variant {
        LoaderVariant::Ring => {
            indeterminate_progress_ring_animated(t, id, true, sz, (sz * 0.12).clamp(2.5, 6.0))
        }
        LoaderVariant::Dots => {
            let dot_sz = (sz * 0.24).clamp(5.0, 14.0);
            div()
                .h(px(sz))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px((dot_sz * 0.7).max(4.0)))
                        .with_animation(
                            id,
                            Animation::new(Duration::from_millis(1050)).repeat(),
                            move |d, phase| {
                                let mut row = d;
                                for i in 0..3 {
                                    let wave = ((phase * std::f32::consts::TAU - i as f32 * 0.95)
                                        .sin()
                                        + 1.0)
                                        * 0.5;
                                    let s = dot_sz * (0.72 + 0.42 * wave);
                                    let alpha = 0.35 + 0.65 * wave;
                                    row = row.child(
                                        div()
                                            .w(px(s))
                                            .h(px(s))
                                            .rounded(px(999.0))
                                            .bg(rgba_with_alpha(accent, alpha)),
                                    );
                                }
                                row
                            },
                        ),
                )
        }
        LoaderVariant::Bars => {
            let bar_w = (sz * 0.16).clamp(3.5, 9.0);
            div()
                .h(px(sz))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .h(px(sz))
                        .flex()
                        .items_center()
                        .gap(px((bar_w * 0.7).max(3.0)))
                        .with_animation(
                            id,
                            Animation::new(Duration::from_millis(950)).repeat(),
                            move |d, phase| {
                                let mut row = d;
                                for i in 0..4 {
                                    let wave = ((phase * std::f32::consts::TAU - i as f32 * 0.8)
                                        .sin()
                                        + 1.0)
                                        * 0.5;
                                    let h = sz * (0.34 + 0.62 * wave);
                                    row = row.child(
                                        div()
                                            .w(px(bar_w))
                                            .h(px(h))
                                            .rounded(px(2.0))
                                            .bg(rgba_with_alpha(accent, 0.5 + 0.5 * wave)),
                                    );
                                }
                                row
                            },
                        ),
                )
        }
    }
}

/// Absolute blocking loading overlay (`LoadingOverlay`) that occludes pointer events over its
/// parent `relative` container while `cfg.visible` is `true`.
pub fn loading_overlay(t: FluentTheme, id: &'static str, cfg: &LoadingOverlayConfig) -> Div {
    if !cfg.visible {
        return div();
    }
    let base = cfg.tint.unwrap_or(if t.is_dark {
        rgb(0x141418)
    } else {
        rgb(0xf6f7fb)
    });
    let backdrop = rgba_with_alpha(base, cfg.overlay_opacity.clamp(0.1, 0.96));

    let inner = div()
        .size_full()
        .rounded(px(cfg.radius_px))
        .bg(backdrop)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.0))
        .child(fluent_loader(
            t,
            SharedString::from(format!("{id}-loader")),
            cfg.loader_variant,
            cfg.loader_size_px,
        ))
        .when_some(cfg.label.clone(), |d, text| {
            d.child(
                div()
                    .px(px(10.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(rgba_with_alpha(t.bg_popup, 0.88))
                    .border_1()
                    .border_color(t.border_subtle)
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text_primary)
                    .child(text),
            )
        });

    div().absolute().inset_0().occlude().child(
        div()
            .id(SharedString::from(format!("{id}-backdrop")))
            .size_full()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .child(fluent_fade_in(
                t.motion,
                SharedString::from(format!("{id}-fade")),
                140.0,
                inner,
            )),
    )
}

/// Convenience container wrapping `target` with a [`loading_overlay`] when `cfg.visible` is true.
pub fn loading_overlay_host(
    t: FluentTheme,
    id: &'static str,
    cfg: &LoadingOverlayConfig,
    target: impl IntoElement,
) -> Div {
    div()
        .relative()
        .w_full()
        .child(target)
        .when(cfg.visible, |d| d.child(loading_overlay(t, id, cfg)))
}

// ---------------------------------------------------------------------------
// 2. Popover
// ---------------------------------------------------------------------------

/// Width strategy for floating popovers and combobox dropdowns.
///
/// - [`Self::Target`] — follows the trigger element's painted width
/// - [`Self::Auto`] — sizes naturally to the dropdown's content width
/// - [`Self::Px`] — uses an explicit custom width in logical pixels
/// - [`Self::MatchAnchor`] — matches the painted width of another component registered with
///   [`crate::components::popover::popover_anchor`]
#[derive(Debug, Clone, PartialEq)]
pub enum PopoverWidth {
    Auto,
    Target,
    Px(f32),
    MatchAnchor { key: SharedString, fallback_px: f32 },
}

impl PopoverWidth {
    /// Matches the painted width of another component registered in [`PopupAnchorRegistry`] under `key`.
    pub fn match_anchor(key: impl Into<SharedString>, fallback_px: f32) -> Self {
        Self::MatchAnchor {
            key: key.into(),
            fallback_px,
        }
    }

    /// Resolves `(width_px, fit_content_width)` for [`crate::components::popover::PopupWindowOptions`].
    pub fn resolve(
        &self,
        anchors: &PopupAnchorRegistry,
        trigger_key: &str,
        default_px: f32,
    ) -> (f32, bool) {
        match self {
            Self::Target => {
                let w = anchors
                    .get(trigger_key)
                    .map(|b| f32::from(b.size.width).max(140.0))
                    .unwrap_or(default_px);
                (w, false)
            }
            Self::Auto => (default_px.max(180.0), true),
            Self::Px(w) => (w.max(120.0), false),
            Self::MatchAnchor { key, fallback_px } => {
                let w = anchors
                    .get(key.as_ref())
                    .map(|b| f32::from(b.size.width).max(120.0))
                    .unwrap_or(*fallback_px);
                (w, false)
            }
        }
    }
}

impl Default for PopoverWidth {
    fn default() -> Self {
        Self::Px(260.0)
    }
}

/// Configuration for Fluent `Popover`.
#[derive(Debug, Clone)]
pub struct PopoverConfig {
    pub placement: PopoverPlacement,
    pub width: PopoverWidth,
    pub offset_px: f32,
    pub with_arrow: bool,
    pub follow_window: bool,
    pub radius_px: f32,
    pub padding_px: f32,
    pub title: Option<SharedString>,
}

impl Default for PopoverConfig {
    fn default() -> Self {
        Self {
            placement: PopoverPlacement::BottomStart,
            width: PopoverWidth::Px(270.0),
            offset_px: 6.0,
            with_arrow: true,
            follow_window: false,
            radius_px: 8.0,
            padding_px: 12.0,
            title: None,
        }
    }
}

/// Renders the styled popover card surface suitable for floating popup windows
/// (`PopupWindowManager`) or inline [`fluent_popover_inline`].
pub fn fluent_popover_surface(
    t: FluentTheme,
    cfg: &PopoverConfig,
    content: impl IntoElement,
) -> Div {
    let mut card = div()
        .rounded(px(cfg.radius_px))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .overflow_hidden()
        .flex()
        .flex_col();

    card = match &cfg.width {
        PopoverWidth::Auto => card.min_w(px(160.0)),
        PopoverWidth::Target | PopoverWidth::MatchAnchor { .. } => card.w_full(),
        PopoverWidth::Px(w) => card.w(px(w.max(120.0))),
    };

    if cfg.with_arrow {
        card = card.child(
            div()
                .w_full()
                .h(px(3.0))
                .bg(rgba_with_alpha(t.accent, 0.72)),
        );
    }

    if let Some(title) = &cfg.title {
        card = card.child(
            div()
                .px(px(cfg.padding_px))
                .py(px(8.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child(title.clone()),
        );
    }

    card.child(div().p(px(cfg.padding_px)).child(content))
}

/// Anchored in-window fallback for `Popover` when a floating popup window is not used.
pub fn fluent_popover_inline(
    t: FluentTheme,
    trigger: impl IntoElement,
    open: bool,
    cfg: &PopoverConfig,
    content: impl IntoElement,
) -> Div {
    anchored_popover(
        trigger,
        open,
        cfg.placement,
        cfg.offset_px,
        fluent_popover_surface(t, cfg, content),
    )
}

// ---------------------------------------------------------------------------
// 3. Rich Tooltip
// ---------------------------------------------------------------------------

/// Color variant for [`TooltipConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipVariant {
    #[default]
    Default,
    Accent,
    Dark,
    Success,
    Warning,
    Danger,
}

/// Configuration for Fluent rich tooltips (`TooltipConfig`).
#[derive(Debug, Clone)]
pub struct TooltipConfig {
    pub label: SharedString,
    pub shortcut: Option<SharedString>,
    pub position: ToolTipPosition,
    pub variant: TooltipVariant,
    pub with_arrow: bool,
    pub multiline: bool,
    pub max_width_px: f32,
    pub disabled: bool,
    /// `Some(true)` forces the tooltip open inline (useful for previews & walkthroughs).
    /// `None` uses standard hover-triggered tooltip behavior.
    pub opened: Option<bool>,
    /// When `false` (default), hover tooltips anchor directly to the target component at
    /// [`Self::position`]. When `true`, hover tooltips follow the mouse cursor instead.
    pub follow_cursor: bool,
}

impl Default for TooltipConfig {
    fn default() -> Self {
        Self {
            label: "Tooltip label".into(),
            shortcut: None,
            position: ToolTipPosition::Top,
            variant: TooltipVariant::Default,
            with_arrow: true,
            multiline: false,
            max_width_px: 260.0,
            disabled: false,
            opened: None,
            follow_cursor: false,
        }
    }
}

impl TooltipConfig {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn shortcut(mut self, sc: impl Into<SharedString>) -> Self {
        self.shortcut = Some(sc.into());
        self
    }

    pub fn position(mut self, pos: ToolTipPosition) -> Self {
        self.position = pos;
        self
    }

    pub fn variant(mut self, variant: TooltipVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn with_arrow(mut self, arrow: bool) -> Self {
        self.with_arrow = arrow;
        self
    }

    pub fn multiline(mut self, multiline: bool, max_width_px: f32) -> Self {
        self.multiline = multiline;
        self.max_width_px = max_width_px;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn opened(mut self, opened: Option<bool>) -> Self {
        self.opened = opened;
        self
    }

    pub fn follow_cursor(mut self, follow: bool) -> Self {
        self.follow_cursor = follow;
        self
    }
}

fn tooltip_colors(t: FluentTheme, variant: TooltipVariant) -> (Rgba, Rgba, Rgba) {
    match variant {
        TooltipVariant::Default => (t.bg_popup, t.border_control, t.text_primary),
        TooltipVariant::Accent => (t.accent, t.accent, t.accent_text),
        TooltipVariant::Dark => (rgb(0x18181b), rgb(0x3f3f46), rgb(0xf4f4f5)),
        TooltipVariant::Success => (t.success, t.success, rgb(0xffffff)),
        TooltipVariant::Warning => (t.warning, t.warning, rgb(0x111111)),
        TooltipVariant::Danger => (t.danger, t.danger, rgb(0xffffff)),
    }
}

/// Renders the visual tooltip bubble with optional directional arrow and keyboard shortcut badge.
pub fn fluent_tooltip_card(t: FluentTheme, cfg: &TooltipConfig) -> Div {
    let (bg, border, fg) = tooltip_colors(t, cfg.variant);
    let mut bubble = div()
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(6.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .shadow_md()
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_xs()
        .text_color(fg)
        .when(cfg.multiline, |d| d.max_w(px(cfg.max_width_px.max(100.0))))
        .when(!cfg.multiline, |d| d.whitespace_nowrap())
        .child(div().child(cfg.label.clone()));

    if let Some(sc) = &cfg.shortcut {
        bubble = bubble.child(
            div()
                .px(px(5.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .bg(rgba_with_alpha(fg, 0.16))
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(sc.clone()),
        );
    }

    if !cfg.with_arrow {
        return bubble;
    }

    let arrow_triangle = |pos: ToolTipPosition| -> AnyElement {
        let (w, h) = match pos {
            ToolTipPosition::Left | ToolTipPosition::Right => (6.0, 10.0),
            _ => (10.0, 6.0),
        };
        canvas(
            move |_, _, _| {},
            move |bounds, _, window, _| {
                let bx = f32::from(bounds.origin.x);
                let by = f32::from(bounds.origin.y);
                let bw = f32::from(bounds.size.width);
                let bh = f32::from(bounds.size.height);
                let (p0, p1, p2) = match pos {
                    // Tooltip above target -> arrow points down
                    ToolTipPosition::Top | ToolTipPosition::TopLeft | ToolTipPosition::TopRight => {
                        (
                            point(px(bx), px(by)),
                            point(px(bx + bw), px(by)),
                            point(px(bx + bw * 0.5), px(by + bh)),
                        )
                    }
                    // Tooltip below target -> arrow points up
                    ToolTipPosition::Bottom
                    | ToolTipPosition::BottomLeft
                    | ToolTipPosition::BottomRight => (
                        point(px(bx + bw * 0.5), px(by)),
                        point(px(bx + bw), px(by + bh)),
                        point(px(bx), px(by + bh)),
                    ),
                    // Tooltip left of target -> arrow points right
                    ToolTipPosition::Left => (
                        point(px(bx), px(by)),
                        point(px(bx + bw), px(by + bh * 0.5)),
                        point(px(bx), px(by + bh)),
                    ),
                    // Tooltip right of target -> arrow points left
                    ToolTipPosition::Right => (
                        point(px(bx + bw), px(by)),
                        point(px(bx + bw), px(by + bh)),
                        point(px(bx), px(by + bh * 0.5)),
                    ),
                };
                let mut builder = PathBuilder::fill();
                builder.move_to(p0);
                builder.line_to(p1);
                builder.line_to(p2);
                builder.close();
                if let Ok(path) = builder.build() {
                    window.paint_path(path, bg);
                }
            },
        )
        .w(px(w))
        .h(px(h))
        .flex_shrink_0()
        .into_any_element()
    };

    match cfg.position {
        ToolTipPosition::Top | ToolTipPosition::TopLeft | ToolTipPosition::TopRight => div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .child(bubble)
            .child(arrow_triangle(cfg.position)),
        ToolTipPosition::Bottom | ToolTipPosition::BottomLeft | ToolTipPosition::BottomRight => {
            div()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .items_center()
                .child(arrow_triangle(cfg.position))
                .child(bubble)
        }
        ToolTipPosition::Left => div()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .child(bubble)
            .child(arrow_triangle(cfg.position)),
        ToolTipPosition::Right => div()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .child(arrow_triangle(cfg.position))
            .child(bubble),
    }
}

/// GPUI View wrapper allowing [`fluent_tooltip_card`] to be attached directly via `.tooltip(...)`.
pub struct RichFluentTooltip {
    theme: FluentTheme,
    config: TooltipConfig,
}

impl RichFluentTooltip {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(theme: FluentTheme, config: TooltipConfig, cx: &mut App) -> AnyView {
        cx.new(|_| Self { theme, config }).into()
    }
}

impl Render for RichFluentTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .font_family(interface_font(cx))
            .child(fluent_tooltip_card(self.theme, &self.config))
    }
}

/// Attaches a rich [`TooltipConfig`] to any stateful interactive element.
pub fn with_rich_tooltip<E: StatefulInteractiveElement>(
    el: E,
    t: FluentTheme,
    cfg: TooltipConfig,
) -> E {
    if cfg.disabled || cfg.label.is_empty() {
        return el;
    }
    el.tooltip(move |_win, cx| RichFluentTooltip::new(t, cfg.clone(), cx))
}

/// Stateful hover/controlled tooltip host element returned by [`fluent_tooltip_host`].
///
/// By default (`follow_cursor: false`), hovering over the target renders the tooltip anchored
/// directly to the component at `cfg.position` (`Top`, `Bottom`, `Left`, `Right`, corners).
/// Set `cfg.follow_cursor = true` to track the mouse pointer instead.
#[derive(IntoElement)]
pub struct FluentTooltipHost {
    theme: FluentTheme,
    id: ElementId,
    cfg: TooltipConfig,
    target: AnyElement,
}

impl RenderOnce for FluentTooltipHost {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = self.theme;
        let cfg = self.cfg;
        let id = self.id;
        let active_enabled = !cfg.disabled && !cfg.label.is_empty();

        // Cursor-following hover mode via GPUI's native tooltip manager
        if active_enabled && cfg.follow_cursor && cfg.opened.is_none() {
            let trigger = with_rich_tooltip(div().id(id).child(self.target), t, cfg);
            return div().relative().child(trigger);
        }

        // Component-anchored mode (hover-triggered when `opened: None`, or controlled when `Some(bool)`)
        let hover_key = ElementId::Name(SharedString::from(format!("fluent-tip-hov-{id:?}")));
        let hover_state: Entity<bool> = window.use_keyed_state(hover_key, cx, |_, _| false);
        let is_hovered = *hover_state.read(cx);

        let show_anchored = active_enabled && cfg.opened.unwrap_or(is_hovered);

        let mut trigger = div().id(id.clone()).child(self.target);
        if active_enabled && cfg.opened.is_none() {
            let hs = hover_state.clone();
            trigger = trigger.on_hover(move |&hovered, _win, cx| {
                hs.update(cx, |s, cx| {
                    if *s != hovered {
                        *s = hovered;
                        cx.notify();
                    }
                });
            });
        }

        if !show_anchored {
            return div().relative().child(trigger);
        }

        let tip = fluent_fade_in(
            t.motion,
            SharedString::from(format!("fluent-tip-enter-{id:?}")),
            95.0,
            fluent_tooltip_card(t, &cfg),
        );

        let floating = match cfg.position {
            ToolTipPosition::Top => div()
                .absolute()
                .bottom(relative(1.0))
                .left_0()
                .right_0()
                .mb(px(6.0))
                .flex()
                .justify_center()
                .child(tip),
            ToolTipPosition::TopLeft => div()
                .absolute()
                .bottom(relative(1.0))
                .left_0()
                .mb(px(6.0))
                .child(tip),
            ToolTipPosition::TopRight => div()
                .absolute()
                .bottom(relative(1.0))
                .right_0()
                .mb(px(6.0))
                .child(tip),
            ToolTipPosition::Bottom => div()
                .absolute()
                .top(relative(1.0))
                .left_0()
                .right_0()
                .mt(px(6.0))
                .flex()
                .justify_center()
                .child(tip),
            ToolTipPosition::BottomLeft => div()
                .absolute()
                .top(relative(1.0))
                .left_0()
                .mt(px(6.0))
                .child(tip),
            ToolTipPosition::BottomRight => div()
                .absolute()
                .top(relative(1.0))
                .right_0()
                .mt(px(6.0))
                .child(tip),
            ToolTipPosition::Left => div()
                .absolute()
                .right(relative(1.0))
                .top_0()
                .bottom_0()
                .mr(px(6.0))
                .flex()
                .items_center()
                .child(tip),
            ToolTipPosition::Right => div()
                .absolute()
                .left(relative(1.0))
                .top_0()
                .bottom_0()
                .ml(px(6.0))
                .flex()
                .items_center()
                .child(tip),
        };

        div()
            .relative()
            .child(trigger)
            .child(deferred(floating).with_priority(60))
    }
}

/// Wraps any target element with rich tooltip support.
///
/// By default (`cfg.opened == None`, `cfg.follow_cursor == false`), hovering the target anchors
/// the tooltip directly to the component at `cfg.position`. Set `cfg.follow_cursor = true` to
/// follow the mouse pointer, or `cfg.opened = Some(bool)` for programmatic controlled display.
pub fn fluent_tooltip_host(
    t: FluentTheme,
    id: impl Into<ElementId>,
    cfg: &TooltipConfig,
    target: impl IntoElement,
) -> FluentTooltipHost {
    FluentTooltipHost {
        theme: t,
        id: id.into(),
        cfg: cfg.clone(),
        target: target.into_any_element(),
    }
}
