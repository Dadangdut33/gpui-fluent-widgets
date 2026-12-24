# Buttons

`gpui_fluent_widgets::components::buttons`

![PushButton & Variants](../screenshots/inputs-buttons.png)

## Exports

- `ButtonVariant`: `Standard`, `Primary`, `Danger`, `Outlined`, `Filled`
- `fluent_btn`, `push_button`, `round_push_button`, `round_tool_button`, `transparent_push_button`, `transparent_tool_button`, `hyperlink_button`, `toggle_push_button`, `toggle_tool_button`, `pill_push_button`, `pill_tool_button`, `dropdown_push_button`, `dropdown_tool_button`, `split_push_button`, `split_tool_button`, `radio_button`, `progress_button`, `chip`, `tag`, `guarded_btn`

## Usage

```rust
group_layout()
    .gap(SpacingSize::Sm)
    .child(push_button(t, "save", "Save", ButtonVariant::Primary, on_save))
    .child(push_button(t, "cancel", "Cancel", ButtonVariant::Standard, on_cancel))
    .child(push_button(t, "del", "Delete", ButtonVariant::Danger, on_delete))
    .child(split_push_button(t, "sp-main", "sp-drop", "Run", false, on_run, on_menu))
    .build()
```
