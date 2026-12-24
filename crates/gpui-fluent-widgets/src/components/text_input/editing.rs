use super::{FluentTextInput, TextInputEvent};
use gpui::*;

impl FluentTextInput {
    pub(super) fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn push_undo(&mut self) {
        if self.undo_stack.last().map(|(s, _)| s.as_str()) != Some(self.value.as_str()) {
            self.undo_stack.push((self.value.clone(), self.cursor));
            if self.undo_stack.len() > 100 {
                self.undo_stack.remove(0);
            }
        }
        self.redo_stack.clear();
    }

    fn byte_index_at(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.value.len())
    }

    pub(super) fn display_string(&self) -> String {
        if self.masked {
            "•".repeat(self.char_len())
        } else {
            Self::sanitize_for_single_line(&self.value)
        }
    }

    pub(super) fn display_byte_index_at(&self, display: &str, char_idx: usize) -> usize {
        display
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(display.len())
    }

    fn display_char_index_for_byte(&self, display: &str, byte_idx: usize) -> usize {
        let clamped = byte_idx.min(display.len());
        display[..clamped].chars().count()
    }

    pub(super) fn char_index_for_mouse_x(&self, mouse_x: Pixels) -> usize {
        let borrow = self.last_layout.borrow();
        let Some(layout) = borrow.as_ref() else {
            return self.char_len();
        };
        let rel_x = mouse_x - layout.bounds.origin.x + px(layout.scroll_x);
        let byte_idx = layout.shaped.closest_index_for_x(rel_x.max(px(0.0)));
        let disp = self.display_string();
        self.display_char_index_for_byte(&disp, byte_idx)
    }

    pub(super) fn char_index_for_mouse_pos_ml(&self, pos: Point<Pixels>) -> usize {
        let borrow = self.last_ml_layout.borrow();
        let Some(layout) = borrow.as_ref() else {
            return self.char_len();
        };
        if layout.lines.is_empty() {
            return 0;
        }
        let rel_y = (f32::from(pos.y - layout.bounds.origin.y) + layout.scroll_y).max(0.0);
        let line_idx = ((rel_y / layout.line_h) as usize).min(layout.lines.len() - 1);
        let (start_char, line_len, ref shaped) = layout.lines[line_idx];
        let rel_x = (pos.x - layout.bounds.origin.x).max(px(0.0));
        let byte_idx = shaped.closest_index_for_x(rel_x);
        let line_str = self
            .value
            .chars()
            .skip(start_char)
            .take(line_len)
            .collect::<String>();
        let clean = Self::sanitize_for_single_line(&line_str);
        let local_char = self
            .display_char_index_for_byte(&clean, byte_idx)
            .min(line_len);
        (start_char + local_char).min(self.char_len())
    }

    fn line_bounds_for_char(&self, idx: usize) -> (usize, usize) {
        let chars: Vec<char> = self.value.chars().collect();
        let cur = idx.min(chars.len());
        let mut s = cur;
        while s > 0 && chars[s - 1] != '\n' {
            s -= 1;
        }
        let mut e = cur;
        while e < chars.len() && chars[e] != '\n' {
            e += 1;
        }
        (s, e)
    }

    fn move_vertical_ml(&mut self, delta: i32, extend: bool) {
        let chars: Vec<char> = self.value.chars().collect();
        let mut ranges: Vec<(usize, usize)> = Vec::new();
        let mut start = 0usize;
        for (i, ch) in chars.iter().enumerate() {
            if *ch == '\n' {
                ranges.push((start, i));
                start = i + 1;
            }
        }
        ranges.push((start, chars.len()));
        let cur_line = ranges
            .iter()
            .position(|(s, e)| self.cursor >= *s && self.cursor <= *e)
            .unwrap_or(0);
        let col = self.cursor.saturating_sub(ranges[cur_line].0);
        let next_line =
            (cur_line as i32 + delta).clamp(0, ranges.len().saturating_sub(1) as i32) as usize;
        let (ns, ne) = ranges[next_line];
        let target = (ns + col).min(ne);
        self.move_cursor(target, extend);
    }

    pub(super) fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor {
            None
        } else if anchor < self.cursor {
            Some((anchor, self.cursor))
        } else {
            Some((self.cursor, anchor))
        }
    }

    fn selected_text(&self) -> Option<String> {
        let (a, b) = self.selection_range()?;
        let ba = self.byte_index_at(a);
        let bb = self.byte_index_at(b);
        Some(self.value[ba..bb].to_string())
    }

    fn delete_selection_no_undo(&mut self) -> bool {
        if let Some((a, b)) = self.selection_range() {
            let ba = self.byte_index_at(a);
            let bb = self.byte_index_at(b);
            self.value.replace_range(ba..bb, "");
            self.cursor = a;
            self.selection_anchor = None;
            true
        } else {
            false
        }
    }

    fn insert_str(&mut self, text: &str) {
        self.push_undo();
        self.delete_selection_no_undo();
        let bi = self.byte_index_at(self.cursor);
        self.value.insert_str(bi, text);
        self.cursor += text.chars().count();
    }

    fn prev_word_boundary(&self, from: usize) -> usize {
        let chars: Vec<char> = self.value.chars().collect();
        let mut i = from.min(chars.len());
        while i > 0 && chars[i - 1].is_whitespace() {
            i -= 1;
        }
        while i > 0 && !chars[i - 1].is_whitespace() {
            i -= 1;
        }
        i
    }

    fn next_word_boundary(&self, from: usize) -> usize {
        let chars: Vec<char> = self.value.chars().collect();
        let mut i = from.min(chars.len());
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        i
    }

    pub(super) fn select_word_at(&mut self, idx: usize) {
        let chars: Vec<char> = self.value.chars().collect();
        if chars.is_empty() {
            return;
        }
        let pos = idx.min(chars.len().saturating_sub(1));
        let is_ws = chars[pos].is_whitespace();
        let mut start = pos;
        while start > 0 && chars[start - 1].is_whitespace() == is_ws {
            start -= 1;
        }
        let mut end = pos + 1;
        while end < chars.len() && chars[end].is_whitespace() == is_ws {
            end += 1;
        }
        self.selection_anchor = Some(start);
        self.cursor = end;
    }

    pub(super) fn move_cursor(&mut self, next: usize, extend_selection: bool) {
        let clamped = next.min(self.char_len());
        if extend_selection {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
        } else {
            self.selection_anchor = None;
        }
        self.cursor = clamped;
    }

    pub(super) fn handle_key_down(
        &mut self,
        ev: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key_lower = ev.keystroke.key.to_ascii_lowercase();
        let key = key_lower.as_str();
        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
        let alt = ev.keystroke.modifiers.alt;
        let shift = ev.keystroke.modifiers.shift;

        if ctrl && !alt {
            match key {
                "a" => {
                    cx.stop_propagation();
                    self.selection_anchor = Some(0);
                    self.cursor = self.char_len();
                    cx.notify();
                    return;
                }
                "c" => {
                    cx.stop_propagation();
                    if let Some(txt) = self.selected_text() {
                        cx.write_to_clipboard(ClipboardItem::new_string(txt));
                    } else if !self.value.is_empty() && !self.masked {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    return;
                }
                "x" => {
                    cx.stop_propagation();
                    if self.read_only {
                        return;
                    }
                    let cut_txt = self
                        .selected_text()
                        .or_else(|| (!self.value.is_empty()).then(|| self.value.clone()));
                    if let Some(txt) = cut_txt {
                        if !self.masked {
                            cx.write_to_clipboard(ClipboardItem::new_string(txt));
                        }
                        self.push_undo();
                        if !self.delete_selection_no_undo() {
                            self.value.clear();
                            self.cursor = 0;
                        }
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                    return;
                }
                "v" => {
                    cx.stop_propagation();
                    if self.read_only {
                        return;
                    }
                    if let Some(item) = cx.read_from_clipboard()
                        && let Some(txt) = item.text()
                    {
                        let clean = if self.multiline {
                            txt.replace("\r\n", "\n").replace('\r', "\n")
                        } else {
                            txt.replace(['\r', '\n'], " ")
                        };
                        self.insert_str(&clean);
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                    return;
                }
                "z" if !shift => {
                    cx.stop_propagation();
                    if self.read_only {
                        return;
                    }
                    if let Some((prev_val, prev_cur)) = self.undo_stack.pop() {
                        self.redo_stack.push((self.value.clone(), self.cursor));
                        self.value = prev_val;
                        self.cursor = prev_cur.min(self.char_len());
                        self.selection_anchor = None;
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                    return;
                }
                "y" | "z" => {
                    cx.stop_propagation();
                    if self.read_only {
                        return;
                    }
                    if let Some((next_val, next_cur)) = self.redo_stack.pop() {
                        self.undo_stack.push((self.value.clone(), self.cursor));
                        self.value = next_val;
                        self.cursor = next_cur.min(self.char_len());
                        self.selection_anchor = None;
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                    return;
                }
                "u" => {
                    cx.stop_propagation();
                    if !self.value.is_empty() {
                        self.push_undo();
                        self.value.clear();
                        self.cursor = 0;
                        self.selection_anchor = None;
                        cx.emit(TextInputEvent::Changed(self.value.clone()));
                        cx.notify();
                    }
                    return;
                }
                "left" => {
                    cx.stop_propagation();
                    let next = self.prev_word_boundary(self.cursor);
                    self.move_cursor(next, shift);
                    cx.notify();
                    return;
                }
                "right" => {
                    cx.stop_propagation();
                    let next = self.next_word_boundary(self.cursor);
                    self.move_cursor(next, shift);
                    cx.notify();
                    return;
                }
                "backspace" => {
                    cx.stop_propagation();
                    self.push_undo();
                    if !self.delete_selection_no_undo() && self.cursor > 0 {
                        let prev = self.prev_word_boundary(self.cursor);
                        let ba = self.byte_index_at(prev);
                        let bb = self.byte_index_at(self.cursor);
                        self.value.replace_range(ba..bb, "");
                        self.cursor = prev;
                    }
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                    return;
                }
                "delete" => {
                    cx.stop_propagation();
                    self.push_undo();
                    if !self.delete_selection_no_undo() && self.cursor < self.char_len() {
                        let next = self.next_word_boundary(self.cursor);
                        let ba = self.byte_index_at(self.cursor);
                        let bb = self.byte_index_at(next);
                        self.value.replace_range(ba..bb, "");
                    }
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                    return;
                }
                _ => return,
            }
        }

        match key {
            "left" => {
                cx.stop_propagation();
                if !shift && let Some((a, _)) = self.selection_range() {
                    self.cursor = a;
                    self.selection_anchor = None;
                    cx.notify();
                    return;
                }
                self.move_cursor(self.cursor.saturating_sub(1), shift);
                cx.notify();
            }
            "right" => {
                cx.stop_propagation();
                if !shift && let Some((_, b)) = self.selection_range() {
                    self.cursor = b;
                    self.selection_anchor = None;
                    cx.notify();
                    return;
                }
                self.move_cursor(self.cursor + 1, shift);
                cx.notify();
            }
            "home" => {
                cx.stop_propagation();
                let target = if self.multiline {
                    self.line_bounds_for_char(self.cursor).0
                } else {
                    0
                };
                self.move_cursor(target, shift);
                cx.notify();
            }
            "end" => {
                cx.stop_propagation();
                let target = if self.multiline {
                    self.line_bounds_for_char(self.cursor).1
                } else {
                    self.char_len()
                };
                self.move_cursor(target, shift);
                cx.notify();
            }
            "up" if self.multiline => {
                cx.stop_propagation();
                self.move_vertical_ml(-1, shift);
                cx.notify();
            }
            "down" if self.multiline => {
                cx.stop_propagation();
                self.move_vertical_ml(1, shift);
                cx.notify();
            }
            "backspace" => {
                cx.stop_propagation();
                if self.read_only {
                    return;
                }
                if self.selection_range().is_some() {
                    self.push_undo();
                    self.delete_selection_no_undo();
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                } else if self.cursor > 0 {
                    self.push_undo();
                    let ba = self.byte_index_at(self.cursor - 1);
                    let bb = self.byte_index_at(self.cursor);
                    self.value.replace_range(ba..bb, "");
                    self.cursor -= 1;
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
            "delete" => {
                cx.stop_propagation();
                if self.read_only {
                    return;
                }
                if self.selection_range().is_some() {
                    self.push_undo();
                    self.delete_selection_no_undo();
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                } else if self.cursor < self.char_len() {
                    self.push_undo();
                    let ba = self.byte_index_at(self.cursor);
                    let bb = self.byte_index_at(self.cursor + 1);
                    self.value.replace_range(ba..bb, "");
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
            "enter" => {
                cx.stop_propagation();
                if self.multiline && !self.read_only {
                    self.insert_str("\n");
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                } else {
                    cx.emit(TextInputEvent::Submit(self.value.clone()));
                }
            }
            "space" => {
                cx.stop_propagation();
                if self.read_only {
                    return;
                }
                self.insert_str(" ");
                cx.emit(TextInputEvent::Changed(self.value.clone()));
                cx.notify();
            }
            "escape" | "tab" => {
                // Allow parent modal/dropdown/focus navigation to handle Escape and Tab
            }
            _ => {
                if !ctrl
                    && !alt
                    && !self.read_only
                    && let Some(ch) = &ev.keystroke.key_char
                    && !ch.is_empty()
                    && !ch.chars().all(|c| c.is_control())
                {
                    cx.stop_propagation();
                    self.insert_str(ch);
                    cx.emit(TextInputEvent::Changed(self.value.clone()));
                    cx.notify();
                }
            }
        }
    }
}
