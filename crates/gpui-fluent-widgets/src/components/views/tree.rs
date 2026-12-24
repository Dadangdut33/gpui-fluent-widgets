use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::selection::fluent_checkbox;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Tree node descriptor for `TreeWidget` / `TreeView`.
#[derive(Debug, Clone)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    pub icon: Option<&'static str>,
    pub children: Vec<TreeNode>,
}

/// Recursive hierarchical tree widget (`TreeWidget` / `TreeView`).
pub fn tree_view(
    t: FluentTheme,
    id_prefix: &'static str,
    nodes: &[TreeNode],
    expanded_ids: &[String],
    selected_id: Option<&str>,
    on_toggle: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let tog = Rc::new(on_toggle);
    let sel = Rc::new(on_select);
    let mut out = div()
        .w_full()
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .p(px(6.0))
        .flex()
        .flex_col()
        .gap(px(2.0));
    type StringCb = Rc<dyn Fn(&String, &mut Window, &mut App)>;
    struct TreeRenderCtx<'a> {
        t: FluentTheme,
        prefix: &'a str,
        expanded: &'a [String],
        selected: Option<&'a str>,
        tog: &'a StringCb,
        sel: &'a StringCb,
    }
    fn push_nodes(mut out: Div, ctx: &TreeRenderCtx<'_>, nodes: &[TreeNode], depth: usize) -> Div {
        let t = ctx.t;
        let prefix = ctx.prefix;
        for (i, n) in nodes.iter().enumerate() {
            let has_children = !n.children.is_empty();
            let is_exp = ctx.expanded.iter().any(|x| x == &n.id);
            let is_sel = ctx.selected == Some(n.id.as_str());
            let id_t = n.id.clone();
            let id_s = n.id.clone();
            let tog_c = Rc::clone(ctx.tog);
            let sel_c = Rc::clone(ctx.sel);
            out = out.child(
                div()
                    .id(SharedString::from(format!("{prefix}-{depth}-{i}-{}", n.id)))
                    .pl(px(8.0 + depth as f32 * 16.0))
                    .pr(px(8.0))
                    .py(px(5.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .when(is_sel, |d| d.bg(rgba_with_alpha(t.accent, 0.16)))
                    .when(!is_sel, |d| d.hover(move |s| s.bg(t.bg_control_hover)))
                    .child(if has_children {
                        div()
                            .id(SharedString::from(format!(
                                "{prefix}-tog-{depth}-{i}-{}",
                                n.id
                            )))
                            .w(px(16.0))
                            .h(px(16.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(fluent_icon(
                                if is_exp {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                },
                                11.0,
                                t.text_muted,
                            ))
                            .on_click(move |_, win, cx| {
                                cx.stop_propagation();
                                tog_c(&id_t, win, cx);
                            })
                            .into_any_element()
                    } else {
                        div().w(px(16.0)).into_any_element()
                    })
                    .when_some(n.icon, |d, ic| {
                        d.child(fluent_icon(ic, 13.0, t.text_secondary))
                    })
                    .child(
                        div()
                            .text_xs()
                            .text_color(if is_sel { t.accent } else { t.text_primary })
                            .child(n.label.clone()),
                    )
                    .on_click(move |_, win, cx| sel_c(&id_s, win, cx)),
            );
            if has_children && is_exp {
                out = push_nodes(out, ctx, &n.children, depth + 1);
            }
        }
        out
    }
    let tog_dyn: StringCb = tog;
    let sel_dyn: StringCb = sel;
    let ctx = TreeRenderCtx {
        t,
        prefix: id_prefix,
        expanded: expanded_ids,
        selected: selected_id,
        tog: &tog_dyn,
        sel: &sel_dyn,
    };
    out = push_nodes(out, &ctx, nodes, 0);
    out
}

/// Tree widget with checkable nodes (`TreeWidget` / `TreeView` with checkboxes).
#[allow(clippy::too_many_arguments)]
pub fn tree_view_checkable(
    t: FluentTheme,
    id_prefix: &'static str,
    nodes: &[TreeNode],
    expanded_ids: &[String],
    checked_ids: &[String],
    on_toggle_expand: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_toggle_check: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    type StrCb = Rc<dyn Fn(&String, &mut Window, &mut App)>;
    let exp_cb: StrCb = Rc::new(on_toggle_expand);
    let chk_cb: StrCb = Rc::new(on_toggle_check);
    #[allow(clippy::too_many_arguments)]
    fn push_checkable(
        mut out: Div,
        t: FluentTheme,
        prefix: &'static str,
        nodes: &[TreeNode],
        depth: usize,
        expanded: &[String],
        checked: &[String],
        exp_cb: &StrCb,
        chk_cb: &StrCb,
    ) -> Div {
        for (i, n) in nodes.iter().enumerate() {
            let has_children = !n.children.is_empty();
            let is_exp = expanded.iter().any(|x| x == &n.id);
            let is_chk = checked.iter().any(|x| x == &n.id);
            let id_e = n.id.clone();
            let id_c = n.id.clone();
            let e_c = Rc::clone(exp_cb);
            let c_c = Rc::clone(chk_cb);
            out = out.child(
                div()
                    .id(SharedString::from(format!(
                        "{prefix}-ck-{depth}-{i}-{}",
                        n.id
                    )))
                    .pl(px(8.0 + depth as f32 * 16.0))
                    .pr(px(8.0))
                    .py(px(5.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .child(if has_children {
                        div()
                            .id(SharedString::from(format!(
                                "{prefix}-cke-{depth}-{i}-{}",
                                n.id
                            )))
                            .w(px(16.0))
                            .h(px(16.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .child(fluent_icon(
                                if is_exp {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                },
                                11.0,
                                t.text_muted,
                            ))
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                e_c(&id_e, w, cx);
                            })
                            .into_any_element()
                    } else {
                        div().w(px(16.0)).into_any_element()
                    })
                    .child(
                        div()
                            .id(SharedString::from(format!(
                                "{prefix}-ckb-{depth}-{i}-{}",
                                n.id
                            )))
                            .cursor_pointer()
                            .child(fluent_checkbox(t, is_chk, n.label.clone()))
                            .on_click(move |_, w, cx| c_c(&id_c, w, cx)),
                    ),
            );
            if has_children && is_exp {
                out = push_checkable(
                    out,
                    t,
                    prefix,
                    &n.children,
                    depth + 1,
                    expanded,
                    checked,
                    exp_cb,
                    chk_cb,
                );
            }
        }
        out
    }
    let root = div()
        .w_full()
        .rounded(px(6.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .p(px(6.0))
        .flex()
        .flex_col()
        .gap(px(2.0));
    push_checkable(
        root,
        t,
        id_prefix,
        nodes,
        0,
        expanded_ids,
        checked_ids,
        &exp_cb,
        &chk_cb,
    )
}
