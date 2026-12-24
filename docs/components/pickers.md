# Pickers

`gpui_fluent_widgets::components::pickers`

## Exports

- `file_picker_row(t, id, path_label, button_label, on_browse)`
- `folder_picker_row(t, id, path_label, button_label, on_browse)`
- `shortcut_picker(t, id, shortcut, recording, on_toggle_record)`
- `format_recorded_keystroke(ev: &KeyDownEvent) -> Option<String>`

## Usage

```rust
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// Wire `on_key_down` on your focused root container to capture shortcuts:
root.on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
    if this.recording {
        if ev.keystroke.key == "escape" {
            this.recording = false;
        } else if let Some(combo) = format_recorded_keystroke(ev) {
            this.shortcut = combo;
            this.recording = false;
        }
        cx.notify();
        cx.stop_propagation();
    }
}))

file_picker_row(t, "pick-media", this.file_path.clone(), "Browse...", cx.listener(|this, _, _, cx| {
    // Spawn native file dialog (e.g. rfd) off the GPUI main thread.
    this.open_file_dialog();
    cx.notify();
}))
```

## Notes

- Never run blocking native OS file dialogs directly on GPUI's main thread; spawn them on a background thread and send the selected path back into your view state.
