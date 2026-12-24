# Translucent Material Surfaces

`gpui_fluent_widgets::components::material`

## Exports

- `AcrylicBrush` (`tint_color`, `opacity`, `border_opacity`, `AcrylicBrush::from_theme(t)`)
- `acrylic_widget(t, brush, content)`
- `acrylic_flyout(t, content)`
- `acrylic_control(t, content)`
- `acrylic_menu(t, id_prefix, actions, on_select)`
- `acrylic_combo_box(t, label, is_open)`
- `acrylic_line_edit(t, leading_icon, input, trailing)`
- `acrylic_search_line_edit(t, id_clear, has_text, input, on_clear)`
- `acrylic_tool_tip(t, text)`

## Usage

```rust
use gpui::*;
use gpui_fluent_widgets::prelude::*;

let panel = acrylic_flyout(
    t,
    div()
        .text_xs()
        .text_color(t.text_primary)
        .child("Translucent overlay surface"),
);

let tip = acrylic_tool_tip(t, "Copy shortcut: Ctrl+C");
```

## Notes

- All acrylic helpers derive alpha-blended tints and subtle borders automatically from `FluentTheme` in both Dark and Light modes.
- True OS-level window backdrop blur (Windows Mica / macOS vibrancy) is supplied by the host application window setup.
