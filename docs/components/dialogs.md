# Dialogs, Flyouts & TeachingTip

`gpui_fluent_widgets::components::dialogs`

## Exports

- **Blocking Modal Dialogs:** `mask_dialog_base`, `mask_dialog_overlay` (`priority = 100`, `.occlude()` blocks all background pointer/scroll interaction), `message_box_base`, `message_box`, `navigation_dialog`, `folder_list_dialog`
- **Contextual Flyout:** `FlyoutAnimationType`, `flyout_view`, `flyout_view_closable` (compact tail-less action surface)
- **Guided TeachingTip:** `TeachingTipTailPosition` (`Top`, `Bottom`, `Left`, `Right`, `None`, with `.recommended_placement()`), `teaching_tip_view`, `teaching_tip_view_rich` (accent hero header band, step badge, vector beak tail, action footer)
- **Color Pickers:** `color_dialog`, `color_dialog_with_alpha`, `color_palette_popover`

## Pairing `TeachingTip` Tail with Transparent Popup Placement

```rust
let tail = TeachingTipTailPosition::Top;
let opts = PopupWindowOptions {
    placement: tail.recommended_placement(), // PopoverPlacement::Bottom (beak points up at target)
    gap_px: 4.0,
    transparent: true,                       // Alpha-transparent window with zero rectangular DWM shadow
    transparent_padding_px: 12.0,
    surface_bg: None,
    ..Default::default()
};
```
