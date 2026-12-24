use super::FluentCodeView;
use gpui::*;
use std::time::{Duration, Instant};

impl FluentCodeView {
    pub(super) fn char_len(&self) -> usize {
        self.code.chars().count()
    }

    fn byte_index_of_char(&self, char_idx: usize) -> usize {
        self.code
            .char_indices()
            .nth(char_idx)
            .map(|(bi, _)| bi)
            .unwrap_or(self.code.len())
    }

    pub(super) fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor {
            None
        } else {
            Some((anchor.min(self.cursor), anchor.max(self.cursor)))
        }
    }

    pub fn selected_text(&self) -> Option<&str> {
        let (a, b) = self.selection_range()?;
        let ba = self.byte_index_of_char(a);
        let bb = self.byte_index_of_char(b);
        self.code.get(ba..bb)
    }

    fn move_cursor(&mut self, next: usize, extend: bool) {
        let clamped = next.min(self.char_len());
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
        } else {
            self.selection_anchor = None;
        }
        self.cursor = clamped;
    }

    fn select_word_at(&mut self, char_idx: usize) {
        let chars: Vec<char> = self.code.chars().collect();
        if chars.is_empty() {
            return;
        }
        let idx = char_idx.min(chars.len().saturating_sub(1));
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        if !is_word(chars[idx]) {
            self.selection_anchor = Some(idx);
            self.cursor = (idx + 1).min(chars.len());
            return;
        }
        let mut s = idx;
        while s > 0 && is_word(chars[s - 1]) {
            s -= 1;
        }
        let mut e = idx + 1;
        while e < chars.len() && is_word(chars[e]) {
            e += 1;
        }
        self.selection_anchor = Some(s);
        self.cursor = e;
    }

    fn select_line_at(&mut self, char_idx: usize) {
        if let Some(l) = self.layout.borrow().as_ref() {
            for (sc, len, _) in &l.lines {
                if char_idx >= *sc && char_idx <= sc + len {
                    self.selection_anchor = Some(*sc);
                    self.cursor = sc + len;
                    return;
                }
            }
        }
        self.selection_anchor = Some(0);
        self.cursor = self.char_len();
    }

    fn char_index_for_pos(&self, pos: Point<Pixels>) -> usize {
        let borrow = self.layout.borrow();
        let Some(l) = borrow.as_ref() else {
            return 0;
        };
        if l.lines.is_empty() {
            return 0;
        }
        let rel_y = f32::from(pos.y - l.bounds.origin.y) + l.scroll_y;
        let line_idx = ((rel_y / l.line_h).floor() as isize)
            .clamp(0, l.lines.len().saturating_sub(1) as isize) as usize;
        let (sc, len, shaped) = &l.lines[line_idx];
        let rel_x = (f32::from(pos.x - l.bounds.origin.x) - l.gutter_w + l.scroll_x).max(0.0);
        let byte_idx = shaped.closest_index_for_x(px(rel_x));
        let line_txt = shaped.text.as_ref();
        let local_char = line_txt[..byte_idx.min(line_txt.len())].chars().count();
        (sc + local_char.min(*len)).min(self.char_len())
    }

    pub(super) fn copy_to_clipboard(&mut self, full: bool, cx: &mut Context<Self>) {
        let text = if full {
            self.code.clone()
        } else {
            self.selected_text()
                .map(ToString::to_string)
                .unwrap_or_else(|| self.code.clone())
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copied_at = Some(Instant::now());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1600))
                .await;
            let _ = this.update(cx, |v, cx| {
                if v.copied_at
                    .is_some_and(|at| at.elapsed() >= Duration::from_millis(1500))
                {
                    v.copied_at = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn handle_key_down(
        &mut self,
        ev: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ctrl = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
        let shift = ev.keystroke.modifiers.shift;
        let key = ev.keystroke.key.as_str();

        if ctrl {
            match key {
                "a" | "A" => {
                    self.selection_anchor = Some(0);
                    self.cursor = self.char_len();
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                "c" | "C" => {
                    self.copy_to_clipboard(false, cx);
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }

        match key {
            "left" => {
                let next = self.cursor.saturating_sub(1);
                self.move_cursor(next, shift);
                cx.stop_propagation();
                cx.notify();
            }
            "right" => {
                let next = (self.cursor + 1).min(self.char_len());
                self.move_cursor(next, shift);
                cx.stop_propagation();
                cx.notify();
            }
            "home" => {
                let target = {
                    let b = self.layout.borrow();
                    b.as_ref().and_then(|l| {
                        l.lines
                            .iter()
                            .find(|(sc, len, _)| self.cursor >= *sc && self.cursor <= sc + len)
                            .map(|(sc, _, _)| *sc)
                    })
                };
                if let Some(target) = target {
                    self.move_cursor(target, shift);
                    cx.stop_propagation();
                    cx.notify();
                }
            }
            "end" => {
                let target = {
                    let b = self.layout.borrow();
                    b.as_ref().and_then(|l| {
                        l.lines
                            .iter()
                            .find(|(sc, len, _)| self.cursor >= *sc && self.cursor <= sc + len)
                            .map(|(sc, len, _)| sc + len)
                    })
                };
                if let Some(target) = target {
                    self.move_cursor(target, shift);
                    cx.stop_propagation();
                    cx.notify();
                }
            }
            "up" | "down" => {
                let target = {
                    let b = self.layout.borrow();
                    b.as_ref().and_then(|l| {
                        let cur_idx = l.lines.iter().position(|(sc, len, _)| {
                            self.cursor >= *sc && self.cursor <= sc + len
                        })?;
                        let local_col = self.cursor - l.lines[cur_idx].0;
                        let next_idx = if key == "up" {
                            cur_idx.saturating_sub(1)
                        } else {
                            (cur_idx + 1).min(l.lines.len().saturating_sub(1))
                        };
                        let (nsc, nlen, _) = l.lines[next_idx];
                        Some(nsc + local_col.min(nlen))
                    })
                };
                if let Some(t_idx) = target {
                    self.move_cursor(t_idx, shift);
                    cx.stop_propagation();
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    pub(super) fn handle_mouse_move(
        &mut self,
        ev: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if ev.pressed_button != Some(MouseButton::Left) {
            if self.v_drag.is_some() || self.h_drag.is_some() || self.is_selecting {
                self.v_drag = None;
                self.h_drag = None;
                self.is_selecting = false;
                cx.notify();
            }
            return;
        }
        if let Some((start_y, start_sy)) = self.v_drag {
            let track_h = self
                .v_track_bounds
                .borrow()
                .map(|b| f32::from(b.size.height))
                .unwrap_or(160.0);
            let (max_sy, vh, total_h) = self
                .layout
                .borrow()
                .as_ref()
                .map(|l| (l.max_sy, l.viewport_h, l.total_h))
                .unwrap_or((0.0, 160.0, 160.0));
            let thumb_h = (track_h * (vh / total_h.max(1.0)).clamp(0.12, 1.0)).max(16.0);
            let travel = (track_h - thumb_h).max(1.0);
            let dy = f32::from(ev.position.y) - start_y;
            self.scroll_y = (start_sy + (dy / travel) * max_sy).clamp(0.0, max_sy);
            cx.notify();
            return;
        }
        if let Some((start_x, start_sx)) = self.h_drag {
            let track_w = self
                .h_track_bounds
                .borrow()
                .map(|b| f32::from(b.size.width))
                .unwrap_or(240.0);
            let (max_sx, vw, max_w) = self
                .layout
                .borrow()
                .as_ref()
                .map(|l| (l.max_sx, l.viewport_w, l.max_line_w))
                .unwrap_or((0.0, 240.0, 240.0));
            let thumb_w = (track_w * (vw / max_w.max(1.0)).clamp(0.12, 1.0)).max(24.0);
            let travel = (track_w - thumb_w).max(1.0);
            let dx = f32::from(ev.position.x) - start_x;
            self.scroll_x = (start_sx + (dx / travel) * max_sx).clamp(0.0, max_sx);
            cx.notify();
            return;
        }
        if self.is_selecting {
            let idx = self.char_index_for_pos(ev.position);
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
            if self.cursor != idx {
                self.cursor = idx;
                cx.notify();
            }
        }
    }

    pub(super) fn handle_mouse_up(
        &mut self,
        _ev: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_dragging = self.v_drag.is_some() || self.h_drag.is_some();
        self.is_selecting = false;
        self.v_drag = None;
        self.h_drag = None;
        if was_dragging {
            cx.notify();
        }
    }

    pub(super) fn handle_body_mouse_down(
        &mut self,
        ev: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        window.focus(&self.focus_handle, cx);
        let idx = self.char_index_for_pos(ev.position);
        if ev.click_count >= 3 {
            self.select_line_at(idx);
            self.is_selecting = false;
        } else if ev.click_count == 2 {
            self.select_word_at(idx);
            self.is_selecting = false;
        } else {
            self.move_cursor(idx, ev.modifiers.shift);
            self.is_selecting = true;
        }
        cx.notify();
    }

    pub(super) fn handle_body_scroll(
        &mut self,
        ev: &ScrollEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (mut dx, mut dy) = match ev.delta {
            ScrollDelta::Lines(l) => (-l.x * 28.0, -l.y * 28.0),
            ScrollDelta::Pixels(p) => (-f32::from(p.x), -f32::from(p.y)),
        };
        if ev.modifiers.shift && dy.abs() > 0.1 {
            dx += dy;
            dy = 0.0;
        }
        let (max_sy, max_sx) = self
            .layout
            .borrow()
            .as_ref()
            .map(|l| (l.max_sy, l.max_sx))
            .unwrap_or((0.0, 0.0));
        let can_y = dy.abs() > 0.1 && max_sy > 0.5;
        let can_x = dx.abs() > 0.1 && max_sx > 0.5;
        let mut changed = false;
        if can_y {
            let next = (self.scroll_y + dy).clamp(0.0, max_sy);
            if (next - self.scroll_y).abs() > 0.1 {
                self.scroll_y = next;
                changed = true;
            }
        }
        if can_x {
            let next_x = (self.scroll_x + dx).clamp(0.0, max_sx);
            if (next_x - self.scroll_x).abs() > 0.1 {
                self.scroll_x = next_x;
                changed = true;
            }
        }
        // Only capture scroll while code block can move; once at boundary,
        // pass through to the enclosing page scroll like a browser!
        if changed {
            cx.stop_propagation();
            cx.notify();
        }
    }

    pub(super) fn handle_vbar_mouse_down(
        &mut self,
        ev: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        let track_bounds = *self.v_track_bounds.borrow();
        let (max_sy, vh, total_h) = self
            .layout
            .borrow()
            .as_ref()
            .map(|l| (l.max_sy, l.viewport_h, l.total_h))
            .unwrap_or((0.0, 160.0, 160.0));
        if let Some(tb) = track_bounds {
            let th = f32::from(tb.size.height).max(1.0);
            let ratio = (vh / total_h.max(1.0)).clamp(0.12, 1.0);
            let thumb_h = (th * ratio).max(16.0);
            let travel = (th - thumb_h).max(1.0);
            let rel_y = f32::from(ev.position.y - tb.origin.y);
            let cur_top = if max_sy > 0.1 {
                (self.scroll_y / max_sy) * travel
            } else {
                0.0
            };
            if rel_y < cur_top || rel_y > cur_top + thumb_h {
                let frac = ((rel_y - thumb_h * 0.5) / travel).clamp(0.0, 1.0);
                self.scroll_y = frac * max_sy;
            }
        }
        self.v_drag = Some((f32::from(ev.position.y), self.scroll_y));
        cx.notify();
    }

    pub(super) fn handle_hbar_mouse_down(
        &mut self,
        ev: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        let track_bounds = *self.h_track_bounds.borrow();
        let (max_sx, vw, max_w) = self
            .layout
            .borrow()
            .as_ref()
            .map(|l| (l.max_sx, l.viewport_w, l.max_line_w))
            .unwrap_or((0.0, 240.0, 240.0));
        if let Some(tb) = track_bounds {
            let tw = f32::from(tb.size.width).max(1.0);
            let ratio = (vw / max_w.max(1.0)).clamp(0.12, 1.0);
            let thumb_w = (tw * ratio).max(24.0);
            let travel = (tw - thumb_w).max(1.0);
            let rel_x = f32::from(ev.position.x - tb.origin.x);
            let cur_left = if max_sx > 0.1 {
                (self.scroll_x / max_sx) * travel
            } else {
                0.0
            };
            if rel_x < cur_left || rel_x > cur_left + thumb_w {
                let frac = ((rel_x - thumb_w * 0.5) / travel).clamp(0.0, 1.0);
                self.scroll_x = frac * max_sx;
            }
        }
        self.h_drag = Some((f32::from(ev.position.x), self.scroll_x));
        cx.notify();
    }
}
