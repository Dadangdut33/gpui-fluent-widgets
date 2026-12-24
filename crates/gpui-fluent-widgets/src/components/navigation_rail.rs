use super::navigation::{NavigationDisplayMode, navigation_user_card};
use super::overlays::{TooltipConfig, fluent_tooltip_host};
use super::popover::{PopupAnchorRegistry, popover_anchor};
use super::scrollbar::{fluent_v_scrollbar, handle_fluent_scroll_event};
use crate::common::anim::FluentAnimationType;
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::common::tooltip::ToolTipPosition;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Slot group inside a `NavigationPanel` (`NavigationItemPosition`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavigationItemPosition {
    #[default]
    Top,
    Scroll,
    Bottom,
}

/// Entry descriptor for `NavigationPanel` / `NavigationInterface`.
#[derive(Debug, Clone)]
pub struct NavigationItem {
    pub route_key: String,
    pub label: String,
    pub icon: &'static str,
    pub position: NavigationItemPosition,
    pub badge: Option<String>,
    pub children: Vec<NavigationItem>,
}

impl NavigationItem {
    pub fn new(route_key: impl Into<String>, label: impl Into<String>, icon: &'static str) -> Self {
        Self {
            route_key: route_key.into(),
            label: label.into(),
            icon,
            position: NavigationItemPosition::Scroll,
            badge: None,
            children: Vec::new(),
        }
    }

    pub fn position(mut self, pos: NavigationItemPosition) -> Self {
        self.position = pos;
        self
    }

    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn children(mut self, children: Vec<NavigationItem>) -> Self {
        self.children = children;
        self
    }
}

/// Section header inside an expanded `NavigationPanel` (`NavigationItemHeader`).
pub fn navigation_item_header(t: FluentTheme, text: impl Into<SharedString>) -> Div {
    div()
        .px(px(12.0))
        .pt(px(10.0))
        .pb(px(3.0))
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text_muted)
        .child(text.into())
}

/// Horizontal divider inside a `NavigationPanel` (`NavigationSeparator`).
pub fn navigation_separator(t: FluentTheme) -> Div {
    div()
        .mx(px(10.0))
        .my(px(4.0))
        .h(px(1.0))
        .bg(t.border_subtle)
}

/// Configuration options for [`navigation_panel_with_options`].
#[derive(Clone)]
pub struct NavigationPanelOptions {
    /// Draws a subtle right-hand border divider (omit for frameless inset windows).
    pub show_right_border: bool,
    /// Makes the middle navigation section vertically scrollable when items overflow (default `true`).
    pub scrollable: bool,
    /// Optional per-sidebar smooth-scrolling override (`None` inherits `t.scroll.smooth`).
    pub smooth_scroll: Option<bool>,
    /// Optional `ScrollHandle` for visible Fluent scrollbar + smooth scroll tracking.
    pub scroll_handle: Option<ScrollHandle>,
    /// Optional popup anchor registry recording bounds for collapsed parent groups so clicking a
    /// group icon in compact mode can open [`navigation_submenu_popup`] directly beside it.
    pub anchors: Option<PopupAnchorRegistry>,
}

impl Default for NavigationPanelOptions {
    fn default() -> Self {
        Self {
            show_right_border: true,
            scrollable: true,
            smooth_scroll: None,
            scroll_handle: None,
            anchors: None,
        }
    }
}

impl NavigationPanelOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn frameless(mut self) -> Self {
        self.show_right_border = false;
        self
    }

    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    pub fn smooth_scroll(mut self, smooth: Option<bool>) -> Self {
        self.smooth_scroll = smooth;
        self
    }

    pub fn scroll_handle(mut self, handle: ScrollHandle) -> Self {
        self.scroll_handle = Some(handle);
        self
    }

    pub fn anchors(mut self, anchors: PopupAnchorRegistry) -> Self {
        self.anchors = Some(anchors);
        self
    }
}

/// Returns `true` if `item` or any nested descendant matches `route`.
pub fn navigation_item_contains_route(item: &NavigationItem, route: &str) -> bool {
    if item.route_key == route {
        return true;
    }
    item.children
        .iter()
        .any(|c| navigation_item_contains_route(c, route))
}

/// Floating submenu popup for navigating a parent group's child routes while the sidebar is
/// collapsed (`NavigationDisplayMode::Compact` or `Minimal`).
pub fn navigation_submenu_popup(
    t: FluentTheme,
    id_prefix: &'static str,
    group: &NavigationItem,
    active_route: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut list = div()
        .id(SharedString::from(format!("{id_prefix}-sub-scroll")))
        .max_h(px(360.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(2.0));

    for (idx, child) in group.children.iter().enumerate() {
        let active = child.route_key == active_route;
        let key = child.route_key.clone();
        let cb_c = Rc::clone(&cb);
        list = list.child(
            div()
                .id(SharedString::from(format!(
                    "{id_prefix}-sub-{idx}-{}",
                    child.route_key
                )))
                .relative()
                .h(px(32.0))
                .px(px(10.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(rgba_with_alpha(t.accent, if t.is_dark { 0.16 } else { 0.11 }))
                        .child(
                            div()
                                .absolute()
                                .left(px(2.0))
                                .top(px(7.0))
                                .bottom(px(7.0))
                                .w(px(3.0))
                                .rounded(px(2.0))
                                .bg(t.accent),
                        )
                })
                .when(!active, |d| d.hover(move |s| s.bg(t.bg_control_hover)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .min_w(px(0.0))
                        .child(fluent_icon(
                            child.icon,
                            13.0,
                            if active { t.accent } else { t.text_secondary },
                        ))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(if active {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if active {
                                    t.text_primary
                                } else {
                                    t.text_secondary
                                })
                                .truncate()
                                .child(child.label.clone()),
                        ),
                )
                .when_some(child.badge.clone(), |d, b| {
                    d.child(
                        div()
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(999.0))
                            .bg(rgba_with_alpha(t.accent, 0.18))
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.accent)
                            .child(b),
                    )
                })
                .on_click(move |_, win, cx| {
                    cx.stop_propagation();
                    cb_c(&key, win, cx);
                }),
        );
    }

    div()
        .w(px(224.0))
        .p(px(6.0))
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .px(px(8.0))
                .py(px(5.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .gap(px(7.0))
                .child(fluent_icon(group.icon, 13.0, t.accent))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .truncate()
                        .child(group.label.clone()),
                ),
        )
        .child(list)
}

/// Full side navigation rail / expandable panel (`NavigationPanel` / `NavigationInterface`).
#[allow(clippy::too_many_arguments)]
pub fn navigation_panel(
    t: FluentTheme,
    id_prefix: &'static str,
    mode: NavigationDisplayMode,
    items: &[NavigationItem],
    active_route: &str,
    expanded_groups: &[String],
    user: Option<(&str, &str)>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_toggle_group: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_toggle_mode: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    navigation_panel_with_options(
        t,
        id_prefix,
        mode,
        items,
        active_route,
        expanded_groups,
        user,
        NavigationPanelOptions::default(),
        on_select,
        on_toggle_group,
        on_toggle_mode,
    )
}

/// Seamless side navigation rail for use inside [`crate::components::window::fluent_frameless_window`],
/// omitting its own right border so it blends cleanly with the inset rounded canvas seam.
#[allow(clippy::too_many_arguments)]
pub fn navigation_panel_frameless(
    t: FluentTheme,
    id_prefix: &'static str,
    mode: NavigationDisplayMode,
    items: &[NavigationItem],
    active_route: &str,
    expanded_groups: &[String],
    user: Option<(&str, &str)>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_toggle_group: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_toggle_mode: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    navigation_panel_with_options(
        t,
        id_prefix,
        mode,
        items,
        active_route,
        expanded_groups,
        user,
        NavigationPanelOptions::new().frameless(),
        on_select,
        on_toggle_group,
        on_toggle_mode,
    )
}

/// Full-featured side navigation panel with configurable scrollability, smooth-scroll override,
/// visible scrollbar handle, and collapsed-mode submenu popup anchors.
#[allow(clippy::too_many_arguments)]
pub fn navigation_panel_with_options(
    t: FluentTheme,
    id_prefix: &'static str,
    mode: NavigationDisplayMode,
    items: &[NavigationItem],
    active_route: &str,
    expanded_groups: &[String],
    user: Option<(&str, &str)>,
    options: NavigationPanelOptions,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_toggle_group: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_toggle_mode: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let is_expanded = mode == NavigationDisplayMode::Expand;
    let width = match mode {
        NavigationDisplayMode::Minimal => 48.0,
        NavigationDisplayMode::Compact => 52.0,
        NavigationDisplayMode::Expand => 244.0,
        NavigationDisplayMode::Menu => 244.0,
    };
    let cb_sel = Rc::new(on_select);
    let cb_grp = Rc::new(on_toggle_group);
    let anchors_ref = options.anchors.as_ref();

    let render_group = |pos: NavigationItemPosition| {
        let mut col = div().flex().flex_col().gap(px(2.0));
        for item in items.iter().filter(|i| i.position == pos) {
            col = push_nav_item(
                col,
                t,
                id_prefix,
                item,
                0,
                is_expanded,
                active_route,
                expanded_groups,
                anchors_ref,
                &cb_sel,
                &cb_grp,
            );
        }
        col
    };

    let middle_section: AnyElement = if options.scrollable {
        let scroll_content = render_group(NavigationItemPosition::Scroll);
        if let Some(ref handle) = options.scroll_handle {
            let h_wheel = handle.clone();
            let smooth_ov = options.smooth_scroll;
            let scroll_key = format!("nav-rail-{id_prefix}");
            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-scroll")))
                        .track_scroll(handle)
                        .size_full()
                        .overflow_y_scroll()
                        .pr(px(if is_expanded { 10.0 } else { 2.0 }))
                        .on_scroll(move |ev, win, cx| {
                            handle_fluent_scroll_event(
                                &scroll_key,
                                &h_wheel,
                                ev,
                                win,
                                cx,
                                t,
                                smooth_ov,
                                false,
                                true,
                            );
                        })
                        .child(scroll_content),
                )
                .when(is_expanded, |d| d.child(fluent_v_scrollbar(t, handle)))
                .into_any_element()
        } else {
            div()
                .id(SharedString::from(format!("{id_prefix}-scroll")))
                .flex_1()
                .min_h(px(0.0))
                .overflow_y_scroll()
                .pr(px(2.0))
                .on_scroll(|_, _, cx| {
                    cx.stop_propagation();
                })
                .child(scroll_content)
                .into_any_element()
        }
    } else {
        div()
            .id(SharedString::from(format!("{id_prefix}-static")))
            .flex_1()
            .min_h(px(0.0))
            .overflow_hidden()
            .child(render_group(NavigationItemPosition::Scroll))
            .into_any_element()
    };

    let rail_inner = div()
        .h_full()
        .overflow_hidden()
        .bg(t.chrome_bg())
        .when(options.show_right_border, |d| {
            d.border_r_1().border_color(t.border_subtle)
        })
        .p(px(6.0))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .flex_1()
                .min_h(px(0.0))
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-hamburger")))
                        .h(px(34.0))
                        .px(px(10.0))
                        .rounded(px(5.0))
                        .flex()
                        .items_center()
                        .when(!is_expanded, |d| d.justify_center())
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.bg_control_hover))
                        .child(fluent_icon("menu", 15.0, t.text_primary))
                        .on_click(on_toggle_mode),
                )
                .child(render_group(NavigationItemPosition::Top))
                .child(navigation_separator(t))
                .child(middle_section),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(navigation_separator(t))
                .child(render_group(NavigationItemPosition::Bottom))
                .when_some(user, |d, (name, sub)| {
                    d.child(navigation_user_card(t, name, sub, is_expanded))
                }),
        );

    div().h_full().flex_shrink_0().child(
        rail_inner.with_spring(
            SharedString::from(format!("{id_prefix}-rail-w")),
            t.motion.spring(width),
            |d, w| d.w(px(w.max(44.0))),
        ),
    )
}

#[allow(clippy::too_many_arguments)]
fn push_nav_item(
    mut out: Div,
    t: FluentTheme,
    prefix: &'static str,
    item: &NavigationItem,
    depth: usize,
    expanded_panel: bool,
    active_route: &str,
    expanded_groups: &[String],
    anchors: Option<&PopupAnchorRegistry>,
    cb_sel: &Rc<impl Fn(&String, &mut Window, &mut App) + 'static>,
    cb_grp: &Rc<impl Fn(&String, &mut Window, &mut App) + 'static>,
) -> Div {
    let has_children = !item.children.is_empty();
    let active = item.route_key == active_route
        || (!expanded_panel && has_children && navigation_item_contains_route(item, active_route));
    let group_open = expanded_groups.iter().any(|k| k == &item.route_key);
    let key_sel = item.route_key.clone();
    let key_grp = item.route_key.clone();
    let sel_c = Rc::clone(cb_sel);
    let grp_c = Rc::clone(cb_grp);

    let row = div()
        .id(SharedString::from(format!(
            "{prefix}-nav-{}",
            item.route_key
        )))
        .relative()
        .h(px(34.0))
        .pl(px(if expanded_panel {
            10.0 + depth as f32 * 14.0
        } else {
            0.0
        }))
        .pr(px(if expanded_panel { 8.0 } else { 0.0 }))
        .rounded(px(5.0))
        .flex()
        .items_center()
        .when(!expanded_panel, |d| d.justify_center())
        .when(expanded_panel, |d| d.justify_between())
        .cursor_pointer()
        .when(active, |d| {
            let ind_id = SharedString::from(format!("{prefix}-ind-{}", item.route_key));
            d.bg(t.bg_control_hover).child(
                div()
                    .absolute()
                    .left(px(2.0))
                    .w(px(3.0))
                    .rounded(px(2.0))
                    .bg(t.accent)
                    .with_animation(
                        ind_id,
                        t.motion.animation(160.0, FluentAnimationType::FastInvoke),
                        |el, p| {
                            let pad = 8.0 + (1.0 - p) * 6.0;
                            el.top(px(pad)).bottom(px(pad)).opacity(p)
                        },
                    ),
            )
        })
        .when(!active, |d| d.hover(move |s| s.bg(t.bg_control)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.0))
                .min_w(px(0.0))
                .child(fluent_icon(
                    item.icon,
                    15.0,
                    if active { t.accent } else { t.text_secondary },
                ))
                .when(expanded_panel, |d| {
                    d.child(
                        div()
                            .text_xs()
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if active {
                                t.text_primary
                            } else {
                                t.text_secondary
                            })
                            .truncate()
                            .child(item.label.clone()),
                    )
                }),
        )
        // Subtle right-edge cue on collapsed parent groups indicating a clickable submenu
        .when(!expanded_panel && has_children, |d| {
            d.child(
                div()
                    .absolute()
                    .right(px(3.0))
                    .bottom(px(5.0))
                    .w(px(4.0))
                    .h(px(4.0))
                    .rounded(px(999.0))
                    .bg(if active { t.accent } else { t.text_muted }),
            )
        })
        .when(expanded_panel, |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .when_some(item.badge.clone(), |d, b| {
                        d.child(
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded(px(999.0))
                                .bg(rgba_with_alpha(t.accent, 0.2))
                                .text_size(px(10.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.accent)
                                .child(b),
                        )
                    })
                    .when(has_children, |d| {
                        d.child(fluent_icon(
                            if group_open {
                                "chevron-down"
                            } else {
                                "chevron-right"
                            },
                            11.0,
                            t.text_muted,
                        ))
                    }),
            )
        })
        .on_click(move |_, win, cx| {
            if has_children {
                grp_c(&key_grp, win, cx);
            } else {
                sel_c(&key_sel, win, cx);
            }
        });

    let wrapped: AnyElement = if !expanded_panel {
        let tip_cfg = TooltipConfig::new(if has_children {
            format!("{} ▸", item.label)
        } else {
            item.label.clone()
        })
        .position(ToolTipPosition::Right)
        .with_arrow(true);
        let with_tip = fluent_tooltip_host(
            t,
            SharedString::from(format!("{prefix}-tip-{}", item.route_key)),
            &tip_cfg,
            row,
        );
        if has_children
            && let Some(reg) = anchors
        {
            popover_anchor(reg, format!("{prefix}-grp-{}", item.route_key), with_tip)
                .into_any_element()
        } else {
            with_tip.into_any_element()
        }
    } else {
        row.into_any_element()
    };

    out = out.child(wrapped);
    if has_children && expanded_panel && group_open {
        for child in &item.children {
            out = push_nav_item(
                out,
                t,
                prefix,
                child,
                depth + 1,
                expanded_panel,
                active_route,
                expanded_groups,
                anchors,
                cb_sel,
                cb_grp,
            );
        }
    }
    out
}
