# Media & Audio Meters

`gpui_fluent_widgets::components::media` and `meters`

## Exports

- `simple_media_play_bar(t, id_prefix, playing, position_secs, duration_secs, on_toggle_play, on_seek)`
- `standard_media_play_bar(t, id_prefix, playing, muted, position_secs, duration_secs, volume, on_action, on_seek, on_volume)`
- `volume_view(t, id_prefix, volume_0_1, muted, on_toggle_mute, on_volume)`
- `video_widget_frame(t, height_px, content, placeholder)`
- `audio_signal_status(...)` / `audio_db_meter_canvas(...)` / `dual_input_meter(...)`

## Usage

```rust
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// Float `volume_view` directly above its speaker trigger button:
anchored_popover(
    toolbar_icon_btn(t, if this.muted { "volume-mute" } else { "speaker" }, this.vol_open)
        .id("vol-btn")
        .on_click(cx.listener(|this, _, _, cx| {
            this.toggle_popover(ActivePopover::Volume);
            cx.notify();
        })),
    this.is_open(ActivePopover::Volume),
    PopoverPlacement::TopEnd,
    6.0,
    volume_view(
        t,
        "vol",
        this.volume,
        this.muted,
        cx.listener(|this, _, _, cx| { this.muted = !this.muted; cx.notify(); }),
        cx.listener(|this, v: &f32, _, cx| { this.volume = *v; this.muted = *v <= 0.01; cx.notify(); }),
    ),
)
```

## Notes

- `volume_view` embeds `vertical_slider`, so wire `handle_slider_drag_move` / `end_slider_drag` on the root window view for smooth vertical dragging.
- `standard_media_play_bar` emits `"prev"`, `"toggle"`, `"next"`, and `"mute"` action strings.
