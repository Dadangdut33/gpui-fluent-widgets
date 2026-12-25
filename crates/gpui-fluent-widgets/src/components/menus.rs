use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Indicator style for checkable menus (`MenuIndicatorType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuIndicatorType {
    #[default]
    None,
    Check,
    Radio,
}

/// Menu action descriptor (`RoundMenu` / `CheckableMenu` / `SystemTrayMenu` / `SubMenuItemWidget`).
#[derive(Debug, Clone)]
pub struct MenuAction {
    pub id: String,
    pub label: String,
    pub icon: Option<&'static str>,
    pub shortcut: Option<String>,
    pub checked: bool,
    pub indicator: MenuIndicatorType,
    pub separator_after: bool,
    pub disabled: bool,
    pub has_submenu: bool,
    pub children: Vec<MenuAction>,
}

impl MenuAction {
    pub fn item(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            checked: false,
            indicator: MenuIndicatorType::None,
            separator_after: false,
            disabled: false,
            has_submenu: false,
            children: Vec::new(),
        }
    }

    pub fn with_icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn checkable(mut self, checked: bool, indicator: MenuIndicatorType) -> Self {
        self.checked = checked;
        self.indicator = indicator;
        self
    }

    pub fn separator_after(mut self) -> Self {
        self.separator_after = true;
        self
    }

    pub fn with_submenu(mut self, has_submenu: bool) -> Self {
        self.has_submenu = has_submenu;
        self
    }

    pub fn with_children(mut self, children: Vec<MenuAction>) -> Self {
        self.has_submenu = !children.is_empty();
        self.children = children;
        self
    }
}

/// Cascading submenu-aware rounded Fluent menu (`RoundMenu` + `SubMenuItemWidget`).
/// Renders as a single unified rounded Fluent surface with a crisp vertical divider between the
/// primary menu and active submenu so popup shadows hug the entire menu cleanly.
pub fn round_menu_with_submenus(
    t: FluentTheme,
    id_prefix: &'static str,
    actions: &[MenuAction],
    open_submenu_id: Option<&str>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let cb_root = Rc::clone(&cb);
    let child_panel = open_submenu_id
        .and_then(|oid| {
            actions
                .iter()
                .find(|a| a.id == oid && !a.children.is_empty())
        })
        .map(|parent| {
            let cb_sub = Rc::clone(&cb);
            let sub_id = SharedString::from(format!("{id_prefix}-sub-{}", parent.id));
            div().border_l_1().border_color(t.border_subtle).child(
                crate::common::anim::fluent_fade_in(
                    t.motion,
                    sub_id,
                    110.0,
                    round_menu_column(t, id_prefix, &parent.children, move |id, w, cx| {
                        cb_sub(id, w, cx);
                    }),
                ),
            )
        });
    div()
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .overflow_hidden()
        .flex()
        .items_stretch()
        .child(round_menu_column(
            t,
            id_prefix,
            actions,
            move |id, w, cx| {
                cb_root(id, w, cx);
            },
        ))
        .when_some(child_panel, |d, panel| d.child(panel))
}

/// Rounded Fluent context menu (`RoundMenu` / `CheckableMenu`).
pub fn round_menu(
    t: FluentTheme,
    id_prefix: &'static str,
    actions: &[MenuAction],
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .rounded(px(8.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .overflow_hidden()
        .child(round_menu_column(t, id_prefix, actions, on_select))
}

fn round_menu_column(
    t: FluentTheme,
    id_prefix: &'static str,
    actions: &[MenuAction],
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_select);
    let mut menu = div()
        .min_w(px(180.0))
        .p(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0));
    for (idx, act) in actions.iter().enumerate() {
        let cb_c = Rc::clone(&cb);
        let id = act.id.clone();
        menu = menu.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(14.0))
                .when(act.disabled, |d| d.opacity(0.45).cursor_not_allowed())
                .when(!act.disabled, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(t.bg_control_hover))
                        .on_click(move |_, win, cx| cb_c(&id, win, cx))
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .when(act.indicator != MenuIndicatorType::None, |d| {
                            d.child(
                                div().w(px(14.0)).flex().justify_center().child(
                                    match (act.indicator, act.checked) {
                                        (MenuIndicatorType::Check, true) => {
                                            fluent_icon("check", 12.0, t.accent).into_any_element()
                                        }
                                        (MenuIndicatorType::Radio, true) => div()
                                            .w(px(6.0))
                                            .h(px(6.0))
                                            .rounded(px(999.0))
                                            .bg(t.accent)
                                            .into_any_element(),
                                        _ => div().into_any_element(),
                                    },
                                ),
                            )
                        })
                        .when_some(act.icon, |d, ic| {
                            d.child(fluent_icon(ic, 14.0, t.text_secondary))
                        })
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_primary)
                                .child(act.label.clone()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .when_some(act.shortcut.clone(), |d, sc| {
                            d.child(div().text_size(px(10.5)).text_color(t.text_muted).child(sc))
                        })
                        .when(act.has_submenu, |d| {
                            d.child(fluent_icon("chevron-right", 11.0, t.text_muted))
                        }),
                ),
        );
        if act.separator_after {
            menu = menu.child(div().my(px(2.0)).h(px(1.0)).w_full().bg(t.border_subtle));
        }
    }
    menu
}

/// Command action descriptor for `CommandBar`.
#[derive(Debug, Clone)]
pub struct CommandItem {
    pub id: String,
    pub label: String,
    pub icon: &'static str,
    pub primary: bool,
}

/// Horizontal toolbar strip matching `CommandBar` / `CommandViewBar`.
pub fn command_bar(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[CommandItem],
    show_overflow: bool,
    on_action: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_action);
    let mut bar = div()
        .px(px(6.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .items_center()
        .gap(px(4.0));
    for (idx, item) in items.iter().enumerate() {
        let cb_c = Rc::clone(&cb);
        let id = item.id.clone();
        bar = bar.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{idx}")))
                .h(px(30.0))
                .px(px(9.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .cursor_pointer()
                .when(item.primary, |d| {
                    d.bg(t.accent)
                        .text_color(t.accent_text)
                        .hover(move |s| s.bg(t.accent_hover))
                })
                .when(!item.primary, |d| {
                    d.text_color(t.text_primary)
                        .hover(move |s| s.bg(t.bg_control_hover))
                })
                .child(fluent_icon(
                    item.icon,
                    14.0,
                    if item.primary {
                        t.accent_text
                    } else {
                        t.text_secondary
                    },
                ))
                .child(div().text_xs().child(item.label.clone()))
                .on_click(move |_, win, cx| cb_c(&id, win, cx)),
        );
    }
    if show_overflow {
        let cb_more = Rc::clone(&cb);
        let more_id = String::from("__more__");
        bar = bar
            .child(div().w(px(1.0)).h(px(18.0)).mx(px(2.0)).bg(t.border_subtle))
            .child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-more")))
                    .w(px(28.0))
                    .h(px(28.0))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .child(fluent_icon("more", 14.0, t.text_secondary))
                    .on_click(move |_, win, cx| cb_more(&more_id, win, cx)),
            );
    }
    bar
}

/// Combined command bar + floating overflow action menu (`anchored_popover`).
pub fn command_bar_view(
    t: FluentTheme,
    id_prefix: &'static str,
    items: &[CommandItem],
    overflow_actions: &[MenuAction],
    overflow_open: bool,
    on_action: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_action);
    let cb_bar = Rc::clone(&cb);
    let cb_menu = Rc::clone(&cb);
    let show_overflow = !overflow_actions.is_empty();
    let bar = command_bar(t, id_prefix, items, show_overflow, move |id, win, cx| {
        cb_bar(id, win, cx)
    });
    let menu = round_menu(t, id_prefix, overflow_actions, move |id, win, cx| {
        cb_menu(id, win, cx)
    });
    super::popover::anchored_popover(
        bar,
        overflow_open && show_overflow,
        super::popover::PopoverPlacement::BottomEnd,
        4.0,
        menu,
    )
}
