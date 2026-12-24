# Combobox Suite

`gpui_fluent_widgets::components::combobox_kit` and `combo_box`

![Fluent Combobox Suite](../screenshots/combobox.png)

## Exports (`combobox_kit`)

- **Shared Primitives:** `ComboboxOption`, `ComboboxState`, `CheckIconPosition`, `combobox_dropdown`, `combobox_options_list`, `combobox_header`, `combobox_footer`, `combobox_search_slot`, `combobox_chevron`, `PopoverWidth` (`Target`, `Auto`, `Px(f32)`, `MatchAnchor`)
- **Autocomplete:** `AutocompleteConfig` (debounced async search, loading ring, limit, `popover_width`), `fluent_autocomplete`, `fluent_autocomplete_dropdown`
- **Cascader:** `CascaderNode`, `CascaderState`, `CascaderConfig`, `fluent_cascader_trigger`, `fluent_cascader_dropdown`
- **ComboboxPopover:** `combobox_popover_trigger`, `combobox_popover_dropdown` (search input hosted inside the dropdown popup)
- **MultiSelect:** `MultiSelectConfig`, `fluent_multi_select`, `fluent_multi_select_dropdown`
- **Pill & PillsInput:** `PillSize`, `PillVariant`, `fluent_pill`, `pill_group`, `PillsInputConfig`, `pills_input`
- **Select:** `SelectConfig`, `fluent_select_trigger`, `fluent_select_dropdown`
- **TagsInput:** `TagsInputConfig` (label, description, error, max_tags, duplicates, split chars, suggestions), `fluent_tags_input`, `fluent_tags_input_dropdown`
- **TreeSelect:** `TreeSelectNode`, `TreeSelectState`, `TreeSelectConfig`, `fluent_tree_select_trigger`, `fluent_tree_select_dropdown`
- **Classic Helpers (`combo_box`):** `DropdownOption`, `combo_trigger`, `combo_trigger_with_flag`, `floating_dropdown`, `searchable_floating_dropdown`, `editable_combo_box`

## Configurable Popover Width

Every combobox config supports `PopoverWidth`:

```rust
// Follow trigger width (default — accurately measured via layout-transparent `popover_anchor`)
PopoverWidth::Target

// Size naturally to dropdown content
PopoverWidth::Auto

// Custom fixed width in pixels
PopoverWidth::Px(440.0)

// Match the painted width of another component registered with `popover_anchor`
PopoverWidth::match_anchor("toolbar-container", 480.0)
```

Resolve width when opening via `PopupWindowManager`:

```rust
let (w, fit_w) = self.select_cfg
    .popover_width
    .resolve(&self.popups.anchors, "my-select", 260.0);
```
