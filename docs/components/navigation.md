# Navigation (Pivot, Sidebar Rail, Breadcrumbs, Tabs & Steps)

`gpui_fluent_widgets::components::navigation` and `navigation_rail`

![Animated Pivot Bar](../screenshots/navigation-pivot.png)

## Exports

- **Animated Pivot Bar (`Pivot`):** `PivotItem` (`new`, `with_icon`, `with_badge`, `disabled`), `FluentPivotBar` (`with_bottom_border`), `pivot_bar(t, id_prefix, items, active_id, on_select)` — spring-gliding underline indicator honoring `t.motion.spring`
- **Side Navigation Rail:** `NavigationDisplayMode` (`Minimal`, `Compact`, `Expand`, `Menu`), `NavigationItem`, `NavigationItemPosition`, `NavigationPanelOptions` (`frameless`, `scrollable`, `smooth_scroll`, `scroll_handle`, `anchors`), `navigation_panel`, `navigation_panel_frameless`, `navigation_panel_with_options`, `navigation_submenu_popup`, `navigation_item_contains_route`, `navigation_flyout_menu`
- **Breadcrumbs:** `breadcrumb_bar`, `breadcrumb_bar_elided`
- **Segmented & Top Nav:** `segmented_widget`, `segmented_tool_widget`, `top_navigation_bar`, `pivot_tab`
- **Tabs & Steps:** `TabItem`, `tab_bar`, `stepper_step`
- **Stacked Transitions:** `StackedTransition`, `stacked_widget`, `animated_stacked_widget`

## Usage

### Animated `pivot_bar`

```rust
let tabs = [
    PivotItem::new("code", "Rust Code").with_icon("code"),
    PivotItem::new("params", "Parameters").with_icon("sliders").with_badge("6"),
    PivotItem::new("styling", "Styling & Tokens").with_icon("palette"),
];

pivot_bar(
    t,
    "doc-tabs",
    &tabs,
    &self.active_tab,
    cx.listener(|this, id: &String, _, cx| {
        this.active_tab = id.clone();
        cx.notify();
    }),
)
```

### Scrollable Sidebar with Collapsed Submenu Popups

```rust
let opts = NavigationPanelOptions::new()
    .frameless()
    .scrollable(true)
    .scroll_handle(self.sidebar_scroll.clone())
    .anchors(self.popups.anchors.clone());

navigation_panel_with_options(
    t, "rail", self.nav_mode, &items, active_route, &expanded_groups, None,
    opts, on_select, on_toggle_group, on_toggle_mode,
)
```

When collapsed (`NavigationDisplayMode::Compact`), clicking a parent group triggers `on_toggle_group`; open `navigation_submenu_popup` anchored at `format!("{id_prefix}-grp-{group_key}")` with `PopoverPlacement::RightStart` to navigate every child page.
