# gpui-fluent-widgets

[![Version](https://img.shields.io/badge/version-0.1.0-22d3ee?style=flat-square)](CHANGELOG.md)
[![GPUI](https://img.shields.io/badge/gpui-0.3.0-0078d4?style=flat-square)](https://crates.io/crates/gpui)
[![Rust](https://img.shields.io/badge/rust-edition%202024%20(MSRV%201.88)-orange?style=flat-square)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-4ade80?style=flat-square)](LICENSE)

Cross-platform **Windows 11 Fluent Design** UI component library for **GPUI `0.3.0`**, written in Rust (Edition 2024) and licensed under **MIT**.

<p align="center">
  <img src="docs/screenshots/overview-dark.png" alt="gpui-fluent-widgets Interactive Docs — Dark Theme" width="100%" />
</p>

<details>
<summary><strong>Preview Light Theme & Key Component Screenshots</strong></summary>

| Light Theme Overview | Enterprise DataTable |
| :---: | :---: |
| ![Light Theme](docs/screenshots/overview-light.png) | ![DataTable](docs/screenshots/data-table.png) |

| Smooth Vector Charts | Windows 11 Mica Backdrop & Theme Config |
| :---: | :---: |
| ![Charts](docs/screenshots/charts.png) | ![Theme & Mica Backdrop](docs/screenshots/theme-backdrop-mica.png) |

| Combobox Suite & Width Policies | Animated Pivot & Progress Rings |
| :---: | :---: |
| ![Combobox](docs/screenshots/combobox.png) | ![Progress & Rings](docs/screenshots/status-progress.png) |

</details>

---

## Try the Interactive Demo

Preview every widget, live Properties inspector, styling tokens, and copyable Rust snippets right on your desktop.

### Install & Run Directly from GitHub (No Clone Required)

```bash
# Install the demo binary directly from GitHub (latest main)
cargo install --git https://github.com/Dadangdut33/gpui-fluent-widgets.git demo
demo

# Or install a specific release tag
cargo install --git https://github.com/Dadangdut33/gpui-fluent-widgets.git --tag v0.1.0 demo
demo --page theme-and-skins --backdrop mica
```

> Remove later with `cargo uninstall demo`.

### Clone & Run with Cargo

```bash
git clone https://github.com/Dadangdut33/gpui-fluent-widgets.git
cd gpui-fluent-widgets
cargo run -p demo --release
```

### Checkout a Specific Release Tag

```bash
git clone https://github.com/Dadangdut33/gpui-fluent-widgets.git
cd gpui-fluent-widgets
git checkout v0.1.0
cargo run -p demo --release
```

### Jump Directly to a Component, Theme, or Backdrop

```bash
# Open DataTable directly in dark mode
cargo run -p demo -- --page data-table

# Preview native Windows 11 Mica backdrop (or Vibrancy/blur on macOS & Linux)
cargo run -p demo -- --page theme-and-skins --backdrop mica

# Preview in light mode
cargo run -p demo -- --page charts --theme light
```

Supported CLI flags (work with both `demo` and `cargo run -p demo --`): `--page <route>`, `--theme dark|light|system`, `--backdrop opaque|mica|mica-alt|acrylic|transparent`.

---

## Quick Start

Add `gpui-fluent-widgets` to your `Cargo.toml` pinned to a release tag (or `branch = "main"`):

```toml
[dependencies]
gpui = "0.3.0"
gpui_platform = "0.3.0"
gpui-fluent-widgets = { git = "https://github.com/Dadangdut33/gpui-fluent-widgets.git", tag = "v0.1.0" }
```

Create a frameless Fluent window with native backdrop support in ~25 lines:

```rust
use gpui::*;
use gpui_fluent_widgets::prelude::*;
use gpui_platform::application;

struct AppView { clicks: usize }

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme_for_window(ThemeMode::System, window).with_backdrop(WindowBackdrop::Mica);
        apply_window_backdrop(window, t);

        let title = fluent_frameless_title_bar(
            t, window.is_maximized(),
            FluentTitleBarConfig::new("My Fluent App").with_icon("sparkles"),
            None, None,
        );
        fluent_frameless_window(
            t, window.is_maximized(), title, None,
            Center::new().child(push_button(
                t, "hello", format!("Clicked {} times", self.clicks), ButtonVariant::Primary,
                cx.listener(|this, _, _, cx| { this.clicks += 1; cx.notify(); }),
            )).build(),
            None,
        )
    }
}

fn main() {
    application().with_assets(FluentAssets).run(|cx| {
        let bounds = WindowBounds::Windowed(Bounds::centered(None, size(px(960.0), px(620.0)), cx));
        let opts = fluent_frameless_window_options_with_backdrop("My Fluent App", bounds, None, WindowBackdrop::Mica);
        cx.open_window(opts, |_, cx| cx.new(|_| AppView { clicks: 0 })).detach();
        cx.activate(true);
    });
}
```

See the full **[Quick Start Guide](docs/GETTING_STARTED.md)** for drag wiring, popovers, smooth scrolling, and toasts.

---

## Highlights

- **Native Window & OS Backdrop Integration:** Client-drawn frameless Fluent windows (`fluent_frameless_window`) with Windows 11 **Mica**, **Mica Alt**, **Acrylic**, macOS **Vibrancy** (`NSVisualEffectView`), and Linux Wayland/KWin compositor blur via `WindowBackdrop`.
- **Unified `Copy` Theme Token Engine:** `FluentTheme` carries semantic colors, 16 built-in skins, dynamic HSV accent ramps, `FluentMotion` + monitor-matched `MaxFps::FollowMonitor`, `FluentScrollConfig` (smooth scrolling + browser-style boundary pass-through + per-component overrides), and `FluentToastConfig`.
- **Auto-Sizing Floating Popups:** `PopupWindowManager` renders menus, comboboxes, date/time pickers, and transparent tailed `TeachingTip` callouts in floating popup windows outside card/scroll clipping, with layout-transparent `popover_anchor` and configurable `PopoverWidth` (`Target`, `Auto`, `Px`, `MatchAnchor`).
- **Full Desktop Component Suite:** Enterprise `FluentDataTable` (5,000+ rows cached & virtualized, Shift+Wheel X scroll), full Combobox suite (`Autocomplete`, `Cascader`, `Combobox`, `ComboboxPopover`, `MultiSelect`, `Pill`, `Select`, `TagsInput`, `TreeSelect`), Layout & `FluentSplitter`, animated spring-gliding `Pivot`, smooth GPU-vector radial `Charts` & `ProgressRing`, multi-language syntax-highlighted `FluentCodeView` (19 built-in languages + `CustomLanguageSpec` / `CustomTokenizer`), `Gallery` & Lightbox, `MediaPlayer`, `ChatView`, and 2,212 monochrome Lucide SVG icons (`FluentAssets`).

---

## Versioning

`gpui-fluent-widgets` follows [Semantic Versioning 2.0.0](https://semver.org/). Query the crate version at runtime or compile time:

```rust
use gpui_fluent_widgets::prelude::*;

let ver: &str = VERSION;          // "0.1.0"
let info = version_info();        // LibraryVersion { major: 0, minor: 1, patch: 0, pre: "" }
```

See [CHANGELOG.md](CHANGELOG.md) for release notes.

---

## Documentation

- **[Quick Start](docs/GETTING_STARTED.md)** — minimal setup, frameless window, drag handlers, and popovers.
- **[Component Reference](docs/COMPONENTS.md)** — complete index of all 28 component guides with screenshots under [`docs/components/`](docs/components/).
- **[Theming, Skins & Backdrops](docs/THEMING.md)** — tokens, skins, Mica/Acrylic/Vibrancy, motion, `MaxFps`, smooth scroll, and global toasts.
- **[Architecture](docs/ARCHITECTURE.md)** — workspace layout, module organization, and design conventions.
- **[Changelog](CHANGELOG.md)** — version history.

## License & Attribution

MIT — see [LICENSE](LICENSE). Icons provided by [Lucide](https://lucide.dev) via `lucide-static-svg` (`MIT AND ISC`).
Inspired by [PyQt-Fluent-Widgets](https://github.com/zhiyiYo/PyQt-Fluent-Widgets).
