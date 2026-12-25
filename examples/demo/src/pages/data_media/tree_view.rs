use crate::DemoApp;
use crate::doc_kit::{ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 3. TREE VIEW PAGE
// ===========================================================================
pub(crate) fn render_tree_view_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let nodes = vec![
        TreeNode {
            id: "src".into(),
            label: "src/".into(),
            icon: Some("folder"),
            children: vec![
                TreeNode {
                    id: "common".into(),
                    label: "common/".into(),
                    icon: Some("folder"),
                    children: vec![
                        TreeNode {
                            id: "theme".into(),
                            label: "theme.rs".into(),
                            icon: Some("code"),
                            children: vec![],
                        },
                        TreeNode {
                            id: "anim".into(),
                            label: "anim.rs".into(),
                            icon: Some("code"),
                            children: vec![],
                        },
                    ],
                },
                TreeNode {
                    id: "dt".into(),
                    label: "data_table.rs".into(),
                    icon: Some("code"),
                    children: vec![],
                },
            ],
        },
        TreeNode {
            id: "readme".into(),
            label: "README.md".into(),
            icon: Some("file"),
            children: vec![],
        },
    ];

    let code = format!(
        r#"// Expanded: {:?} • Checked: {:?}
tree_view_checkable(
    t, "tree", &nodes, &self.expanded, &self.checked,
    on_toggle_expand, on_toggle_check,
)"#,
        app.expanded_tree, app.checked_tree
    );

    let typical_code = r#"let nodes = vec![TreeNode {
    id: "root".into(),
    label: "Workspace".into(),
    icon: Some("folder"),
    children: vec![TreeNode { id: "main".into(), label: "main.rs".into(), icon: Some("code"), children: vec![] }],
}];
tree_view_checkable(t, "files", &nodes, &self.expanded, &self.checked, on_expand, on_check)"#;

    let preview = tree_view_checkable(
        t,
        "demo-tree",
        &nodes,
        &app.expanded_tree,
        &app.checked_tree,
        cx.listener(|this, id: &String, _, cx| {
            if let Some(p) = this.expanded_tree.iter().position(|x| x == id) {
                this.expanded_tree.remove(p);
            } else {
                this.expanded_tree.push(id.clone());
            }
            cx.notify();
        }),
        cx.listener(|this, id: &String, _, cx| {
            if let Some(p) = this.checked_tree.iter().position(|x| x == id) {
                this.checked_tree.remove(p);
            } else {
                this.checked_tree.push(id.clone());
            }
            cx.notify();
        }),
    );

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "DATA DISPLAY",
            "TreeView",
            "Expandable hierarchical tree with optional checkboxes and file/folder icons.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-tree",
                title: "tree_view_checkable",
                qt_equiv: "TreeView / TreeWidget",
                summary: "Nested collapsible hierarchy supporting independent expansion and check states.",
                props: &[
                    PropDoc::new("expanded / checked", "&[String]", "—", "IDs of expanded branches and checked nodes."),
                    PropDoc::new("nodes", "&[TreeNode]", "—", "Recursive tree descriptor with optional leading icon."),
                ],
                style_tokens: &[StyleTokenDoc::color("t.accent", t.accent, "Checked node box")],
                style_notes: &["Use `TreeSelect` in the Combobox category when you need a tree inside a floating dropdown."],
                code,
                typical_code,
            },
            preview,
            None,
        ))
}
