use super::flags::language_flag_badge;
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::sync::Arc;

/// Generic dropdown item descriptor reusable across ComboBoxes and popup menus (`ComboItem`).
#[derive(Debug, Clone)]
pub struct DropdownOption {
    pub id: String,
    pub label: String,
    pub subtitle: Option<String>,
    pub icon: Option<&'static str>,
    pub flag_code: Option<String>,
    pub selected: bool,
}

impl DropdownOption {
    pub fn simple(id: impl Into<String>, label: impl Into<String>, selected: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            icon: None,
            flag_code: None,
            selected,
        }
    }

    pub fn with_icon(
        id: impl Into<String>,
        label: impl Into<String>,
        icon: &'static str,
        selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            icon: Some(icon),
            flag_code: None,
            selected,
        }
    }

    pub fn with_flag(
        id: impl Into<String>,
        label: impl Into<String>,
        flag_code: impl Into<String>,
        selected: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            subtitle: None,
            icon: None,
            flag_code: Some(flag_code.into()),
            selected,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

/// Real Windows 11 Fluent ComboBox trigger button (`ComboBox`) with optional leading visual.
pub fn combo_trigger_with_leading(
    t: FluentTheme,
    label: impl Into<SharedString>,
    is_open: bool,
    leading: Option<AnyElement>,
) -> Div {
    div()
        .h(px(30.0))
        .px(px(10.0))
        .rounded(px(5.0))
        .bg(t.bg_control)
        .border_1()
        .border_color(if is_open { t.accent } else { t.border_control })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .cursor_pointer()
        .hover(move |s| s.bg(t.bg_control_hover))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.0))
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .when_some(leading, |d, el| d.child(el))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_primary)
                        .truncate()
                        .child(label.into()),
                ),
        )
        .child(fluent_icon("chevron-down", 12.0, t.text_secondary))
}

pub fn combo_trigger(t: FluentTheme, label: impl Into<SharedString>, is_open: bool) -> Div {
    combo_trigger_with_leading(t, label, is_open, None)
}

pub fn combo_trigger_with_flag(
    t: FluentTheme,
    code: &str,
    label: impl Into<SharedString>,
    is_open: bool,
) -> Div {
    combo_trigger_with_leading(
        t,
        label,
        is_open,
        Some(language_flag_badge(code, t).into_any_element()),
    )
}

/// Filters `(id, label)` option pairs by case-insensitive substring query.
pub fn filter_dropdown_options(
    options: &[(&str, &str)],
    query: &str,
    selected_id: &str,
) -> Vec<(String, String, bool)> {
    let q = query.trim().to_lowercase();
    options
        .iter()
        .filter(|(id, label)| {
            q.is_empty() || label.to_lowercase().contains(&q) || id.to_lowercase().contains(&q)
        })
        .map(|(id, label)| ((*id).to_string(), (*label).to_string(), *id == selected_id))
        .collect()
}

/// Floating popup menu container matching WinUI 3 Flyout / ComboBox dropdowns.
pub fn floating_dropdown(
    t: FluentTheme,
    items: Vec<(String, String, bool)>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    searchable_floating_dropdown(t, None, items, on_select)
}

/// Searchable ComboBox popup container where the search box lives INSIDE the popover
/// above a scrollable, filtered list of options.
pub fn searchable_floating_dropdown(
    t: FluentTheme,
    search_slot: Option<AnyElement>,
    items: Vec<(String, String, bool)>,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let cb = Arc::new(on_select);
    let mut box_div = div()
        .w_full()
        .bg(t.bg_popup)
        .border_1()
        .border_color(t.border_control)
        .rounded(px(8.0))
        .p(px(6.0))
        .flex()
        .flex_col()
        .gap(px(4.0));

    if let Some(slot) = search_slot {
        box_div = box_div.child(
            div()
                .pb(px(4.0))
                .border_b_1()
                .border_color(t.border_subtle)
                .child(slot),
        );
    }

    let mut list = div()
        .id("searchable-dd-list")
        .w_full()
        .max_h(px(220.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(2.0));
    if items.is_empty() {
        list = list.child(
            div()
                .px(px(10.0))
                .py(px(10.0))
                .text_xs()
                .text_color(t.text_muted)
                .flex()
                .items_center()
                .justify_center()
                .child("No matching options"),
        );
    } else {
        for (idx, (id, label, selected)) in items.into_iter().enumerate() {
            let cb_c = cb.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("dd-item-{idx}-{id}")))
                    .relative()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .text_xs()
                    .when(selected, |d| {
                        d.bg(t.bg_control_hover)
                            .text_color(t.text_primary)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(
                                div()
                                    .absolute()
                                    .left(px(2.0))
                                    .top(px(6.0))
                                    .bottom(px(6.0))
                                    .w(px(3.0))
                                    .rounded(px(2.0))
                                    .bg(t.accent),
                            )
                    })
                    .when(!selected, |d| {
                        d.text_color(t.text_secondary)
                            .hover(move |s| s.bg(t.bg_control).text_color(t.text_primary))
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        cb_c(&id, window, cx);
                    })
                    .child(div().pl(px(4.0)).truncate().child(label))
                    .when(selected, |d| d.child(fluent_icon("check", 12.0, t.accent))),
            );
        }
    }
    box_div.child(list)
}

/// Complete popover-search ComboBox trigger (`SearchableComboBox`) where search happens inside
/// the popup window rather than inline in the trigger.
pub fn searchable_combo_box_trigger(
    t: FluentTheme,
    id: impl Into<ElementId>,
    selected_label: impl Into<SharedString>,
    is_open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .on_click(on_toggle)
        .child(combo_trigger_with_leading(
            t,
            selected_label,
            is_open,
            Some(fluent_icon("search", 12.0, t.text_muted).into_any_element()),
        ))
}

/// Editable combo box pairing a text input element with a dropdown trigger chevron (`EditableComboBox`).
pub fn editable_combo_box(
    t: FluentTheme,
    id_drop: impl Into<ElementId>,
    input: impl IntoElement,
    on_toggle_drop: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .h(px(30.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(t.border_control)
        .flex()
        .items_center()
        .overflow_hidden()
        .child(div().flex_1().min_w(px(0.0)).child(input))
        .child(
            div()
                .id(id_drop)
                .w(px(28.0))
                .h_full()
                .border_l_1()
                .border_color(t.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(t.bg_control_hover))
                .child(fluent_icon("chevron-down", 12.0, t.text_secondary))
                .on_click(on_toggle_drop),
        )
}
