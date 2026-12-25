use super::dropdown::{
    CheckIconPosition, ComboboxOption, combobox_chevron, combobox_dropdown, combobox_footer,
    combobox_header, combobox_options_list, combobox_search_slot,
};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::overlays::PopoverWidth;
use gpui::prelude::FluentBuilder;
use gpui::*;

// ---------------------------------------------------------------------------
// ComboboxPopover
// ---------------------------------------------------------------------------

/// Trigger button for [`combobox_popover_dropdown`] (`ComboboxPopover`).
#[allow(clippy::too_many_arguments)]
pub fn combobox_popover_trigger(
    t: FluentTheme,
    id: impl Into<ElementId>,
    label: Option<&str>,
    placeholder: &str,
    is_open: bool,
    clearable: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let has_val = label.is_some();
    let display = label.unwrap_or(placeholder).to_string();
    let id_el = id.into();

    div().w_full().child(
        div()
            .id(id_el)
            .w_full()
            .h(px(32.0))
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
            .on_click(on_toggle)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .flex_1()
                    .min_w(px(0.0))
                    .child(fluent_icon("search", 12.0, t.text_muted))
                    .child(
                        div()
                            .text_xs()
                            .text_color(if has_val {
                                t.text_primary
                            } else {
                                t.text_muted
                            })
                            .truncate()
                            .child(display),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .when(clearable && has_val, |d| {
                        d.when_some(on_clear, |d, clr| {
                            d.child(
                                div()
                                    .id("cbpop-clear")
                                    .w(px(18.0))
                                    .h(px(18.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(move |s| s.bg(t.bg_control))
                                    .child(fluent_icon("close", 10.0, t.text_muted))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .on_click(move |ev, win, cx| {
                                        cx.stop_propagation();
                                        clr(ev, win, cx);
                                    }),
                            )
                        })
                    })
                    .child(combobox_chevron(t, is_open)),
            ),
    )
}

/// Popover body for `ComboboxPopover` hosting a live search input inside the dropdown window.
#[allow(clippy::too_many_arguments)]
pub fn combobox_popover_dropdown(
    t: FluentTheme,
    id_prefix: &'static str,
    search_input: impl IntoElement,
    options: &[ComboboxOption],
    query: &str,
    selected: Option<&str>,
    header_text: Option<&str>,
    footer_text: Option<&str>,
    check_pos: CheckIconPosition,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let q = query.trim().to_lowercase();
    let filtered: Vec<ComboboxOption> = options
        .iter()
        .filter(|o| {
            q.is_empty()
                || o.label.to_lowercase().contains(&q)
                || o.value.to_lowercase().contains(&q)
                || o.description
                    .as_deref()
                    .is_some_and(|d| d.to_lowercase().contains(&q))
        })
        .cloned()
        .collect();
    let sel_vec: Vec<String> = selected.map(|s| vec![s.to_string()]).unwrap_or_default();

    combobox_dropdown(
        t,
        Some(combobox_search_slot(t, search_input).into_any_element()),
        header_text.map(|h| combobox_header(t, h.to_string()).into_any_element()),
        combobox_options_list(
            t,
            id_prefix,
            &filtered,
            &sel_vec,
            None,
            check_pos,
            210.0,
            "Nothing found",
            on_select,
        ),
        footer_text.map(|f| combobox_footer(t, f.to_string()).into_any_element()),
    )
}

// ---------------------------------------------------------------------------
// Select
// ---------------------------------------------------------------------------

/// Configuration for [`fluent_select_trigger`] and [`fluent_select_dropdown`].
#[derive(Debug, Clone)]
pub struct SelectConfig {
    pub placeholder: SharedString,
    pub searchable: bool,
    pub clearable: bool,
    pub allow_deselect: bool,
    pub disabled: bool,
    pub check_pos: CheckIconPosition,
    pub nothing_found: SharedString,
    /// Popover dropdown width policy (defaults to [`PopoverWidth::Target`] to match the trigger).
    pub popover_width: PopoverWidth,
}

impl Default for SelectConfig {
    fn default() -> Self {
        Self {
            placeholder: "Pick a value".into(),
            searchable: false,
            clearable: true,
            allow_deselect: true,
            disabled: false,
            check_pos: CheckIconPosition::Left,
            nothing_found: "Nothing found...".into(),
            popover_width: PopoverWidth::Target,
        }
    }
}

/// Trigger input for `<Select>`.
#[allow(clippy::too_many_arguments)]
pub fn fluent_select_trigger(
    t: FluentTheme,
    id: impl Into<ElementId>,
    selected_label: Option<&str>,
    cfg: &SelectConfig,
    is_open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let has_val = selected_label.is_some();
    let text = selected_label
        .map(ToString::to_string)
        .unwrap_or_else(|| cfg.placeholder.to_string());

    div().w_full().child(
        div()
            .id(id)
            .w_full()
            .h(px(32.0))
            .px(px(10.0))
            .rounded(px(5.0))
            .bg(t.bg_input)
            .border_1()
            .border_color(if is_open { t.accent } else { t.border_control })
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .when(cfg.disabled, |d| d.opacity(0.5).cursor_not_allowed())
            .when(!cfg.disabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover))
                    .on_click(on_toggle)
            })
            .child(
                div()
                    .text_xs()
                    .text_color(if has_val {
                        t.text_primary
                    } else {
                        t.text_muted
                    })
                    .truncate()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(text),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .when(cfg.clearable && has_val && !cfg.disabled, |d| {
                        d.when_some(on_clear, |d, clr| {
                            d.child(
                                div()
                                    .id("select-clear-btn")
                                    .w(px(18.0))
                                    .h(px(18.0))
                                    .rounded(px(4.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(move |s| s.bg(t.bg_control))
                                    .child(fluent_icon("close", 10.0, t.text_muted))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .on_click(move |ev, win, cx| {
                                        cx.stop_propagation();
                                        clr(ev, win, cx);
                                    }),
                            )
                        })
                    })
                    .child(combobox_chevron(t, is_open)),
            ),
    )
}

/// Dropdown body for `<Select>`.
#[allow(clippy::too_many_arguments)]
pub fn fluent_select_dropdown(
    t: FluentTheme,
    id_prefix: &'static str,
    options: &[ComboboxOption],
    selected: Option<&str>,
    cfg: &SelectConfig,
    search_slot: Option<AnyElement>,
    query: &str,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let q = query.trim().to_lowercase();
    let filtered: Vec<ComboboxOption> = if cfg.searchable && !q.is_empty() {
        options
            .iter()
            .filter(|o| o.label.to_lowercase().contains(&q) || o.value.to_lowercase().contains(&q))
            .cloned()
            .collect()
    } else {
        options.to_vec()
    };
    let sel_vec: Vec<String> = selected.map(|s| vec![s.to_string()]).unwrap_or_default();

    combobox_dropdown(
        t,
        if cfg.searchable {
            search_slot.map(|s| combobox_search_slot(t, s).into_any_element())
        } else {
            None
        },
        None,
        combobox_options_list(
            t,
            id_prefix,
            &filtered,
            &sel_vec,
            None,
            cfg.check_pos,
            220.0,
            cfg.nothing_found.as_ref(),
            on_select,
        ),
        None,
    )
}
