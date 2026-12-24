use super::dropdown::{
    combobox_chevron, combobox_dropdown, combobox_empty, combobox_search_slot,
};
use super::pill::{PillSize, PillVariant, PillsInputConfig, fluent_pill, pills_input};
use super::select::{SelectConfig, fluent_select_trigger};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::overlays::PopoverWidth;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::collections::HashSet;
use std::rc::Rc;

/// Tree node for [`fluent_tree_select_dropdown`].
#[derive(Debug, Clone)]
pub struct TreeSelectNode {
    pub value: String,
    pub label: String,
    pub icon: Option<&'static str>,
    pub children: Vec<TreeSelectNode>,
}

impl TreeSelectNode {
    pub fn leaf(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            children: Vec::new(),
        }
    }

    pub fn branch(
        value: impl Into<String>,
        label: impl Into<String>,
        children: Vec<TreeSelectNode>,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: Some("folder"),
            children,
        }
    }

    pub fn with_icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Configuration for [`fluent_tree_select_trigger`] and [`fluent_tree_select_dropdown`].
#[derive(Debug, Clone)]
pub struct TreeSelectConfig {
    pub placeholder: SharedString,
    pub multiple: bool,
    pub searchable: bool,
    pub clearable: bool,
    pub check_strictly: bool,
    /// Popover dropdown width policy (defaults to [`PopoverWidth::Target`] to match the trigger).
    pub popover_width: PopoverWidth,
}

impl Default for TreeSelectConfig {
    fn default() -> Self {
        Self {
            placeholder: "Select tree node...".into(),
            multiple: false,
            searchable: true,
            clearable: true,
            check_strictly: true,
            popover_width: PopoverWidth::Target,
        }
    }
}

/// State for [`fluent_tree_select_dropdown`].
#[derive(Debug, Clone, Default)]
pub struct TreeSelectState {
    pub expanded: HashSet<String>,
    pub selected: Vec<String>,
}

impl TreeSelectState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toggle_expand(&mut self, value: &str) {
        if !self.expanded.remove(value) {
            self.expanded.insert(value.to_string());
        }
    }

    pub fn toggle_select(&mut self, value: &str, multiple: bool) {
        if multiple {
            if let Some(pos) = self.selected.iter().position(|v| v == value) {
                self.selected.remove(pos);
            } else {
                self.selected.push(value.to_string());
            }
        } else {
            self.selected.clear();
            self.selected.push(value.to_string());
        }
    }

    pub fn label_for(&self, nodes: &[TreeSelectNode], value: &str) -> Option<String> {
        for n in nodes {
            if n.value == value {
                return Some(n.label.clone());
            }
            if let Some(found) = self.label_for(&n.children, value) {
                return Some(found);
            }
        }
        None
    }
}

/// Trigger button/pills input for `<TreeSelect>`.
#[allow(clippy::too_many_arguments)]
pub fn fluent_tree_select_trigger(
    t: FluentTheme,
    id_prefix: &'static str,
    nodes: &[TreeSelectNode],
    state: &TreeSelectState,
    cfg: &TreeSelectConfig,
    is_open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_remove: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    if !cfg.multiple {
        let lbl = state
            .selected
            .first()
            .and_then(|v| state.label_for(nodes, v));
        let sel_cfg = SelectConfig {
            placeholder: cfg.placeholder.clone(),
            clearable: cfg.clearable,
            ..Default::default()
        };
        return fluent_select_trigger(
            t,
            SharedString::from(format!("{id_prefix}-ts-trig")),
            lbl.as_deref(),
            &sel_cfg,
            is_open,
            on_toggle,
            on_clear,
        );
    }

    let rm = Rc::new(on_remove);
    let pills: Vec<AnyElement> = state
        .selected
        .iter()
        .enumerate()
        .map(|(idx, val)| {
            let lbl = state
                .label_for(nodes, val)
                .unwrap_or_else(|| val.clone());
            let v = val.clone();
            let rm_c = Rc::clone(&rm);
            fluent_pill(
                t,
                SharedString::from(format!("{id_prefix}-ts-p-{idx}")),
                lbl,
                PillSize::Sm,
                PillVariant::Subtle,
                false,
                true,
                Some(Box::new(move |_, win, cx| rm_c(&v, win, cx))),
            )
            .into_any_element()
        })
        .collect();

    let mut pi_cfg = PillsInputConfig::new();
    pi_cfg.is_open = is_open;
    pi_cfg.clearable = cfg.clearable;
    pi_cfg.has_value = !state.selected.is_empty();

    let placeholder_slot = if pills.is_empty() {
        Some(
            div()
                .text_xs()
                .text_color(t.text_muted)
                .child(cfg.placeholder.clone())
                .into_any_element(),
        )
    } else {
        None
    };

    div().w_full().child(
        div()
            .id(SharedString::from(format!("{id_prefix}-ts-multi-trig")))
            .w_full()
            .cursor_pointer()
            .on_click(on_toggle)
            .child(pills_input(
                t,
                id_prefix,
                &pi_cfg,
                pills,
                placeholder_slot,
                None,
                Some(combobox_chevron(t, is_open).into_any_element()),
                on_clear,
            )),
    )
}

fn tree_node_matches(node: &TreeSelectNode, q: &str) -> bool {
    if q.is_empty()
        || node.label.to_lowercase().contains(q)
        || node.value.to_lowercase().contains(q)
    {
        return true;
    }
    node.children.iter().any(|c| tree_node_matches(c, q))
}

#[allow(clippy::too_many_arguments)]
fn push_tree_select_rows(
    mut list: Stateful<Div>,
    t: FluentTheme,
    id_prefix: &'static str,
    nodes: &[TreeSelectNode],
    depth: usize,
    state: &TreeSelectState,
    cfg: &TreeSelectConfig,
    q: &str,
    on_toggle_expand: &Rc<impl Fn(&String, &mut Window, &mut App) + 'static>,
    on_select: &Rc<impl Fn(&String, &mut Window, &mut App) + 'static>,
    row_counter: &mut usize,
) -> Stateful<Div> {
    for node in nodes {
        if !tree_node_matches(node, q) {
            continue;
        }
        let idx = *row_counter;
        *row_counter += 1;
        let has_children = !node.children.is_empty();
        let is_expanded = !q.is_empty() || state.expanded.contains(&node.value);
        let is_selected = state.selected.iter().any(|v| v == &node.value);
        let v_exp = node.value.clone();
        let v_sel = node.value.clone();
        let exp_cb = Rc::clone(on_toggle_expand);
        let sel_cb = Rc::clone(on_select);

        list = list.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-tn-{idx}")))
                .w_full()
                .pl(px(6.0 + depth as f32 * 16.0))
                .pr(px(8.0))
                .py(px(5.0))
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .cursor_pointer()
                .when(is_selected, |d| d.bg(t.bg_control_hover))
                .when(!is_selected, |d| d.hover(move |s| s.bg(t.bg_control)))
                .on_mouse_down(MouseButton::Left, move |_, win, cx| {
                    cx.stop_propagation();
                    sel_cb(&v_sel, win, cx);
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .min_w(px(0.0))
                        .flex_1()
                        .child(if has_children {
                            div()
                                .id(SharedString::from(format!("{id_prefix}-texp-{idx}")))
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded(px(4.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(move |s| s.bg(t.bg_control))
                                .child(fluent_icon(
                                    if is_expanded {
                                        "chevron-down"
                                    } else {
                                        "chevron-right"
                                    },
                                    11.0,
                                    t.text_muted,
                                ))
                                .on_mouse_down(MouseButton::Left, move |_, win, cx| {
                                    cx.stop_propagation();
                                    exp_cb(&v_exp, win, cx);
                                })
                                .into_any_element()
                        } else {
                            div().w(px(18.0)).into_any_element()
                        })
                        .when(cfg.multiple, |d| {
                            d.child(
                                div()
                                    .w(px(14.0))
                                    .h(px(14.0))
                                    .rounded(px(3.0))
                                    .border_1()
                                    .border_color(if is_selected {
                                        t.accent
                                    } else {
                                        t.border_control
                                    })
                                    .bg(if is_selected { t.accent } else { t.bg_input })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .when(is_selected, |d| {
                                        d.child(fluent_icon("check", 10.0, t.accent_text))
                                    }),
                            )
                        })
                        .when_some(node.icon, |d, ic| {
                            d.child(fluent_icon(ic, 13.0, t.text_secondary))
                        })
                        .child(
                            div()
                                .text_xs()
                                .font_weight(if is_selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if is_selected {
                                    t.text_primary
                                } else {
                                    t.text_secondary
                                })
                                .truncate()
                                .child(node.label.clone()),
                        ),
                )
                .when(!cfg.multiple && is_selected, |d| {
                    d.child(fluent_icon("check", 12.0, t.accent))
                }),
        );

        if has_children && is_expanded {
            list = push_tree_select_rows(
                list,
                t,
                id_prefix,
                &node.children,
                depth + 1,
                state,
                cfg,
                q,
                on_toggle_expand,
                on_select,
                row_counter,
            );
        }
    }
    list
}

/// Dropdown for `<TreeSelect>`.
#[allow(clippy::too_many_arguments)]
pub fn fluent_tree_select_dropdown(
    t: FluentTheme,
    id_prefix: &'static str,
    nodes: &[TreeSelectNode],
    state: &TreeSelectState,
    cfg: &TreeSelectConfig,
    search_slot: Option<AnyElement>,
    query: &str,
    on_toggle_expand: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let q = query.trim().to_lowercase();
    let exp_rc = Rc::new(on_toggle_expand);
    let sel_rc = Rc::new(on_select);
    let mut counter = 0usize;

    let mut list = div()
        .id(SharedString::from(format!("{id_prefix}-ts-list")))
        .w_full()
        .max_h(px(230.0))
        .overflow_y_scroll()
        .p(px(4.0))
        .flex()
        .flex_col()
        .gap(px(2.0));

    list = push_tree_select_rows(
        list,
        t,
        id_prefix,
        nodes,
        0,
        state,
        cfg,
        &q,
        &exp_rc,
        &sel_rc,
        &mut counter,
    );

    if counter == 0 {
        list = list.child(combobox_empty(t, "No matching tree nodes"));
    }

    combobox_dropdown(
        t,
        if cfg.searchable {
            search_slot.map(|s| combobox_search_slot(t, s).into_any_element())
        } else {
            None
        },
        None,
        list,
        None,
    )
}
