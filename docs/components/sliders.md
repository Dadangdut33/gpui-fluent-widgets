# Sliders

`gpui_fluent_widgets::components::slider`

## Exports

- `SliderOrientation`: `Horizontal`, `Vertical`
- `fluent_slider(id, t, value_0_1, on_change)`
- `fluent_slider_with_style(id, t, value_0_1, hollow_handle, on_change)`
- `range_slider(id, t, low_0_1, high_0_1, on_change)`
- `vertical_slider(id, t, value_0_1, height_px, hollow_handle, on_change)`
- `handle_slider_drag_move(ev, window, cx) -> bool`
- `end_slider_drag() -> bool`

## Required Root Drag Wiring

Attach both listeners once to your root window element so horizontal, vertical, and dual-thumb range sliders drag continuously even when the pointer leaves the track:

```rust
div()
    .size_full()
    .on_mouse_move(cx.listener(|_this, ev: &MouseMoveEvent, window, cx| {
        let moved_scroll = handle_scrollbar_drag_move(ev, window);
        let moved_slider = handle_slider_drag_move(ev, window, cx);
        if moved_scroll || moved_slider {
            cx.notify();
        }
    }))
    .on_mouse_up(MouseButton::Left, cx.listener(|_this, _, _, _| {
        end_scrollbar_drag();
        end_slider_drag();
    }))
```

## Usage

```rust
let vol = fluent_slider("vol", t, this.volume, cx.listener(|this, v: &f32, _, cx| {
    this.volume = *v;
    cx.notify();
}));

let range = range_slider("trim", t, this.lo, this.hi, cx.listener(|this, pair: &(f32, f32), _, cx| {
    this.lo = pair.0;
    this.hi = pair.1;
    cx.notify();
}));

let vertical = vertical_slider("eq", t, this.band, 120.0, true, cx.listener(|this, v: &f32, _, cx| {
    this.band = *v;
    cx.notify();
}));
```
