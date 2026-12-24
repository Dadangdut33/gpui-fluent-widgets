# Frameless Window, Backdrops & Splash Screen

`gpui_fluent_widgets::components::window` and `setup_flow`

![Frameless Fluent Window](../screenshots/overview-dark.png)

![Windows 11 Mica Backdrop](../screenshots/theme-backdrop-mica.png)

## Exports

- **Frameless Window:** `fluent_frameless_window_options`, `fluent_frameless_window_options_with_backdrop`, `FluentTitleBarConfig`, `fluent_frameless_title_bar`, `fluent_frameless_window`
- **OS Backdrop Integration:** `WindowBackdrop` (`Opaque`, `Mica`, `MicaAlt`, `Acrylic`, `Transparent`), `apply_window_backdrop(window, t)`
- **Classic & Setup:** `fluent_title_bar`, `fluent_title_bar_with_controls`, `fluent_window_frame`, `splash_screen`, `SetupStepStatus`, `SetupFlowStep`, `setup_flow_banner`

## Usage

```rust
let opts = fluent_frameless_window_options_with_backdrop(
    "My Fluent App",
    WindowBounds::Windowed(bounds),
    Some(size(px(900.0), px(600.0))),
    WindowBackdrop::Mica,
);

// Inside render() or when toggling dark/light/backdrop:
let t = theme_for_window(ThemeMode::System, window).with_backdrop(self.backdrop);
apply_window_backdrop(window, t);

let title_bar = fluent_frameless_title_bar(
    t,
    window.is_maximized(),
    FluentTitleBarConfig::new("My Fluent App")
        .with_icon("sparkles")
        .with_subtitle(format!("v{VERSION}"))
        .with_back_button(true, can_go_back),
    Some(Box::new(on_back)),
    None,
);

fluent_frameless_window(
    t,
    window.is_maximized(),
    title_bar,
    Some(sidebar.into_any_element()),
    content,
    Some(status_bar.into_any_element()),
)
```

## Notes

- Preserves Windows 11 rounded corners, drop shadow, edge resize hit-testing, and Snap Layouts while drawing 100% custom Fluent chrome.
- On macOS, automatically reserves space for native traffic lights (`left_pad = 76px`) and maps `Mica`/`Acrylic` to AppKit `NSVisualEffectView` vibrancy.
- On Linux Wayland/X11, maps `Mica`/`Acrylic` to compositor blur (`Blurred`) where supported by the desktop environment (e.g. KDE Plasma KWin).
