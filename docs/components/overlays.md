# Overlays (LoadingOverlay, Popover, Tooltip)

`gpui_fluent_widgets::components::overlays`

![Fluent Tooltip & Overlays](../screenshots/overlays-tooltip.png)

## Exports

- **LoadingOverlay:** `LoaderVariant` (`Ring`, `Dots`, `Bars`), `LoadingOverlayConfig`, `fluent_loader`, `loading_overlay`, `loading_overlay_host`
- **Popover:** `PopoverWidth` (`Target`, `Auto`, `Px(f32)`, `MatchAnchor { key, fallback_px }`), `PopoverConfig`, `fluent_popover_surface`, `fluent_popover_inline`
- **Tooltip:** `TooltipVariant` (`Default`, `Accent`, `Dark`, `Success`, `Warning`, `Danger`), `TooltipConfig`, `fluent_tooltip_card`, `fluent_tooltip_host`, `FluentTooltipHost`, `with_rich_tooltip`

## Usage

### Component-Anchored & Cursor-Following Tooltip

By default (`follow_cursor: false`, `opened: None`), hovering anchors the tooltip cleanly to the target component at `cfg.position`. Opt into pointer tracking with `.follow_cursor(true)` or control visibility programmatically via `.opened(Some(bool))`:

```rust
let cfg = TooltipConfig::new("Command Palette")
    .shortcut("Ctrl+K")
    .position(ToolTipPosition::Top)
    .variant(TooltipVariant::Default)
    .with_arrow(true)
    .follow_cursor(false);

fluent_tooltip_host(t, "cmd-tip", &cfg, button)
```

### LoadingOverlay

```rust
let cfg = LoadingOverlayConfig {
    visible: self.is_saving,
    loader_variant: LoaderVariant::Ring,
    label: Some("Saving changes...".into()),
    ..Default::default()
};

loading_overlay_host(t, "save-overlay", &cfg, form_card)
```

### PopoverWidth

```rust
// Match trigger width, natural content width, fixed px, or another anchored component's width
let (width_px, fit_content) = PopoverWidth::match_anchor("toolbar-box", 400.0)
    .resolve(&self.popups.anchors, "trigger-key", 260.0);
```
