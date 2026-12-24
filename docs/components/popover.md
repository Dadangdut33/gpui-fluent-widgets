# Floating Popups & Anchored Popovers

`gpui_fluent_widgets::components::popover`

## Exports

- **Floating Popup Windows (Recommended):** `PopupWindowManager`, `PopupWindowOptions`, `PopupAnchorRegistry`, `PopoverAnchor`, `popover_anchor`, `PopoverPlacement`, `compute_popup_screen_bounds`
- **In-Window Fallback:** `anchored_popover`, `popover_backdrop`

## Key Capabilities

- **True floating windows (`WindowKind::PopUp`):** Never clipped by parent cards, scroll areas, or window edges.
- **Layout-transparent `popover_anchor`:** Records the exact painted `Bounds<Pixels>` of its inner trigger without adding an extra stretching wrapper `div`, so `PopoverWidth::Target` matches fixed-width and full-width triggers pixel-for-pixel.
- **Auto-sizing & live repaints:** Tightly resizes popup windows to match content dimensions (`auto_size: true`), uses Win32 `SWP_NOACTIVATE` async resizing for non-focused inputs (`Autocomplete`, `TagsInput`, `MultiSelect`) so typing never loses focus, and repaints immediately when owner state changes.
- **Transparent non-rectangular callouts:** Setting `transparent: true` disables rectangular OS DWM shadows on Windows so tailed callouts (`TeachingTip`) render cleanly with alpha-blended GPUI drop shadows.
- **Opt-in window tracking:** Set `follow_window: true` to dynamically move open popups with the parent window on drag/resize.

## Usage

```rust
// 1. Track trigger bounds without altering flex layout
popover_anchor(
    &self.popups.anchors,
    "actions-menu",
    dropdown_push_button(t, "act", "Actions", false, cx.listener(|this, _, win, cx| {
        this.open_actions_menu(win, cx);
    })),
);

// 2. Open auto-sized floating popup window
let opts = PopupWindowOptions {
    placement: PopoverPlacement::BottomStart,
    gap_px: 4.0,
    auto_size: true,
    fit_content_width: true,
    follow_window: false,
    surface_bg: Some(t.bg_popup),
    motion: t.motion,
    ..Default::default()
};
self.popups.open("actions-menu", window, cx.entity().clone(), opts, None, render_fn, on_dismiss, cx);
```
