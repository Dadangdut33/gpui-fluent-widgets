# Quick Start Guide

Get a themed, frameless Fluent Design desktop app running in **GPUI `0.3.0`** in under 5 minutes.

### Preview the Interactive Demo

Run directly from GitHub without cloning:

```bash
cargo install --git https://github.com/Dadangdut33/gpui-fluent-widgets.git --tag v0.1.0 demo
demo
```

Or from a local checkout:

```bash
cargo run -p demo --release
```

Jump directly to any component page with `--page <route>` (for example `demo --page data-table --backdrop mica` or `cargo run -p demo -- --page data-table --backdrop mica`).

---

## 1. Install

Add `gpui-fluent-widgets` alongside `gpui` and `gpui_platform` in your `Cargo.toml`:

```toml
[dependencies]
gpui = "0.3.0"
gpui_platform = "0.3.0"
gpui-fluent-widgets = { git = "https://github.com/Dadangdut33/gpui-fluent-widgets.git", tag = "v0.1.0" }
```

> Use `branch = "main"` instead of `tag = "v0.1.0"` if you want the latest development commits.

---

## 2. Minimal Frameless Fluent Window

Register `FluentAssets` (for all 2,212 bundled Lucide icons), open a frameless window with `fluent_frameless_window_options_with_backdrop`, and pass a `FluentTheme` into every widget:

```rust
use gpui::*;
use gpui_fluent_widgets::prelude::*;
use gpui_platform::application;

struct CounterApp {
    count: usize,
    slider: f32,
}

impl Render for CounterApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme_for_window(ThemeMode::System, window)
            .with_backdrop(WindowBackdrop::Mica)
            .with_smooth_scroll(true);
        apply_window_backdrop(window, t);

        let title_bar = fluent_frameless_title_bar(
            t,
            window.is_maximized(),
            FluentTitleBarConfig::new("Quick Start")
                .with_icon("sparkles")
                .with_subtitle(format!("v{VERSION}")),
            None,
            None,
        );

        let body = stack()
            .gap(SpacingSize::Md)
            .child(title_label(t, "Hello, Fluent GPUI"))
            .child(push_button(
                t,
                "inc-btn",
                format!("Clicked {} times", self.count),
                ButtonVariant::Primary,
                cx.listener(|this, _, _, cx| {
                    this.count += 1;
                    cx.notify();
                }),
            ))
            .child(fluent_slider(
                "vol-slider",
                t,
                self.slider,
                cx.listener(|this, v: &f32, _, cx| {
                    this.slider = *v;
                    cx.notify();
                }),
            ))
            .build();

        div()
            .size_full()
            .font_family(interface_font(cx))
            // Wire continuous dragging once at the root for sliders, scrollbars, splitters & tables
            .on_mouse_move(cx.listener(|_, ev: &MouseMoveEvent, win, cx| {
                if handle_scrollbar_drag_move(ev, win)
                    || handle_slider_drag_move(ev, win, cx)
                    || handle_textbox_resize_move(ev, win, cx)
                    || handle_splitter_drag_move(ev, win, cx)
                    || handle_datatable_resize_move(ev, win, cx)
                {
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|_, _, _, _| {
                end_scrollbar_drag();
                end_slider_drag();
                end_textbox_resize();
                end_splitter_drag();
                end_datatable_resize();
            }))
            .child(fluent_frameless_window(
                t,
                window.is_maximized(),
                title_bar,
                None,
                div().p(px(24.0)).child(body),
                None,
            ))
    }
}

fn main() {
    application().with_assets(FluentAssets).run(|cx| {
        let bounds = WindowBounds::Windowed(Bounds::centered(None, size(px(900.0), px(580.0)), cx));
        let opts = fluent_frameless_window_options_with_backdrop(
            "Quick Start",
            bounds,
            None,
            WindowBackdrop::Mica,
        );
        cx.open_window(opts, |_, cx| cx.new(|_| CounterApp { count: 0, slider: 0.5 }))
            .detach();
        cx.activate(true);
    });
}
```

---

## 3. Global Configuration on `FluentTheme`

Colors, OS backdrop material, animation speed, monitor-matched frame rate, smooth scrolling, and toast defaults all live on a single `Copy` `FluentTheme`:

```rust
let t = FluentTheme::from_skin(FluentSkinSet::NordDark.skin())
    .with_accent(rgb(0x22d3ee))
    .with_backdrop(WindowBackdrop::Mica)          // Windows 11 Mica / macOS Vibrancy / Linux blur
    .with_animation_preset(AnimationPreset::Standard)
    .with_max_fps(MaxFps::FollowMonitor)          // Matches display refresh rate automatically
    .with_smooth_scroll(true)                     // Overridable per scroll area / list / table
    .with_toast_position(InfoBarPosition::TopRight);
```

---

## 4. Floating Popups (Menus, Comboboxes, Pickers)

Keep a `PopupWindowManager` on your root view, wrap triggers with `popover_anchor`, and open popups with `self.popups.open(...)`:

```rust
// 1. Wrap trigger with layout-transparent anchor tracker
popover_anchor(
    &self.popups.anchors,
    "lang-combo",
    combo_trigger(t, &self.selected, self.popups.is_open("lang-combo")),
);

// 2. Resolve width (Follow Trigger, Auto, Fixed Px, or Match another component's anchor!)
let (w, fit_w) = PopoverWidth::Target.resolve(&self.popups.anchors, "lang-combo", 240.0);
```

See [docs/components/popover.md](components/popover.md) for the complete popup lifecycle.

---
