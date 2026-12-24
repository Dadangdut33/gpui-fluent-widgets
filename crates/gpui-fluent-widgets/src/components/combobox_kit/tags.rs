use super::dropdown::{
    CheckIconPosition, ComboboxOption, combobox_dropdown, combobox_header, combobox_options_list,
};
use super::pill::{PillSize, PillVariant, PillsInputConfig, fluent_pill, pills_input};
use crate::common::icons::fluent_icon;
use crate::common::theme::FluentTheme;
use crate::components::overlays::PopoverWidth;
use gpui::*;
use std::rc::Rc;

/// Configuration for [`fluent_tags_input`] and [`fluent_tags_input_dropdown`].
#[derive(Debug, Clone)]
pub struct TagsInputConfig {
    pub label: Option<SharedString>,
    pub description: Option<SharedString>,
    pub error: Option<SharedString>,
    pub max_tags: Option<usize>,
    pub allow_duplicates: bool,
    pub clearable: bool,
    pub disabled: bool,
    pub split_chars: &'static [char],
    pub pill_variant: PillVariant,
    /// Popover dropdown width policy (defaults to [`PopoverWidth::Target`] to match the input).
    pub popover_width: PopoverWidth,
}

impl Default for TagsInputConfig {
    fn default() -> Self {
        Self {
            label: None,
            description: None,
            error: None,
            max_tags: None,
            allow_duplicates: false,
            clearable: true,
            disabled: false,
            split_chars: &[',', ';'],
            pill_variant: PillVariant::Default,
            popover_width: PopoverWidth::Target,
        }
    }
}

/// Freeform tag-entry field built on [`pills_input`] + [`fluent_pill`].
#[allow(clippy::too_many_arguments)]
pub fn fluent_tags_input(
    t: FluentTheme,
    id_prefix: &'static str,
    tags: &[String],
    cfg: &TagsInputConfig,
    is_open: bool,
    inline_input: AnyElement,
    on_remove_idx: impl Fn(&usize, &mut Window, &mut App) + 'static,
    on_clear: Option<crate::common::tooltip::ClickHandler>,
) -> Div {
    let rm = Rc::new(on_remove_idx);
    let pills: Vec<AnyElement> = tags
        .iter()
        .enumerate()
        .map(|(idx, tag)| {
            let rm_c = Rc::clone(&rm);
            fluent_pill(
                t,
                SharedString::from(format!("{id_prefix}-tag-rm-{idx}")),
                tag.clone(),
                PillSize::Sm,
                cfg.pill_variant,
                cfg.disabled,
                true,
                Some(Box::new(move |_, win, cx| rm_c(&idx, win, cx))),
            )
            .into_any_element()
        })
        .collect();

    let mut pi_cfg = PillsInputConfig::new();
    pi_cfg.label = cfg.label.clone();
    pi_cfg.description = cfg.description.clone();
    pi_cfg.error = cfg.error.clone();
    pi_cfg.disabled = cfg.disabled;
    pi_cfg.is_open = is_open;
    pi_cfg.clearable = cfg.clearable;
    pi_cfg.has_value = !tags.is_empty();

    let limit_badge = cfg.max_tags.map(|m| {
        div()
            .text_size(px(10.0))
            .text_color(if tags.len() >= m {
                t.warning
            } else {
                t.text_muted
            })
            .child(format!("{}/{m}", tags.len()))
            .into_any_element()
    });

    pills_input(
        t,
        id_prefix,
        &pi_cfg,
        pills,
        Some(inline_input),
        Some(fluent_icon("tag", 12.0, t.text_muted).into_any_element()),
        limit_badge,
        on_clear,
    )
}

/// Optional suggestions popup for [`fluent_tags_input`].
pub fn fluent_tags_input_dropdown(
    t: FluentTheme,
    id_prefix: &'static str,
    suggestions: &[String],
    existing_tags: &[String],
    query: &str,
    cfg: &TagsInputConfig,
    on_pick: impl Fn(&String, &mut Window, &mut App) + 'static,
) -> Div {
    let q = query.trim().to_lowercase();
    let opts: Vec<ComboboxOption> = suggestions
        .iter()
        .filter(|s| {
            (cfg.allow_duplicates || !existing_tags.iter().any(|e| e.eq_ignore_ascii_case(s)))
                && (q.is_empty() || s.to_lowercase().contains(&q))
        })
        .map(|s| ComboboxOption::new(s.clone(), s.clone()))
        .collect();

    combobox_dropdown(
        t,
        None,
        Some(combobox_header(t, "Suggested tags (or press Enter / comma)").into_any_element()),
        combobox_options_list(
            t,
            id_prefix,
            &opts,
            &[],
            None,
            CheckIconPosition::Right,
            180.0,
            "Press Enter to add custom tag",
            on_pick,
        ),
        None,
    )
}
