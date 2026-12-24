# Icons

`gpui_fluent_widgets::common::icons`

## Exports

- `FluentIcon` — typed catalog of semantic Fluent-style UI icon aliases
- `LucideIcon` — re-export of `lucide_static_svg::Icon` (2,212 monochrome SVGs)
- `fluent_icon(name, size_px, color) -> Svg`
- `lucide_icon(icon, size_px, color) -> Svg`
- `icon_widget(t, name, size_px, color)`
- `resolve_lucide_icon(name) -> Option<LucideIcon>`
- `FluentAssets` — GPUI `AssetSource` serving embedded SVG icons

## Setup

Register `FluentAssets` on your GPUI application before rendering icons:

```rust
use gpui_fluent_widgets::prelude::*;
use gpui_platform::application;

fn main() {
    application().with_assets(FluentAssets).run(|cx| {
        // open window...
    });
}
```

If your host app also serves its own assets (such as an app icon or custom brand mark), wrap `FluentAssets` inside your own `AssetSource` and fall back to `FluentAssets.load(path)`.

## Usage

```rust
let save_ic = fluent_icon("save", 16.0, t.text_primary);
let any_lucide = lucide_icon(LucideIcon::Rocket, 18.0, t.accent);
```
