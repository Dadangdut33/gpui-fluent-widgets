# Status, Progress & Notifications

`gpui_fluent_widgets::components::status`

![Smooth Vector ProgressBar & ProgressRing](../screenshots/status-progress.png)

## Exports

- **Toast Notifications:** `InfoBarSeverity`, `InfoBarPosition`, `InfoBarOptions`, `InfoBarEntry`, `InfoBarManager`, `FluentToastConfig`, `info_bar`, `info_bar_toast_card`, `info_bar_overlay`, `info_bar_overlay_themed`
- **Badges:** `InfoBadgeLevel`, `InfoBadgePosition`, `info_badge`, `dot_info_badge`, `icon_info_badge`, `info_badge_overlay`
- **Progress (Smooth GPU Vector Arcs):** `progress_bar`, `indeterminate_progress_bar`, `indeterminate_progress_bar_animated`, `progress_ring`, `indeterminate_progress_ring`, `indeterminate_progress_ring_animated`, `fluent_download_progress_card`
- **Background Task Pill (`StateToolTip`):** `state_tool_tip`, `state_tool_tip_with_progress`

## Usage

### Global & Per-Toast Positioned Auto-Dismiss Toasts

```rust
// Global default in FluentTheme:
let t = FluentTheme::dark()
    .with_toast_position(InfoBarPosition::TopRight)
    .with_toast_duration(Some(4000))
    .with_toast_progress(true);

// Inherit global position or override per toast:
self.toasts.push_with_theme(t, InfoBarSeverity::Success, "Saved", "Settings updated.", None);
self.toasts.push_with_theme(t, InfoBarSeverity::Warning, "Notice", "Custom corner.", Some(InfoBarPosition::BottomLeft));
```

### Live Progress `StateToolTip`

```rust
// Indeterminate spinning ring (`progress: None`), determinate % ring (`Some(0.64)`), or completed (`true`):
state_tool_tip_with_progress(
    t,
    "export-job",
    "Packaging artifacts...",
    "Compressing release assets...",
    Some(0.64),
    false,
    Some(Box::new(on_dismiss)),
)
```
