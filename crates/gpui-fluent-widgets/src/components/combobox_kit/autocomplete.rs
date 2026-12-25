use super::dropdown::{
    CheckIconPosition, ComboboxOption, combobox_dropdown, combobox_options_list,
};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::overlays::PopoverWidth;
use crate::components::status::indeterminate_progress_ring_animated;
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Configuration for [`fluent_autocomplete`] and [`fluent_autocomplete_dropdown`].
#[derive(Debug, Clone)]
pub struct AutocompleteConfig {
    pub limit: usize,
    pub clearable: bool,
    pub select_first_option: bool,
    pub disabled: bool,
    /// Debounce delay in milliseconds before dispatching an async search query.
    pub debounce_ms: u64,
    /// When `true`, shows an inline loading spinner and async loading row inside the dropdown.
    pub loading: bool,
    /// When `true`, displays `options` as pre-filtered async search results instead of local substring filtering.
    pub async_mode: bool,
    /// Popover dropdown width policy (defaults to [`PopoverWidth::Target`] to match the input).
    pub popover_width: PopoverWidth,
}

impl Default for AutocompleteConfig {
    fn default() -> Self {
        Self {
            limit: 6,
            clearable: true,
            select_first_option: true,
            disabled: false,
            debounce_ms: 250,
            loading: false,
            async_mode: false,
            popover_width: PopoverWidth::Target,
        }
    }
}

/// Free-text input shell for `<Autocomplete>` with optional async loading indicator and clear button.
pub fn fluent_autocomplete(
    t: FluentTheme,
    id_clear: impl Into<ElementId>,
    input: impl IntoElement,
    has_text: bool,
    is_open: bool,
    cfg: &AutocompleteConfig,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    div()
        .w_full()
        .h(px(32.0))
        .px(px(8.0))
        .rounded(px(5.0))
        .bg(t.bg_input)
        .border_1()
        .border_color(if is_open { t.accent } else { t.border_control })
        .flex()
        .items_center()
        .gap(px(6.0))
        .when(cfg.disabled, |d| d.opacity(0.5))
        .child(fluent_icon("search", 12.0, t.text_muted))
        .child(div().flex_1().min_w(px(0.0)).child(input))
        .when(cfg.loading, |d| {
            d.child(indeterminate_progress_ring_animated(
                t,
                "ac-input-spinner",
                true,
                14.0,
                2.0,
            ))
        })
        .when(cfg.clearable && has_text && !cfg.disabled, |d| {
            d.when_some(on_clear, |d, clr| {
                d.child(
                    div()
                        .id(id_clear)
                        .w(px(18.0))
                        .h(px(18.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.bg_control_hover))
                        .child(fluent_icon("close", 10.0, t.text_muted))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(move |ev, win, cx| {
                            cx.stop_propagation();
                            clr(ev, win, cx);
                        }),
                )
            })
        })
}

/// Filtered (or async-fetched) suggestions popup body for `<Autocomplete>`.
pub fn fluent_autocomplete_dropdown(
    t: FluentTheme,
    id_prefix: &'static str,
    options: &[ComboboxOption],
    query: &str,
    cfg: &AutocompleteConfig,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    if cfg.loading {
        let loading_body =
            div()
                .w_full()
                .px(px(12.0))
                .py(px(14.0))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(indeterminate_progress_ring_animated(
                    t,
                    SharedString::from(format!("{id_prefix}-ac-dd-spin")),
                    true,
                    14.0,
                    2.0,
                ))
                .child(div().text_xs().text_color(t.text_muted).child(
                    if query.trim().is_empty() {
                        "Loading suggestions...".to_string()
                    } else {
                        format!("Searching \"{}\"...", query.trim())
                    },
                ));
        return combobox_dropdown(t, None, None, loading_body, None);
    }

    let q = query.trim().to_lowercase();
    let filtered: Vec<ComboboxOption> = if cfg.async_mode {
        options.iter().take(cfg.limit.max(1)).cloned().collect()
    } else {
        options
            .iter()
            .filter(|o| q.is_empty() || o.label.to_lowercase().contains(&q))
            .take(cfg.limit.max(1))
            .cloned()
            .collect()
    };
    let active_idx = if cfg.select_first_option && !filtered.is_empty() {
        Some(0)
    } else {
        None
    };

    combobox_dropdown(
        t,
        None,
        None,
        combobox_options_list(
            t,
            id_prefix,
            &filtered,
            &[],
            active_idx,
            CheckIconPosition::Right,
            210.0,
            "No suggestions found",
            on_select,
        ),
        None,
    )
}
