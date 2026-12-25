use super::dropdown::{
    CheckIconPosition, ComboboxOption, combobox_chevron, combobox_dropdown, combobox_footer,
    combobox_options_list,
};
use super::pill::{PillSize, PillVariant, PillsInputConfig, fluent_pill, pills_input};
use crate::common::theme::FluentTheme;
use crate::components::overlays::PopoverWidth;
use gpui::*;
use std::rc::Rc;

/// Configuration for [`fluent_multi_select`] and [`fluent_multi_select_dropdown`].
#[derive(Debug, Clone)]
pub struct MultiSelectConfig {
    pub placeholder: SharedString,
    pub max_values: Option<usize>,
    pub hide_picked_options: bool,
    pub searchable: bool,
    pub clearable: bool,
    pub disabled: bool,
    pub pill_variant: PillVariant,
    /// Popover dropdown width policy (defaults to [`PopoverWidth::Target`] to match the trigger).
    pub popover_width: PopoverWidth,
}

impl Default for MultiSelectConfig {
    fn default() -> Self {
        Self {
            placeholder: "Pick values...".into(),
            max_values: None,
            hide_picked_options: false,
            searchable: true,
            clearable: true,
            disabled: false,
            pill_variant: PillVariant::Subtle,
            popover_width: PopoverWidth::Target,
        }
    }
}

/// Multi-value selector input displaying selected items as removable [`fluent_pill`] chips.
#[allow(clippy::too_many_arguments)]
pub fn fluent_multi_select(
    t: FluentTheme,
    id_prefix: &'static str,
    selected_values: &[String],
    options: &[ComboboxOption],
    cfg: &MultiSelectConfig,
    is_open: bool,
    search_input: Option<AnyElement>,
    on_toggle_open: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_remove: impl Fn(&String, &mut Window, &mut App) + 'static,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let rm_cb = Rc::new(on_remove);
    let pills: Vec<AnyElement> = selected_values
        .iter()
        .enumerate()
        .map(|(idx, val)| {
            let lbl = options
                .iter()
                .find(|o| &o.value == val)
                .map(|o| o.label.clone())
                .unwrap_or_else(|| val.clone());
            let v_clone = val.clone();
            let rm_c = Rc::clone(&rm_cb);
            fluent_pill(
                t,
                SharedString::from(format!("{id_prefix}-ms-pill-{idx}")),
                lbl,
                PillSize::Sm,
                cfg.pill_variant,
                cfg.disabled,
                true,
                Some(Box::new(move |_, win, cx| rm_c(&v_clone, win, cx))),
            )
            .into_any_element()
        })
        .collect();

    let inline_slot = if cfg.searchable {
        search_input
    } else if pills.is_empty() {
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

    let mut pi_cfg = PillsInputConfig::new();
    pi_cfg.disabled = cfg.disabled;
    pi_cfg.is_open = is_open;
    pi_cfg.clearable = cfg.clearable;
    pi_cfg.has_value = !selected_values.is_empty();

    div()
        .w_full()
        .on_mouse_down(MouseButton::Left, on_toggle_open)
        .child(pills_input(
            t,
            id_prefix,
            &pi_cfg,
            pills,
            inline_slot,
            None,
            Some(combobox_chevron(t, is_open).into_any_element()),
            on_clear,
        ))
}

/// Dropdown for [`fluent_multi_select`].
#[allow(clippy::too_many_arguments)]
pub fn fluent_multi_select_dropdown(
    t: FluentTheme,
    id_prefix: &'static str,
    options: &[ComboboxOption],
    selected_values: &[String],
    query: &str,
    cfg: &MultiSelectConfig,
    on_toggle_value: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let q = query.trim().to_lowercase();
    let max_reached = cfg
        .max_values
        .is_some_and(|max| selected_values.len() >= max);

    let filtered: Vec<ComboboxOption> = options
        .iter()
        .filter(|o| {
            if cfg.hide_picked_options && selected_values.iter().any(|v| v == &o.value) {
                return false;
            }
            q.is_empty()
                || o.label.to_lowercase().contains(&q)
                || o.value.to_lowercase().contains(&q)
        })
        .map(|o| {
            let mut copy = o.clone();
            if max_reached && !selected_values.iter().any(|v| v == &o.value) {
                copy.disabled = true;
            }
            copy
        })
        .collect();

    let footer = cfg.max_values.map(|max| {
        combobox_footer(t, format!("Selected {} / {max} max", selected_values.len()))
            .into_any_element()
    });

    combobox_dropdown(
        t,
        None,
        None,
        combobox_options_list(
            t,
            id_prefix,
            &filtered,
            selected_values,
            None,
            CheckIconPosition::Left,
            220.0,
            if cfg.hide_picked_options && selected_values.len() == options.len() {
                "All options selected"
            } else {
                "Nothing found"
            },
            on_toggle_value,
        ),
        footer,
    )
}
