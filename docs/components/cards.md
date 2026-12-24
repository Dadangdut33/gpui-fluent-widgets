# Cards & Badges

`gpui_fluent_widgets::components::cards`

## Exports

- `group_box(t)` — standard card surface
- `card_widget(t, id, on_click)` — clickable card with hover elevation
- `simple_card_widget(t)` — static panel
- `elevated_card_widget(t)` — shadowed card increasing elevation on hover
- `card_separator(t)` — hairline interior divider
- `header_card_widget(t, title, body)` — header bar + body padding
- `group_header_card_widget(t, title, header_action, rows)` — grouped rows with hairline dividers
- `badge(bg_color, fg_color, label)` — pill status tag
- `section_label(t, text)` — uppercase muted group heading

## Usage

```rust
header_card_widget(
    t,
    "Display Settings",
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(body_label(t, "Configure window opacity and scale.")),
)
```
