use super::dropdown::combobox_dropdown;
use super::select::{SelectConfig, fluent_select_trigger};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Tree node for multi-column [`fluent_cascader_dropdown`].
#[derive(Debug, Clone)]
pub struct CascaderNode {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub children: Vec<CascaderNode>,
}

impl CascaderNode {
    pub fn leaf(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            children: Vec::new(),
        }
    }

    pub fn branch(
        value: impl Into<String>,
        label: impl Into<String>,
        children: Vec<CascaderNode>,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            children,
        }
    }
}

/// Configuration for [`fluent_cascader_trigger`] and [`fluent_cascader_dropdown`].
#[derive(Debug, Clone)]
pub struct CascaderConfig {
    pub placeholder: SharedString,
    pub separator: SharedString,
    pub show_full_path: bool,
    pub change_on_select: bool,
    pub clearable: bool,
}

impl Default for CascaderConfig {
    fn default() -> Self {
        Self {
            placeholder: "Select region / category...".into(),
            separator: " / ".into(),
            show_full_path: true,
            change_on_select: false,
            clearable: true,
        }
    }
}

/// Persistent active-path + committed selection for [`fluent_cascader_dropdown`].
#[derive(Debug, Clone, Default)]
pub struct CascaderState {
    /// Currently expanded column path (values per depth).
    pub active_path: Vec<String>,
    /// Committed selected path (values per depth).
    pub selected_path: Vec<String>,
}

impl CascaderState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn display_label(&self, nodes: &[CascaderNode], cfg: &CascaderConfig) -> Option<String> {
        if self.selected_path.is_empty() {
            return None;
        }
        let mut labels = Vec::new();
        let mut cur = nodes;
        for val in &self.selected_path {
            if let Some(node) = cur.iter().find(|n| &n.value == val) {
                labels.push(node.label.clone());
                cur = &node.children;
            } else {
                break;
            }
        }
        if labels.is_empty() {
            return None;
        }
        if cfg.show_full_path {
            Some(labels.join(cfg.separator.as_ref()))
        } else {
            labels.last().cloned()
        }
    }

    pub fn open_columns<'a>(&self, root: &'a [CascaderNode]) -> Vec<&'a [CascaderNode]> {
        let mut cols = vec![root];
        let mut cur = root;
        for val in &self.active_path {
            if let Some(node) = cur.iter().find(|n| &n.value == val) {
                if !node.children.is_empty() {
                    cols.push(&node.children);
                    cur = &node.children;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        cols
    }
}

/// Trigger button for `<Cascader>`.
#[allow(clippy::too_many_arguments)]
pub fn fluent_cascader_trigger(
    t: FluentTheme,
    id: impl Into<ElementId>,
    nodes: &[CascaderNode],
    state: &CascaderState,
    cfg: &CascaderConfig,
    is_open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let label = state.display_label(nodes, cfg);
    let sel_cfg = SelectConfig {
        placeholder: cfg.placeholder.clone(),
        clearable: cfg.clearable,
        ..Default::default()
    };
    fluent_select_trigger(
        t,
        id,
        label.as_deref(),
        &sel_cfg,
        is_open,
        on_toggle,
        on_clear,
    )
}

/// Multi-column cascading hierarchy dropdown rendered inside a single unified popup card.
#[allow(clippy::too_many_arguments)]
pub fn fluent_cascader_dropdown(
    t: FluentTheme,
    id_prefix: &'static str,
    nodes: &[CascaderNode],
    state: &CascaderState,
    cfg: &CascaderConfig,
    on_pick: impl Fn(&(Vec<String>, bool), &mut Window, &mut App) + 'static,
) -> Div {
    let cols = state.open_columns(nodes);
    let cb = Rc::new(on_pick);
    let mut row = div().flex().items_stretch();

    for (depth, col_nodes) in cols.into_iter().enumerate() {
        let mut col = div()
            .id(SharedString::from(format!("{id_prefix}-col-{depth}")))
            .w(px(164.0))
            .max_h(px(230.0))
            .overflow_y_scroll()
            .p(px(4.0))
            .flex()
            .flex_col()
            .gap(px(2.0));
        if depth > 0 {
            col = col.border_l_1().border_color(t.border_subtle);
        }

        let active_val = state.active_path.get(depth).map(String::as_str);
        let selected_val = state.selected_path.get(depth).map(String::as_str);

        for (idx, node) in col_nodes.iter().enumerate() {
            let is_active = active_val == Some(node.value.as_str());
            let is_sel = selected_val == Some(node.value.as_str());
            let is_leaf = node.children.is_empty();
            let mut next_path: Vec<String> =
                state.active_path.iter().take(depth).cloned().collect();
            next_path.push(node.value.clone());
            let commit = is_leaf || cfg.change_on_select;
            let cb_c = Rc::clone(&cb);

            col = col.child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-d{depth}-i{idx}")))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(5.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.0))
                    .when(node.disabled, |d| d.opacity(0.45).cursor_not_allowed())
                    .when(!node.disabled, |d| {
                        d.cursor_pointer()
                            .when(is_active || is_sel, |d| d.bg(t.bg_control_hover))
                            .when(!is_active && !is_sel, |d| {
                                d.hover(move |s| s.bg(t.bg_control))
                            })
                            .on_mouse_down(MouseButton::Left, move |_, win, cx| {
                                cx.stop_propagation();
                                cb_c(&(next_path.clone(), commit), win, cx);
                            })
                    })
                    .child(
                        div()
                            .text_xs()
                            .font_weight(if is_sel {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if is_sel || is_active {
                                t.text_primary
                            } else {
                                t.text_secondary
                            })
                            .truncate()
                            .child(node.label.clone()),
                    )
                    .child(if !is_leaf {
                        fluent_icon("chevron-right", 11.0, t.text_muted).into_any_element()
                    } else if is_sel {
                        fluent_icon("check", 12.0, t.accent).into_any_element()
                    } else {
                        div().into_any_element()
                    }),
            );
        }
        row = row.child(col);
    }

    combobox_dropdown(t, None, None, row, None)
}
