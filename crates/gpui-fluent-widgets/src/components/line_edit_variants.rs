use super::menus::{MenuAction, round_menu};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

/// Styled single-line input wrapper (`LineEdit`) adding optional leading icon and clear action.
pub fn line_edit_shell(
    t: FluentTheme,
    leading_icon: Option<&'static str>,
    input: impl IntoElement,
    trailing: Option<AnyElement>,
) -> Div {
    div()
        .w_full()
        .h(px(32.0))
        .px(px(8.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .gap(px(6.0))
        .when_some(leading_icon, |d, icon| {
            d.child(fluent_icon(icon, 13.0, t.text_muted))
        })
        .child(div().flex_1().min_w(px(0.0)).child(input))
        .when_some(trailing, |d, tr| d.child(tr))
}

/// Search input shell with built-in search icon and optional clear button (`SearchLineEdit`).
pub fn search_line_edit(
    t: FluentTheme,
    id_clear: impl Into<ElementId>,
    has_text: bool,
    input: impl IntoElement,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let trailing = has_text.then(|| {
        div()
            .id(id_clear)
            .w(px(20.0))
            .h(px(20.0))
            .rounded(px(4.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(t.bg_control_hover))
            .child(fluent_icon("clear", 11.0, t.text_muted))
            .on_click(on_clear)
            .into_any_element()
    });
    line_edit_shell(t, Some("search"), input, trailing)
}

/// Password input shell with reveal/hide toggle button (`PasswordLineEdit`).
pub fn password_line_edit(
    t: FluentTheme,
    id_toggle: impl Into<ElementId>,
    revealed: bool,
    input: impl IntoElement,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let toggle = div()
        .id(id_toggle)
        .w(px(22.0))
        .h(px(22.0))
        .rounded(px(4.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .child(fluent_icon(
            if revealed { "eye-off" } else { "eye" },
            13.0,
            t.text_secondary,
        ))
        .on_click(on_toggle)
        .into_any_element();
    line_edit_shell(t, Some("lock"), input, Some(toggle))
}

/// Multi-line plain or rich text container shell (`TextEdit` / `PlainTextEdit`).
pub fn text_edit_shell(t: FluentTheme, min_h_px: f32, input: impl IntoElement) -> Div {
    div()
        .w_full()
        .min_h(px(min_h_px))
        .p(px(8.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .child(input)
}

/// Read-only styled text browser block (`TextBrowser`).
pub fn text_browser(t: FluentTheme, paragraphs: &[&str]) -> Div {
    let mut box_div = div()
        .w_full()
        .p(px(12.0))
        .rounded(px(6.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_subtle)
        .flex()
        .flex_col()
        .gap(px(8.0));
    for p in paragraphs {
        box_div = box_div.child(
            div()
                .text_xs()
                .text_color(t.text_primary)
                .child((*p).to_string()),
        );
    }
    box_div
}

/// Autocomplete suggestion popup (`CompleterMenu`) for `LineEdit` / `EditableComboBox`.
pub fn completer_menu(
    t: FluentTheme,
    id_prefix: &'static str,
    suggestions: &[String],
    active_index: Option<usize>,
    on_pick: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Rc::new(on_pick);
    let mut box_div = div()
        .w_full()
        .p(px(4.0))
        .rounded(px(7.0))
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(2.0));
    if suggestions.is_empty() {
        return box_div.child(
            div()
                .px(px(10.0))
                .py(px(6.0))
                .text_xs()
                .text_color(t.text_muted)
                .child("No matches"),
        );
    }
    for (idx, item) in suggestions.iter().enumerate() {
        let active = active_index == Some(idx);
        let val = item.clone();
        let cb_c = Rc::clone(&cb);
        box_div = box_div.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-cmp-{idx}")))
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(4.0))
                .text_xs()
                .cursor_pointer()
                .when(active, |d| d.bg(t.bg_control_hover).text_color(t.accent))
                .when(!active, |d| {
                    d.text_color(t.text_primary)
                        .hover(move |s| s.bg(t.bg_control_hover))
                })
                .child(item.clone())
                .on_click(move |_, win, cx| cb_c(&val, win, cx)),
        );
    }
    box_div
}

/// Standard Cut / Copy / Paste / Select All context menu (`LineEditMenu` / `TextEditMenu`).
pub fn line_edit_menu(
    t: FluentTheme,
    id_prefix: &'static str,
    can_edit: bool,
    on_action: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let mut actions = Vec::new();
    if can_edit {
        actions.push(
            MenuAction::item("undo", "Undo")
                .with_icon("undo")
                .with_shortcut("Ctrl+Z"),
        );
        actions.push(
            MenuAction::item("redo", "Redo")
                .with_icon("redo")
                .with_shortcut("Ctrl+Y")
                .separator_after(),
        );
        actions.push(
            MenuAction::item("cut", "Cut")
                .with_icon("cut")
                .with_shortcut("Ctrl+X"),
        );
    }
    actions.push(
        MenuAction::item("copy", "Copy")
            .with_icon("copy")
            .with_shortcut("Ctrl+C"),
    );
    if can_edit {
        actions.push(
            MenuAction::item("paste", "Paste")
                .with_icon("paste")
                .with_shortcut("Ctrl+V"),
        );
    }
    actions.push(MenuAction::item("select_all", "Select all").with_shortcut("Ctrl+A"));
    round_menu(t, id_prefix, &actions, on_action)
}

/// Segmented numeric/verification code display cells with active slot highlight.
pub fn pin_box(
    t: FluentTheme,
    id_prefix: &'static str,
    digits: &str,
    length: usize,
    masked: bool,
    on_slot_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> Div {
    let chars: Vec<char> = digits.chars().collect();
    let active_idx = chars.len().min(length.saturating_sub(1));
    let cb = Rc::new(on_slot_click);
    let mut row = div().flex().items_center().gap(px(8.0));
    for i in 0..length.max(1) {
        let ch = chars.get(i).copied();
        let focused = i == active_idx;
        let cb_c = Rc::clone(&cb);
        let text = match ch {
            Some(_) if masked => "•".to_string(),
            Some(c) => c.to_string(),
            None => String::new(),
        };
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-pin-{i}")))
                .w(px(36.0))
                .h(px(40.0))
                .rounded(px(6.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(if focused { t.accent } else { t.border_control })
                .flex()
                .items_center()
                .justify_center()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .cursor_pointer()
                .hover(move |s| s.border_color(t.accent))
                .child(text)
                .on_click(move |_, w, cx| cb_c(&i, w, cx)),
        );
    }
    row
}
