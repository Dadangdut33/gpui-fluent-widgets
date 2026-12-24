# Selection Controls & Filters

`gpui_fluent_widgets::components::selection`

## Exports

- `CheckBoxState`: `Unchecked`, `PartiallyChecked`, `Checked`
- `IndicatorPosition`: `Left`, `Right`
- `fluent_checkbox(t, checked, label)` / `checkbox_state(t, state, disabled, label)`
- `subtitle_checkbox(t, id, checked, title, subtitle, on_toggle)`
- `subtitle_radio_button(t, id, selected, title, subtitle, on_click)`
- `fluent_switch(t, on)` / `switch_button(t, id, on, on_text, off_text, position, on_click)`
- `lite_filter(t, id_prefix, items, selected_ids, on_toggle)`
- `exclusive_lite_filter(t, id_prefix, items, active_id, on_select)`
- `word_limit(t, id, words, description, on_change)`

## Usage

```rust
use gpui_fluent_widgets::prelude::*;

let toggle = switch_button(
    t,
    "auto-save",
    this.auto_save,
    "On",
    "Off",
    IndicatorPosition::Right,
    cx.listener(|this, _, _, cx| {
        this.auto_save = !this.auto_save;
        cx.notify();
    }),
);

let multi_check = div()
    .id("tri-check")
    .on_click(cx.listener(|this, _, _, cx| {
        this.check_state = match this.check_state {
            CheckBoxState::Unchecked => CheckBoxState::PartiallyChecked,
            CheckBoxState::PartiallyChecked => CheckBoxState::Checked,
            CheckBoxState::Checked => CheckBoxState::Unchecked,
        };
        cx.notify();
    }))
    .child(checkbox_state(t, this.check_state, false, "Select all"));

let filter_pills = exclusive_lite_filter(
    t,
    "view-mode",
    &[("all", "All"), ("active", "Active"), ("done", "Done")],
    &this.filter,
    cx.listener(|this, id: &String, _, cx| {
        this.filter = id.clone();
        cx.notify();
    }),
);
```

## Notes

- `word_limit` wraps `fluent_slider`, so wire root drag handlers as documented in [Sliders](sliders.md).
