# Theming, Skins & OS Backdrops

`gpui-fluent-widgets` passes an immutable, `Copy` `FluentTheme` value to every widget—carrying palette colors, OS backdrop material, integrated animations, frame-rate pacing, smooth scroll settings, and global toast defaults with zero global mutable locks.

![Theme, Skins, Backdrop & Motion Settings](screenshots/theme-backdrop-mica.png)

## Global Theme Configuration

```rust
let t = FluentTheme::from_skin(FluentSkinSet::DefaultDark.skin())
    .with_accent(rgb(0x22d3ee))
    .with_backdrop(WindowBackdrop::Mica)
    .with_motion(FluentMotion::from_preset(AnimationPreset::Standard).with_max_fps(MaxFps::FollowMonitor))
    .with_scroll(FluentScrollConfig {
        smooth: true,
        mode: SmoothMode::Quadratic,
    })
    .with_toast(FluentToastConfig {
        position: InfoBarPosition::TopRight,
        duration_ms: Some(DEFAULT_TOAST_DURATION_MS),
        show_progress: true,
    });

// Sync native OS backdrop material (Windows 11 Mica/Acrylic, macOS Vibrancy, Linux blur)
apply_window_backdrop(window, t);
```

## OS Window Backdrop Materials (`WindowBackdrop`)

| Variant | Windows 11 | macOS | Linux (Wayland / X11) |
| --- | --- | --- | --- |
| `WindowBackdrop::Opaque` | Solid `bg_window` surface | Solid surface | Solid surface |
| `WindowBackdrop::Mica` | Native DWM Mica (`DWMSBT_MAINWINDOW`) | AppKit `NSVisualEffectView` vibrancy | Compositor blur (KWin / Wayland) |
| `WindowBackdrop::MicaAlt` | Native DWM Mica Alt (`DWMSBT_TABBEDWINDOW`) | AppKit `NSVisualEffectView` vibrancy | Compositor blur (KWin / Wayland) |
| `WindowBackdrop::Acrylic` | Native Acrylic (`Blurred`) | AppKit `NSVisualEffectView` vibrancy | Compositor blur (`Blurred`) |
| `WindowBackdrop::Transparent` | DirectComposition per-pixel alpha | Transparent `NSWindow` | Compositor alpha transparency |

- Call `apply_window_backdrop(window, t)` whenever `t.backdrop` or `t.is_dark` changes. On Windows 11, this also synchronizes `DWMWA_USE_IMMERSIVE_DARK_MODE` so Mica flips seamlessly between Light and Dark tints.
- `t.chrome_bg()` and `t.canvas_bg()` automatically adjust surface opacity when a translucent backdrop is active so native Mica/Acrylic/Vibrancy shines through the frameless titlebar and sidebar while preserving crisp text contrast on the main canvas.

## Motion & Frame-Rate Pacing (`FluentMotion` & `MaxFps`)

- `AnimationPreset`: `Standard`, `Snappy`, `Smooth`, `Off`.
- `MaxFps`: defaults to `MaxFps::FollowMonitor` (detecting the active monitor's native Hz via `detect_monitor_refresh_hz()`, e.g. 60 / 120 / 144 / 165 / 240 / 250 / 360 Hz), with `MaxFps::Custom(u32)` and `MaxFps::Uncapped` overrides.

## Global Smooth Scrolling (`FluentScrollConfig`)

- `t.scroll.smooth` (`bool`, default `true`) and `t.scroll.mode` (`SmoothMode::Quadratic`, `Cosine`, `Linear`, `Constant`, `NoSmooth`).
- Individual scrollable containers (`scroll_area_with_smooth`, `scrollable_virtualized_list_with_smooth`, `FluentDataTable::smooth_scroll`, `FluentCodeView::smooth_scroll`, `NavigationPanelOptions::smooth_scroll`) accept `Option<bool>` to inherit (`None`) or override (`Some(true/false)`) the global setting.

## Semantic Color Tokens (`FluentTheme`)

| Token | Purpose |
| --- | --- |
| `is_dark` | Mode-aware contrast and alpha flag |
| `bg_window` / `chrome_bg()` | Title bar, side navigation rail, and status bar |
| `bg_canvas` / `canvas_bg()` | Primary page viewport background |
| `bg_card` | Raised card and list container surface |
| `bg_control` / `bg_control_hover` | Default and hovered button/combo/switch surfaces |
| `bg_input` | Text fields, spin boxes, and recessed tracks |
| `bg_popup` | Floating menus, flyouts, tooltips, and dropdowns |
| `border_subtle` / `border_control` | Hairline dividers and interactive control outlines |
| `text_primary` / `text_secondary` / `text_muted` | Primary copy, secondary text, and captions |
| `accent` / `accent_hover` / `accent_text` | Primary accent and contrasting foreground |
| `success` / `warning` / `danger` | Semantic feedback colors |

## 16 Built-in Skins (`FluentSkinSet::ALL`)

Default Dark, Default Light, Dark Gold, Deep Ocean, Paper Ink, Celadon, Nord Dark, Nord Light, Solarized Dark, Solarized Light, Catppuccin Mocha, Catppuccin Latte, Dracula Dark, Gruvbox Dark, Monochrome Dark, and Monochrome Light.
