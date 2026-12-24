# Setting Cards & Skins

`gpui_fluent_widgets::components::settings`

## Exports

- `setting_card(t, icon_name, title, subtitle, control)`
- `setting_card_group(t, title, cards)`
- `switch_setting_card(t, id, icon, title, subtitle, on, on_toggle)`
- `range_setting_card(t, id, icon, title, subtitle, normalized_value, display_value, on_change)`
- `push_setting_card(t, id, icon, title, subtitle, button_label, primary, on_click)`
- `hyperlink_card(t, id, icon, title, subtitle, link_text, url)`
- `color_setting_card(t, id, icon, title, subtitle, color, on_click)`
- `combo_box_setting_card(t, id, icon, title, subtitle, selected_label, is_open, on_click)`
- `folder_list_setting_card(t, id_prefix, icon, title, subtitle, expanded, folders, on_toggle, on_add, on_remove)`
- `custom_color_setting_card(t, id_prefix, icon, title, subtitle, use_custom, custom_color, on_toggle_mode, on_pick_color)`
- `expand_setting_card(t, id, icon, title, subtitle, expanded, header_control, body, on_toggle)`
- `options_setting_card(t, id_prefix, icon, title, subtitle, expanded, options, selected_id, on_toggle, on_select)`
- `skin_card(t, skin, selected, on_click)`
- `custom_skin_card(t, id, label, on_click)`

## Usage

```rust
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// Place floating dropdown directly inside `setting_card` via `anchored_popover`
setting_card(
    t,
    "globe",
    "Language",
    "Choose interface language",
    anchored_popover(
        div()
            .id("lang-trig")
            .w(px(190.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.toggle_popover(ActivePopover::SettingCombo);
                cx.notify();
            }))
            .child(combo_trigger(t, this.lang.clone(), this.is_open(ActivePopover::SettingCombo))),
        this.is_open(ActivePopover::SettingCombo),
        PopoverPlacement::BottomEnd,
        4.0,
        floating_dropdown(t, options, cx.listener(|this, id: &String, _, cx| {
            this.lang = id.clone();
            this.close_popovers();
            cx.notify();
        })),
    ),
)
```

## Notes

- Prefer wrapping `combo_trigger` in [`anchored_popover`](popover.md) (`PopoverPlacement::BottomEnd`) inside `setting_card` so dropdowns float cleanly without shifting cards below.
- See [`theming_utilities.md`](theming_utilities.md) for switching between the 16 built-in `FluentSkinSet` skins.
