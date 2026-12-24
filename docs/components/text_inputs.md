# Text & PIN Inputs

`gpui_fluent_widgets::components::text_input`, `line_edit_variants`, and `pin_input`

## Exports

- **Text Input Entity:** `FluentTextInput`, `TextInputEvent` (`Changed(String)`, `Submit(String)`), `handle_textbox_resize_move`, `end_textbox_resize`
  - Constructors: `new`, `new_multiline`, `new_multiline_resizable(initial, placeholder, height_px, min_h, max_h, read_only, cx)`
  - Options: `with_bare(bool)`, `with_resizable(bool)`, `with_theme(t)`, `set_masked(bool, cx)`
- **PIN / OTP Input Entity:** `FluentPinInput`, `PinInputEvent` (`Changed(String)`, `Completed(String)`)
  - Supports numeric-only or alphanumeric (`with_alphanumeric(true)`), masked bullets, clipboard paste, and keyboard navigation
- **Shells & Menus:** `line_edit_shell`, `search_line_edit`, `password_line_edit`, `text_edit_shell`, `text_browser`, `completer_menu`, `line_edit_menu`, `pin_box`

## Usage

```rust
// Resizable multiline textbox
let notes = cx.new(|cx| {
    FluentTextInput::new_multiline_resizable("Initial text", "Notes...", 96.0, 56.0, 280.0, false, cx)
        .with_theme(t)
});

// Alphanumeric 6-character PIN / verification code input
let pin = cx.new(|cx| {
    FluentPinInput::new(6, false, cx)
        .with_alphanumeric(true)
        .with_theme(t)
});
```
