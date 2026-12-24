//! Full Fluent Combobox component suite styled with Windows 11 Fluent Design:
//! - [`fluent_pill`] / [`pill_group`] (`Pill`, `PillGroup`)
//! - [`pills_input`] (`PillsInput`)
//! - [`combobox_dropdown`] / [`combobox_options_list`] (`Combobox` low-level primitive)
//! - [`combobox_popover_trigger`] / [`combobox_popover_dropdown`] (`ComboboxPopover`)
//! - [`fluent_select_trigger`] / [`fluent_select_dropdown`] (`Select`)
//! - [`fluent_autocomplete`] / [`fluent_autocomplete_dropdown`] (`Autocomplete` with debounce & async loading)
//! - [`fluent_multi_select`] / [`fluent_multi_select_dropdown`] (`MultiSelect`)
//! - [`fluent_tags_input`] / [`fluent_tags_input_dropdown`] (`TagsInput`)
//! - [`fluent_cascader_trigger`] / [`fluent_cascader_dropdown`] (`Cascader`)
//! - [`fluent_tree_select_trigger`] / [`fluent_tree_select_dropdown`] (`TreeSelect`)

mod autocomplete;
mod cascader;
mod dropdown;
mod multi_select;
mod pill;
mod select;
mod tags;
mod tree_select;

pub use autocomplete::{
    AutocompleteConfig, fluent_autocomplete, fluent_autocomplete_dropdown,
};
pub use cascader::{
    CascaderConfig, CascaderNode, CascaderState, fluent_cascader_dropdown, fluent_cascader_trigger,
};
pub use dropdown::{
    CheckIconPosition, ComboboxOption, ComboboxState, combobox_chevron, combobox_dropdown,
    combobox_empty, combobox_footer, combobox_header, combobox_options_list, combobox_search_slot,
};
pub use multi_select::{MultiSelectConfig, fluent_multi_select, fluent_multi_select_dropdown};
pub use pill::{PillSize, PillVariant, PillsInputConfig, fluent_pill, pill_group, pills_input};
pub use select::{
    SelectConfig, combobox_popover_dropdown, combobox_popover_trigger, fluent_select_dropdown,
    fluent_select_trigger,
};
pub use tags::{TagsInputConfig, fluent_tags_input, fluent_tags_input_dropdown};
pub use tree_select::{
    TreeSelectConfig, TreeSelectNode, TreeSelectState, fluent_tree_select_dropdown,
    fluent_tree_select_trigger,
};
