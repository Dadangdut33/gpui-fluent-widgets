use crate::common::color::rgba_with_alpha;
use crate::common::theme::{FluentTheme, ThemeMode};
use gpui::prelude::FluentBuilder;
use gpui::*;

/// Events emitted by [`FluentPinInput`].
#[derive(Debug, Clone)]
pub enum PinInputEvent {
    /// Emitted whenever the entered PIN/OTP string changes.
    Changed(String),
    /// Emitted when all slots have been filled.
    Completed(String),
}

/// Interactive keyboard-driven segmented PIN / OTP verification input (`FluentPinInput`).
///
/// Supports clicking any slot to focus, typing digits (or alphanumeric characters when enabled),
/// automatic slot advancement, Backspace/Delete, arrow navigation, and `Ctrl+V` clipboard paste.
pub struct FluentPinInput {
    slots: Vec<Option<char>>,
    active_index: usize,
    masked: bool,
    alphanumeric: bool,
    theme: Option<FluentTheme>,
    theme_mode: ThemeMode,
    focus_handle: FocusHandle,
}

impl EventEmitter<PinInputEvent> for FluentPinInput {}

impl Focusable for FluentPinInput {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl FluentPinInput {
    pub fn new(length: usize, masked: bool, cx: &mut Context<Self>) -> Self {
        let len = length.clamp(1, 16);
        Self {
            slots: vec![None; len],
            active_index: 0,
            masked,
            alphanumeric: false,
            theme: None,
            theme_mode: ThemeMode::Dark,
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn with_initial(mut self, initial: &str) -> Self {
        for (i, ch) in initial.chars().take(self.slots.len()).enumerate() {
            if self.accepts_char(ch) {
                self.slots[i] = Some(ch);
            }
        }
        self.active_index = self.first_empty_or_last();
        self
    }

    pub fn with_alphanumeric(mut self, alphanumeric: bool) -> Self {
        self.alphanumeric = alphanumeric;
        self
    }

    pub fn with_theme(mut self, theme: FluentTheme) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn set_theme(&mut self, theme: FluentTheme, cx: &mut Context<Self>) {
        self.theme = Some(theme);
        cx.notify();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.theme_mode = mode;
        self.theme = None;
        cx.notify();
    }

    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        if self.masked != masked {
            self.masked = masked;
            cx.notify();
        }
    }

    pub fn set_length(&mut self, length: usize, cx: &mut Context<Self>) {
        let len = length.clamp(1, 12);
        if self.slots.len() != len {
            self.slots.resize(len, None);
            self.active_index = self.active_index.min(len.saturating_sub(1));
            cx.notify();
        }
    }

    pub fn set_alphanumeric(&mut self, alphanumeric: bool, cx: &mut Context<Self>) {
        if self.alphanumeric != alphanumeric {
            self.alphanumeric = alphanumeric;
            cx.notify();
        }
    }

    pub fn masked(&self) -> bool {
        self.masked
    }

    pub fn alphanumeric(&self) -> bool {
        self.alphanumeric
    }

    pub fn length(&self) -> usize {
        self.slots.len()
    }

    pub fn value(&self) -> String {
        self.slots.iter().flatten().collect()
    }

    pub fn is_complete(&self) -> bool {
        self.slots.iter().all(|s| s.is_some())
    }

    pub fn set_value(&mut self, val: &str, cx: &mut Context<Self>) {
        self.slots.fill(None);
        let mut idx = 0usize;
        for ch in val.chars() {
            if idx >= self.slots.len() {
                break;
            }
            if self.accepts_char(ch) {
                self.slots[idx] = Some(ch);
                idx += 1;
            }
        }
        self.active_index = self.first_empty_or_last();
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.slots.fill(None);
        self.active_index = 0;
        cx.emit(PinInputEvent::Changed(String::new()));
        cx.notify();
    }

    fn accepts_char(&self, ch: char) -> bool {
        if self.alphanumeric {
            ch.is_ascii_alphanumeric()
        } else {
            ch.is_ascii_digit()
        }
    }

    fn first_empty_or_last(&self) -> usize {
        self.slots
            .iter()
            .position(|s| s.is_none())
            .unwrap_or_else(|| self.slots.len().saturating_sub(1))
    }

    fn emit_change(&self, cx: &mut Context<Self>) {
        let val = self.value();
        cx.emit(PinInputEvent::Changed(val.clone()));
        if self.is_complete() {
            cx.emit(PinInputEvent::Completed(val));
        }
    }

    fn handle_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key_lower = ev.keystroke.key.to_ascii_lowercase();
        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
        let alt = ev.keystroke.modifiers.alt;

        if ctrl && !alt {
            match key_lower.as_str() {
                "v" => {
                    cx.stop_propagation();
                    if let Some(item) = cx.read_from_clipboard()
                        && let Some(txt) = item.text()
                    {
                        let filtered: Vec<char> =
                            txt.chars().filter(|c| self.accepts_char(*c)).collect();
                        if !filtered.is_empty() {
                            let start = if filtered.len() >= self.slots.len() {
                                0
                            } else {
                                self.active_index
                            };
                            for (offset, ch) in filtered.into_iter().enumerate() {
                                let pos = start + offset;
                                if pos >= self.slots.len() {
                                    break;
                                }
                                self.slots[pos] = Some(ch);
                                self.active_index = (pos + 1).min(self.slots.len() - 1);
                            }
                            self.emit_change(cx);
                            cx.notify();
                        }
                    }
                    return;
                }
                "c" => {
                    cx.stop_propagation();
                    if !self.masked {
                        let val = self.value();
                        if !val.is_empty() {
                            cx.write_to_clipboard(ClipboardItem::new_string(val));
                        }
                    }
                    return;
                }
                "backspace" | "u" => {
                    cx.stop_propagation();
                    self.clear(cx);
                    return;
                }
                _ => return,
            }
        }

        match key_lower.as_str() {
            "left" => {
                cx.stop_propagation();
                self.active_index = self.active_index.saturating_sub(1);
                cx.notify();
            }
            "right" => {
                cx.stop_propagation();
                self.active_index = (self.active_index + 1).min(self.slots.len().saturating_sub(1));
                cx.notify();
            }
            "home" => {
                cx.stop_propagation();
                self.active_index = 0;
                cx.notify();
            }
            "end" => {
                cx.stop_propagation();
                self.active_index = self.slots.len().saturating_sub(1);
                cx.notify();
            }
            "backspace" => {
                cx.stop_propagation();
                if self.slots[self.active_index].is_some() {
                    self.slots[self.active_index] = None;
                } else if self.active_index > 0 {
                    self.active_index -= 1;
                    self.slots[self.active_index] = None;
                }
                self.emit_change(cx);
                cx.notify();
            }
            "delete" => {
                cx.stop_propagation();
                if self.slots[self.active_index].is_some() {
                    self.slots[self.active_index] = None;
                    self.emit_change(cx);
                    cx.notify();
                }
            }
            "escape" | "tab" => {}
            _ => {
                if !ctrl && !alt {
                    let candidate = ev
                        .keystroke
                        .key_char
                        .as_deref()
                        .and_then(|raw| raw.chars().find(|c| self.accepts_char(*c)))
                        .or_else(|| {
                            let mut chars = ev.keystroke.key.chars();
                            let first = chars.next()?;
                            if chars.next().is_some() {
                                return None;
                            }
                            let ch = if ev.keystroke.modifiers.shift {
                                first.to_ascii_uppercase()
                            } else {
                                first
                            };
                            self.accepts_char(ch).then_some(ch)
                        });
                    if let Some(ch) = candidate {
                        cx.stop_propagation();
                        self.slots[self.active_index] = Some(ch);
                        if self.active_index + 1 < self.slots.len() {
                            self.active_index += 1;
                        }
                        self.emit_change(cx);
                        cx.notify();
                    }
                }
            }
        }
    }
}

impl Render for FluentPinInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self
            .theme
            .unwrap_or_else(|| FluentTheme::from_mode(self.theme_mode));
        let focused = self.focus_handle.is_focused(window);
        let len = self.slots.len();

        let mut row = div()
            .id(SharedString::from(format!(
                "pin-input-{:?}",
                self.focus_handle
            )))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .flex()
            .items_center()
            .gap(px(8.0));

        for i in 0..len {
            let ch = self.slots[i];
            let is_active = focused && i == self.active_index;
            let text = match ch {
                Some(_) if self.masked => "•".to_string(),
                Some(c) => c.to_string(),
                None => String::new(),
            };

            let cell_inner = div()
                .id(SharedString::from(format!(
                    "pin-slot-{:?}-{i}",
                    self.focus_handle
                )))
                .relative()
                .w(px(38.0))
                .h(px(42.0))
                .rounded(px(6.0))
                .bg(if is_active {
                    rgba_with_alpha(t.accent, 0.08)
                } else {
                    t.bg_input
                })
                .border_1()
                .border_color(if is_active {
                    t.accent
                } else if ch.is_some() {
                    t.border_control
                } else {
                    t.border_subtle
                })
                .flex()
                .items_center()
                .justify_center()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .cursor_text()
                .hover(move |s| s.border_color(t.accent))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        window.focus(&this.focus_handle, cx);
                        this.active_index = i;
                        cx.notify();
                    }),
                )
                .child(text)
                .when(is_active && ch.is_none(), |d| {
                    d.child(
                        div()
                            .w(px(1.5))
                            .h(px(18.0))
                            .rounded(px(1.0))
                            .bg(t.accent)
                            .with_animation(
                                SharedString::from(format!("pin-caret-{i}")),
                                Animation::new(std::time::Duration::from_millis(900))
                                    .repeat()
                                    .with_easing(|p| if p < 0.5 { 1.0 } else { 0.15 }),
                                |d, op| d.opacity(op),
                            ),
                    )
                })
                .when(is_active, |d| {
                    d.child(
                        div()
                            .absolute()
                            .bottom(px(2.0))
                            .left(px(8.0))
                            .right(px(8.0))
                            .h(px(2.0))
                            .rounded(px(2.0))
                            .bg(t.accent),
                    )
                });

            row = row.child(cell_inner);
        }

        row
    }
}
