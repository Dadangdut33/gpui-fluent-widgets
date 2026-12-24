# Menus & Command Bars

`gpui_fluent_widgets::components::menus`

## Exports

- `MenuIndicatorType`: `None`, `Check`, `Radio`
- `MenuAction` (`item(id, label)`, `.with_icon(...)`, `.with_shortcut(...)`, `.checkable(checked, indicator)`, `.separator_after()`, `.with_submenu(...)`, `.with_children(...)`)
- `round_menu(t, id_prefix, actions, on_select)`
- `round_menu_with_submenus(t, id_prefix, actions, open_submenu_id, on_select)`
- `CommandItem` (`id`, `label`, `icon`, `primary`)
- `command_bar(t, id_prefix, items, show_overflow, on_action)`
- `command_bar_view(t, id_prefix, items, overflow_actions, overflow_open, on_action)`

## Usage

```rust
use gpui::*;
use gpui_fluent_widgets::prelude::*;

let actions = vec![
    MenuAction::item("copy", "Copy").with_icon("copy").with_shortcut("Ctrl+C"),
    MenuAction::item("wrap", "Word wrap").checkable(this.wrap, MenuIndicatorType::Check),
    MenuAction::item("export", "Export")
        .with_icon("export")
        .with_children(vec![
            MenuAction::item("exp-srt", "SRT"),
            MenuAction::item("exp-vtt", "WebVTT"),
        ]),
];

anchored_popover(
    push_button(t, "menu-btn", "Actions", ButtonVariant::Standard, cx.listener(|this, _, _, cx| {
        this.toggle_popover(ActivePopover::RoundMenu);
        cx.notify();
    })),
    this.is_open(ActivePopover::RoundMenu),
    PopoverPlacement::BottomStart,
    4.0,
    round_menu_with_submenus(
        t,
        "ctx-menu",
        &actions,
        this.open_submenu.as_deref(),
        cx.listener(|this, id: &String, _, cx| {
            this.handle_menu_action(id);
            cx.notify();
        }),
    ),
)
```

## Notes

- Always float `round_menu`, `round_menu_with_submenus`, and `command_bar` overflow panels via [`anchored_popover`](popover.md) rather than inserting them inline.
- `command_bar` emits `"__more__"` when the overflow button is clicked.
