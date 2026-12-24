# Layout Primitives & Smooth Scroll

`gpui_fluent_widgets::components::layout` and `scrollbar`

![Layout & Splitter](../screenshots/layout-splitter.png)

## Exports

- **Layout Builders:** `SpacingSize` (`Xs`, `Sm`, `Md`, `Lg`, `Xl`, `Px(f32)`), `LayoutAlign`, `LayoutJustify`, `LayoutWrap`, `FlexDir`, `Center`, `center_layout`, `Flex`, `flex_layout`, `Group`, `group_layout`, `Stack`, `stack`, `Space`, `space`
- **Classic Helpers:** `fluent_divider`, `horizontal_separator`, `vertical_separator`, `flow_layout`, `v_box_layout`, `h_box_layout`, `expand_layout`, `settings_page_header`
- **Scroll Areas & Scrollbars:** `scroll_area`, `scroll_area_with_smooth`, `fluent_v_scrollbar`, `fluent_h_scrollbar`, `handle_fluent_scroll_event`, `cancel_smooth_scroll_for_handle`, `handle_scrollbar_drag_move`, `end_scrollbar_drag`

## Smooth Scroll & Browser-Style Scroll Chaining

`scroll_area` and `scroll_area_with_smooth` automatically:
1. Respect global `FluentTheme::scroll` (`smooth: bool`, `mode: SmoothMode`), with per-component `Option<bool>` override.
2. Pace smooth scroll frames using `FluentTheme::motion.max_fps` (`MaxFps::FollowMonitor` by default).
3. Capture wheel events while the container has scroll room and pass scrolling through to any outer page container once a boundary is reached.
4. Skip Y-only containers on `Shift + Wheel` so horizontal scroll containers can scroll X smoothly.
