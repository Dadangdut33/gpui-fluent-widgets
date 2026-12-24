use super::{FluentSpinBox, SpinBoxEvent};
use gpui::*;

/// Parses numeric text into `f64`, accepting comma (`,`) as a decimal separator when `allow_comma` is true.
pub fn parse_spin_number(raw: &str, allow_comma: bool) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "-"
        || trimmed == "."
        || trimmed == ","
        || trimmed == "-."
        || trimmed == "-,"
    {
        return None;
    }
    if allow_comma {
        trimmed
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
    } else {
        trimmed.parse::<f64>().ok().filter(|v| v.is_finite())
    }
}

impl FluentSpinBox {
    pub(super) fn round_value(&self, v: f64) -> f64 {
        if self.decimals == 0 {
            v.round()
        } else {
            let factor = 10_f64.powi(self.decimals as i32);
            (v * factor).round() / factor
        }
    }

    pub(super) fn format_value(&self, v: f64) -> String {
        let d = self.decimals;
        format!("{v:.d$}")
    }

    pub fn step_by(&mut self, delta_steps: i32, cx: &mut Context<Self>) {
        if self.is_editing {
            self.commit_editing(false, cx);
        }
        let next = self
            .round_value((self.value + self.step * delta_steps as f64).clamp(self.min, self.max));
        if (next - self.value).abs() > 1e-12 {
            self.value = next;
            self.editing_text = self.format_value(next);
            cx.emit(SpinBoxEvent::Changed(next));
            cx.notify();
        }
    }

    pub(super) fn commit_editing(&mut self, emit_submit: bool, cx: &mut Context<Self>) {
        self.is_editing = false;
        if let Some(parsed) = parse_spin_number(&self.editing_text, self.allow_comma_decimal) {
            let clamped = self.round_value(parsed.clamp(self.min, self.max));
            let changed = (clamped - self.value).abs() > 1e-12;
            self.value = clamped;
            self.editing_text = self.format_value(clamped);
            if changed {
                cx.emit(SpinBoxEvent::Changed(clamped));
            }
            if emit_submit {
                cx.emit(SpinBoxEvent::Submitted(clamped));
            }
        } else {
            self.editing_text = self.format_value(self.value);
        }
        cx.notify();
    }

    fn accepts_typed_char(&self, ch: char) -> bool {
        if ch.is_ascii_digit() {
            return true;
        }
        if ch == '-' {
            return self.min < 0.0 && self.editing_text.is_empty();
        }
        if ch == '.' || (ch == ',' && self.allow_comma_decimal) {
            return self.decimals > 0
                && !self.editing_text.contains('.')
                && !self.editing_text.contains(',');
        }
        false
    }

    pub(super) fn handle_key_down(
        &mut self,
        ev: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key_lower = ev.keystroke.key.to_ascii_lowercase();
        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
        let alt = ev.keystroke.modifiers.alt;

        match key_lower.as_str() {
            "up" => {
                cx.stop_propagation();
                self.step_by(1, cx);
                return;
            }
            "down" => {
                cx.stop_propagation();
                self.step_by(-1, cx);
                return;
            }
            "enter" => {
                cx.stop_propagation();
                self.commit_editing(true, cx);
                return;
            }
            "escape" => {
                cx.stop_propagation();
                self.is_editing = false;
                self.editing_text = self.format_value(self.value);
                cx.notify();
                return;
            }
            _ => {}
        }

        if !self.allow_keyboard_input {
            return;
        }

        if ctrl && !alt {
            match key_lower.as_str() {
                "a" => {
                    cx.stop_propagation();
                    self.is_editing = true;
                    self.editing_text.clear();
                    cx.notify();
                    return;
                }
                "v" => {
                    cx.stop_propagation();
                    if let Some(item) = cx.read_from_clipboard()
                        && let Some(txt) = item.text()
                        && let Some(parsed) = parse_spin_number(&txt, self.allow_comma_decimal)
                    {
                        let clamped = self.round_value(parsed.clamp(self.min, self.max));
                        self.value = clamped;
                        self.editing_text = self.format_value(clamped);
                        self.is_editing = false;
                        cx.emit(SpinBoxEvent::Changed(clamped));
                        cx.notify();
                    }
                    return;
                }
                "c" => {
                    cx.stop_propagation();
                    cx.write_to_clipboard(ClipboardItem::new_string(self.editing_text.clone()));
                    return;
                }
                _ => return,
            }
        }

        if key_lower == "backspace" {
            cx.stop_propagation();
            if !self.is_editing {
                self.editing_text = self.format_value(self.value);
                self.is_editing = true;
            }
            self.editing_text.pop();
            if let Some(parsed) = parse_spin_number(&self.editing_text, self.allow_comma_decimal) {
                let clamped = self.round_value(parsed.clamp(self.min, self.max));
                if (clamped - self.value).abs() > 1e-12 {
                    self.value = clamped;
                    cx.emit(SpinBoxEvent::Changed(clamped));
                }
            }
            cx.notify();
            return;
        }

        if key_lower == "delete" {
            cx.stop_propagation();
            self.is_editing = true;
            self.editing_text.clear();
            cx.notify();
            return;
        }

        if !ctrl && !alt {
            let typed = ev
                .keystroke
                .key_char
                .as_deref()
                .and_then(|s| s.chars().next())
                .or_else(|| {
                    let mut it = ev.keystroke.key.chars();
                    let first = it.next()?;
                    it.next().is_none().then_some(first)
                });
            if let Some(ch) = typed {
                if !self.is_editing {
                    self.is_editing = true;
                    self.editing_text.clear();
                }
                if self.accepts_typed_char(ch) {
                    cx.stop_propagation();
                    self.editing_text.push(ch);
                    if let Some(parsed) =
                        parse_spin_number(&self.editing_text, self.allow_comma_decimal)
                    {
                        let clamped = self.round_value(parsed.clamp(self.min, self.max));
                        if (clamped - self.value).abs() > 1e-12 {
                            self.value = clamped;
                            cx.emit(SpinBoxEvent::Changed(clamped));
                        }
                    }
                    cx.notify();
                }
            }
        }
    }
}
