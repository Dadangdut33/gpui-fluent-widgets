mod editing;
mod render;

pub use editing::parse_spin_number;
pub use render::{double_spin_box, editable_spin_box, spin_box, spin_flyout_view};

use crate::common::theme::FluentTheme;
use gpui::*;

/// Mouse wheel stepping behavior for [`FluentSpinBox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpinWheelMode {
    /// Mouse wheel does not change the spin box value.
    Never,
    /// Mouse wheel steps the value only when the spin box has keyboard focus.
    #[default]
    WhenFocused,
    /// Mouse wheel steps the value whenever the pointer is over the spin box.
    Always,
}

impl SpinWheelMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Never => "Disabled",
            Self::WhenFocused => "When focused",
            Self::Always => "Always",
        }
    }
}

/// Events emitted by [`FluentSpinBox`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpinBoxEvent {
    Changed(f64),
    Submitted(f64),
}

/// Interactive Fluent numeric spin box (`FluentSpinBox`) supporting:
/// - Configurable mouse wheel stepping (`Never`, `WhenFocused`, `Always`)
/// - Optional direct numeric keyboard input (`0-9`, `-`, `.`, and `,` comma decimal separator)
/// - Up/Down keyboard stepping, Enter commit, Escape revert, and clamping to `[min, max]`
pub struct FluentSpinBox {
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    decimals: usize,
    compact: bool,
    allow_keyboard_input: bool,
    allow_comma_decimal: bool,
    wheel_mode: SpinWheelMode,
    prefix: Option<SharedString>,
    suffix: Option<SharedString>,
    theme: FluentTheme,
    focus_handle: FocusHandle,
    editing_text: String,
    is_editing: bool,
    width_px: Option<f32>,
}

impl EventEmitter<SpinBoxEvent> for FluentSpinBox {}

impl Focusable for FluentSpinBox {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl FluentSpinBox {
    pub fn new(
        value: f64,
        min: f64,
        max: f64,
        step: f64,
        theme: FluentTheme,
        cx: &mut Context<Self>,
    ) -> Self {
        let clamped = value.clamp(min, max);
        Self {
            value: clamped,
            min,
            max,
            step: step.abs().max(1e-9),
            decimals: 0,
            compact: false,
            allow_keyboard_input: true,
            allow_comma_decimal: true,
            wheel_mode: SpinWheelMode::WhenFocused,
            prefix: None,
            suffix: None,
            theme,
            focus_handle: cx.focus_handle(),
            editing_text: format!("{clamped:.0}"),
            is_editing: false,
            width_px: None,
        }
    }

    pub fn with_decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals.min(8);
        self.editing_text = self.format_value(self.value);
        self
    }

    pub fn with_compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn with_keyboard_input(mut self, allow: bool) -> Self {
        self.allow_keyboard_input = allow;
        self
    }

    pub fn with_wheel_mode(mut self, mode: SpinWheelMode) -> Self {
        self.wheel_mode = mode;
        self
    }

    pub fn with_comma_decimal(mut self, allow: bool) -> Self {
        self.allow_comma_decimal = allow;
        self
    }

    pub fn with_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn with_suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn with_width(mut self, width_px: f32) -> Self {
        self.width_px = Some(width_px.max(84.0));
        self
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    pub fn decimals(&self) -> usize {
        self.decimals
    }

    pub fn wheel_mode(&self) -> SpinWheelMode {
        self.wheel_mode
    }

    pub fn allow_keyboard_input(&self) -> bool {
        self.allow_keyboard_input
    }

    pub fn set_theme(&mut self, theme: FluentTheme, cx: &mut Context<Self>) {
        if self.theme.is_dark != theme.is_dark
            || self.theme.accent != theme.accent
            || self.theme.bg_input != theme.bg_input
            || self.theme.bg_control != theme.bg_control
        {
            self.theme = theme;
            cx.notify();
        }
    }

    pub fn set_value(&mut self, val: f64, cx: &mut Context<Self>) {
        let clamped = self.round_value(val.clamp(self.min, self.max));
        self.value = clamped;
        self.editing_text = self.format_value(clamped);
        self.is_editing = false;
        cx.notify();
    }

    pub fn set_range(&mut self, min: f64, max: f64, cx: &mut Context<Self>) {
        self.min = min.min(max);
        self.max = max.max(min);
        let clamped = self.round_value(self.value.clamp(self.min, self.max));
        if (clamped - self.value).abs() > 1e-12 {
            self.value = clamped;
            if !self.is_editing {
                self.editing_text = self.format_value(clamped);
            }
        }
        cx.notify();
    }

    pub fn set_step(&mut self, step: f64, cx: &mut Context<Self>) {
        self.step = step.abs().max(1e-9);
        cx.notify();
    }

    pub fn set_decimals(&mut self, decimals: usize, cx: &mut Context<Self>) {
        let next = decimals.min(8);
        if self.decimals != next {
            self.decimals = next;
            self.value = self.round_value(self.value);
            if !self.is_editing {
                self.editing_text = self.format_value(self.value);
            }
            cx.notify();
        }
    }

    pub fn set_compact(&mut self, compact: bool, cx: &mut Context<Self>) {
        if self.compact != compact {
            self.compact = compact;
            cx.notify();
        }
    }

    pub fn set_allow_keyboard_input(&mut self, allow: bool, cx: &mut Context<Self>) {
        if self.allow_keyboard_input != allow {
            self.allow_keyboard_input = allow;
            if !allow && self.is_editing {
                self.commit_editing(false, cx);
            }
            cx.notify();
        }
    }

    pub fn set_wheel_mode(&mut self, mode: SpinWheelMode, cx: &mut Context<Self>) {
        if self.wheel_mode != mode {
            self.wheel_mode = mode;
            cx.notify();
        }
    }
}
