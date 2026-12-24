# Responsive Grid & Splitter

`gpui_fluent_widgets::components::grid` and `splitter`

![FluentSplitter](../screenshots/layout-splitter.png)

## Exports

- **Responsive Breakpoints:** `Breakpoint`, `ResponsiveValue<T>` (`fixed`, `sm`, `md`, `lg`, `xl`, `resolve(width_px)`)
- **SimpleGrid:** `SimpleGrid` (`cols`, `cols_responsive`, `spacing`, `vertical_spacing`, `child`, `children`, `build(viewport_w)`)
- **12-Column Grid:** `Grid`, `GridCol` (`span`, `offset`, `grow`, `order`), `GridJustify`, `GridAlign`
- **Splitter:** `SplitterOrientation`, `SplitterPaneSpec`, `SplitterState`, `SplitterConfig`, `fluent_splitter`, `handle_splitter_drag_move`, `end_splitter_drag`

## Usage

```rust
// 12-column Grid with spans and offsets
Grid::new()
    .gutter(12.0)
    .col(GridCol::new(card_a).span(4))
    .col(GridCol::new(card_b).span(8))
    .build(1024.0);

// Interactive draggable multi-pane Splitter
fluent_splitter(
    t,
    "workspace-split",
    &self.splitter_state,
    &self.splitter_cfg,
    vec![left_pane, center_pane, right_pane],
    cx.listener(|this, sizes: &Vec<f32>, _, cx| {
        this.splitter_state.set_sizes(sizes.clone());
        cx.notify();
    }),
);
```

Wire `handle_splitter_drag_move` and `end_splitter_drag` on your root window's `on_mouse_move` and `on_mouse_up` handlers for smooth resizing.
