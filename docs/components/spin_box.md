# Spin Boxes

`gpui_fluent_widgets::components::spin_box`

![FluentSpinBox](../screenshots/inputs-spinbox.png)

## Exports

- **Interactive Entity (`FluentSpinBox`):** `FluentSpinBox`, `SpinBoxEvent` (`Changed(f64)`, `Submitted(f64)`), `SpinWheelMode` (`Disabled`, `WhenFocused`, `Always`)
- **Stateless Helpers:** `spin_box`, `double_spin_box`, `editable_spin_box`, `spin_flyout_view`

## Features

- Optional keyboard numeric input (digits, sign, `.` and `,` decimal separators)
- Configurable mouse-wheel stepping (`Disabled`, `WhenFocused`, `Always`)
- Prefix/suffix formatting, decimal precision, min/max clamping, and compact mode

## Usage

```rust
let spin = cx.new(|cx| {
    FluentSpinBox::new(12.5, -100.0, 1000.0, 0.5, t, cx)
        .with_decimals(2)
        .with_wheel_mode(SpinWheelMode::WhenFocused)
        .with_keyboard_input(true)
        .with_comma_decimal(true)
        .with_suffix(" px")
});
```
