use super::resize::{end_textbox_resize, start_textbox_resize};
use super::{FluentTextInput, MultiLineLayout, PaintLayout};
use crate::common::color::rgba_with_alpha;
use crate::common::theme::FluentTheme;
use gpui::prelude::FluentBuilder;
use gpui::*;

impl FluentTextInput {
    fn render_multiline(
        &mut self,
        t: FluentTheme,
        font: Font,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sel_bg = rgba_with_alpha(t.accent, 0.28);
        let is_empty = self.value.is_empty();
        let placeholder_text = self.placeholder.clone();
        let cursor_char = self.cursor.min(self.char_len());
        let sel_chars = self.selection_range();
        let text_col = if is_empty {
            t.text_muted
        } else {
            t.text_primary
        };
        let accent = t.accent;

        let line_h_f = 18.0_f32;
        let raw_lines: Vec<String> = if is_empty {
            placeholder_text
                .split('\n')
                .map(FluentTextInput::sanitize_for_single_line)
                .collect()
        } else {
            self.value
                .split('\n')
                .map(FluentTextInput::sanitize_for_single_line)
                .collect()
        };
        let mut offsets: Vec<(usize, usize)> = Vec::with_capacity(raw_lines.len());
        let mut acc = 0usize;
        for line in &raw_lines {
            let len = line.chars().count();
            offsets.push((acc, len));
            acc += len + 1;
        }
        let ml_store = self.last_ml_layout.clone();
        let mut cur_scroll_y = self.scroll_y;
        let caret_char = cursor_char;
        let ml_canvas = canvas(
            move |bounds, window, _cx| {
                let mut shaped_lines = Vec::with_capacity(raw_lines.len());
                let mut caret_line_idx = 0usize;
                for (i, (line_str, (sc, len))) in
                    raw_lines.iter().zip(offsets.iter()).enumerate()
                {
                    if !is_empty && caret_char >= *sc && caret_char <= sc + len {
                        caret_line_idx = i;
                    }
                    let run = TextRun {
                        len: line_str.len(),
                        font: font.clone(),
                        color: text_col.into(),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let shaped = window.text_system().shape_line(
                        line_str.clone().into(),
                        px(12.0),
                        &[run],
                        None,
                    );
                    shaped_lines.push((*sc, *len, shaped));
                }
                let vh = f32::from(bounds.size.height).max(line_h_f);
                let content_h = shaped_lines.len() as f32 * line_h_f;
                let max_sy = (content_h - vh).max(0.0);
                let caret_y = caret_line_idx as f32 * line_h_f;
                if !is_empty {
                    if caret_y - cur_scroll_y > vh - line_h_f {
                        cur_scroll_y = (caret_y - vh + line_h_f).clamp(0.0, max_sy);
                    } else if caret_y - cur_scroll_y < 0.0 {
                        cur_scroll_y = caret_y.clamp(0.0, max_sy);
                    }
                } else {
                    cur_scroll_y = 0.0;
                }
                cur_scroll_y = cur_scroll_y.clamp(0.0, max_sy);
                (bounds, shaped_lines, cur_scroll_y)
            },
            move |bounds, (b, shaped_lines, sy), window, cx| {
                let line_h = px(line_h_f);
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    for (i, (sc, len, shaped)) in shaped_lines.iter().enumerate() {
                        let y = b.origin.y + px(i as f32 * line_h_f - sy);
                        if f32::from(y + line_h) < f32::from(b.origin.y)
                            || f32::from(y) > f32::from(b.origin.y + b.size.height)
                        {
                            continue;
                        }
                        if !is_empty
                            && let Some((sa, sb)) = sel_chars
                        {
                            let ls = *sc;
                            let le = sc + len;
                            if sb > ls && sa < le {
                                let ca = sa.max(ls) - ls;
                                let cb = sb.min(le) - ls;
                                let line_text = shaped.text.as_ref();
                                let ba = line_text
                                    .char_indices()
                                    .nth(ca)
                                    .map(|(bi, _)| bi)
                                    .unwrap_or(line_text.len());
                                let bb = line_text
                                    .char_indices()
                                    .nth(cb)
                                    .map(|(bi, _)| bi)
                                    .unwrap_or(line_text.len());
                                let x1 = f32::from(shaped.x_for_index(ba));
                                let x2 = f32::from(shaped.x_for_index(bb));
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(b.origin.x + px(x1), y + px(1.0)),
                                        size(px((x2 - x1).max(3.0)), px(16.0)),
                                    ),
                                    sel_bg,
                                ));
                            }
                        }
                        let _ = shaped.paint(
                            point(b.origin.x, y),
                            line_h,
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                        if focused
                            && (is_empty && i == 0
                                || (!is_empty && caret_char >= *sc && caret_char <= sc + len))
                        {
                            let cx_px = if is_empty {
                                0.0
                            } else {
                                let local_c = caret_char - sc;
                                let line_text = shaped.text.as_ref();
                                let cb = line_text
                                    .char_indices()
                                    .nth(local_c)
                                    .map(|(bi, _)| bi)
                                    .unwrap_or(line_text.len());
                                f32::from(shaped.x_for_index(cb))
                            };
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(b.origin.x + px(cx_px), y + px(2.0)),
                                    size(px(1.5), px(14.0)),
                                ),
                                accent,
                            ));
                        }
                    }
                });
                *ml_store.borrow_mut() = Some(MultiLineLayout {
                    bounds: b,
                    lines: shaped_lines,
                    line_h: line_h_f,
                    scroll_y: sy,
                });
            },
        )
        .size_full();

        if let Some(prev) = self.last_ml_layout.borrow().as_ref() {
            self.scroll_y = prev.scroll_y;
        }

        let resizable = self.resizable;
        let cur_h = self.height_px;
        let min_h = self.min_height_px;
        let max_h = self.max_height_px;
        let entity_for_resize = cx.entity().clone();
        let grip_col = t.text_muted;
        let grip_hover = t.accent;

        let mut container = div()
            .id(SharedString::from(format!(
                "input-ml-{:?}",
                self.focus_handle
            )))
            .relative()
            .track_focus(&self.focus_handle)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    window.focus(&this.focus_handle, cx);
                    let idx = this.char_index_for_mouse_pos_ml(ev.position);
                    if ev.click_count >= 3 {
                        this.selection_anchor = Some(0);
                        this.cursor = this.char_len();
                        this.is_selecting = false;
                    } else if ev.click_count == 2 {
                        this.select_word_at(idx);
                        this.is_selecting = false;
                    } else {
                        this.move_cursor(idx, ev.modifiers.shift);
                        this.is_selecting = true;
                    }
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _window, cx| {
                if this.is_selecting && ev.pressed_button == Some(MouseButton::Left) {
                    let idx = this.char_index_for_mouse_pos_ml(ev.position);
                    if this.selection_anchor.is_none() {
                        this.selection_anchor = Some(this.cursor);
                    }
                    if this.cursor != idx {
                        this.cursor = idx;
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _window, _cx| {
                    this.is_selecting = false;
                    end_textbox_resize();
                }),
            )
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _window, cx| {
                let dy = match ev.delta {
                    ScrollDelta::Lines(l) => -l.y * 22.0,
                    ScrollDelta::Pixels(p) => -f32::from(p.y),
                };
                if dy.abs() > 0.1 {
                    let max_sy = this
                        .last_ml_layout
                        .borrow()
                        .as_ref()
                        .map(|l| {
                            (l.lines.len() as f32 * l.line_h - f32::from(l.bounds.size.height))
                                .max(0.0)
                        })
                        .unwrap_or(0.0);
                    this.scroll_y = (this.scroll_y + dy).clamp(0.0, max_sy);
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(Self::handle_key_down))
            .w_full()
            .min_w(px(0.0))
            .h(px(cur_h))
            .px(px(10.0))
            .pt(px(7.0))
            .pb(px(if resizable { 14.0 } else { 7.0 }))
            .overflow_hidden()
            .cursor_text()
            .child(ml_canvas);

        if !self.bare {
            container = container
                .rounded(px(5.0))
                .bg(t.bg_input)
                .border_1()
                .border_color(if focused { t.accent } else { t.border_control });
        }

        if resizable {
            let entity_edge = entity_for_resize.clone();
            container = container.child(
                div()
                    .id(SharedString::from(format!(
                        "input-ml-resize-{:?}",
                        self.focus_handle
                    )))
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(12.0))
                    .cursor(CursorStyle::ResizeUpDown)
                    .flex()
                    .items_center()
                    .justify_end()
                    .pr(px(5.0))
                    .hover(move |s| s.bg(rgba_with_alpha(grip_hover, 0.08)))
                    .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, win, cx| {
                        cx.stop_propagation();
                        let ent = entity_edge.clone();
                        start_textbox_resize(
                            win.window_handle(),
                            f32::from(ev.position.y),
                            cur_h,
                            min_h,
                            max_h,
                            move |nh, _w, cx| {
                                ent.update(cx, |this, cx| {
                                    this.set_height_px(nh, cx);
                                });
                            },
                        );
                    })
                    .child(
                        canvas(
                            |_b, _w, _cx| {},
                            move |bounds, _, window, _cx| {
                                let x1 = f32::from(bounds.origin.x + bounds.size.width);
                                let y1 = f32::from(bounds.origin.y + bounds.size.height) - 2.0;
                                for offset in [3.0_f32, 7.0] {
                                    let mut p = PathBuilder::stroke(px(1.2));
                                    p.move_to(point(px(x1 - offset), px(y1)));
                                    p.line_to(point(px(x1), px(y1 - offset)));
                                    if let Ok(path) = p.build() {
                                        window.paint_path(path, grip_col);
                                    }
                                }
                            },
                        )
                        .w(px(12.0))
                        .h(px(10.0)),
                    ),
            );
        }

        container.into_any_element()
    }

    fn render_single_line(
        &mut self,
        t: FluentTheme,
        font: Font,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_empty = self.value.is_empty();
        let display_text = self.display_string();
        let placeholder_text = self.placeholder.clone();
        let cursor_char = self.cursor.min(self.char_len());
        let sel_chars = self.selection_range();
        let cursor_byte = self.display_byte_index_at(&display_text, cursor_char);
        let sel_bytes = sel_chars.map(|(a, b)| {
            (
                self.display_byte_index_at(&display_text, a),
                self.display_byte_index_at(&display_text, b),
            )
        });
        let layout_store = self.last_layout.clone();
        let mut scroll_x = self.scroll_x;
        let text_col = if is_empty {
            t.text_muted
        } else {
            t.text_primary
        };
        let accent = t.accent;

        // Pixel-exact GPU text + selection + caret painter (single-line)
        let text_canvas = canvas(
            move |bounds, window, _cx| {
                let text_to_shape = if is_empty {
                    FluentTextInput::sanitize_for_single_line(placeholder_text.as_ref())
                } else {
                    FluentTextInput::sanitize_for_single_line(&display_text)
                };
                let safe_cursor_byte = cursor_byte.min(text_to_shape.len());
                let run = TextRun {
                    len: text_to_shape.len(),
                    font: font.clone(),
                    color: text_col.into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped =
                    window
                        .text_system()
                        .shape_line(text_to_shape.into(), px(12.0), &[run], None);
                let vw = f32::from(bounds.size.width).max(16.0);
                let caret_x = if is_empty {
                    0.0
                } else {
                    f32::from(shaped.x_for_index(safe_cursor_byte))
                };
                if caret_x - scroll_x > vw - 4.0 {
                    scroll_x = (caret_x - vw + 12.0).max(0.0);
                } else if caret_x - scroll_x < 0.0 {
                    scroll_x = (caret_x - 8.0).max(0.0);
                }
                if is_empty {
                    scroll_x = 0.0;
                }
                (bounds, shaped, scroll_x)
            },
            move |bounds, (b, shaped, sx), window, cx| {
                let line_h = px(18.0);
                let text_y = b.origin.y + (b.size.height - line_h) / 2.0;

                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    // Selection highlight behind text
                    if !is_empty
                        && let Some((sb, eb)) = sel_bytes
                    {
                        let x1 = f32::from(shaped.x_for_index(sb)) - sx;
                        let x2 = f32::from(shaped.x_for_index(eb)) - sx;
                        let left = b.origin.x + px(x1);
                        let width = px((x2 - x1).max(2.0));
                        window.paint_quad(fill(
                            Bounds::new(point(left, text_y + px(1.0)), size(width, px(16.0))),
                            rgba(0x22d3ee4d),
                        ));
                    }

                    // Crisp shaped text
                    let _ = shaped.paint(
                        point(b.origin.x - px(sx), text_y),
                        line_h,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );

                    // Pixel-exact caret when focused
                    if focused {
                        let cx_px = if is_empty {
                            0.0
                        } else {
                            f32::from(shaped.x_for_index(cursor_byte)) - sx
                        };
                        window.paint_quad(fill(
                            Bounds::new(
                                point(b.origin.x + px(cx_px), text_y + px(2.0)),
                                size(px(1.5), px(14.0)),
                            ),
                            accent,
                        ));
                    }
                });

                *layout_store.borrow_mut() = Some(PaintLayout {
                    bounds: b,
                    shaped,
                    scroll_x: sx,
                });
            },
        )
        .w_full()
        .h(px(20.0));

        // Persist updated scroll_x from previous frame so mouse hit-testing matches
        if let Some(prev) = self.last_layout.borrow().as_ref() {
            self.scroll_x = prev.scroll_x;
        }

        div()
            .id(SharedString::from(format!("input-{:?}", self.focus_handle)))
            .track_focus(&self.focus_handle)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    window.focus(&this.focus_handle, cx);
                    let idx = this.char_index_for_mouse_x(ev.position.x);
                    if ev.click_count >= 3 {
                        this.selection_anchor = Some(0);
                        this.cursor = this.char_len();
                        this.is_selecting = false;
                    } else if ev.click_count == 2 {
                        this.select_word_at(idx);
                        this.is_selecting = false;
                    } else {
                        this.move_cursor(idx, ev.modifiers.shift);
                        this.is_selecting = true;
                    }
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _window, cx| {
                if this.is_selecting && ev.pressed_button == Some(MouseButton::Left) {
                    let idx = this.char_index_for_mouse_x(ev.position.x);
                    if this.selection_anchor.is_none() {
                        this.selection_anchor = Some(this.cursor);
                    }
                    if this.cursor != idx {
                        this.cursor = idx;
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _window, _cx| {
                    this.is_selecting = false;
                }),
            )
            .on_key_down(cx.listener(Self::handle_key_down))
            .w_full()
            .min_w(px(0.0))
            .h(px(if self.bare { 26.0 } else { 30.0 }))
            .px(px(if self.bare { 4.0 } else { 10.0 }))
            .when(!self.bare, |d| {
                d.rounded(px(5.0))
                    .bg(t.bg_input)
                    .border_1()
                    .border_color(if focused { t.accent } else { t.border_control })
            })
            .flex()
            .items_center()
            .overflow_hidden()
            .cursor_text()
            .child(text_canvas)
            .into_any_element()
    }
}

impl Render for FluentTextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self
            .theme
            .unwrap_or_else(|| FluentTheme::from_mode(self.theme_mode));
        let focused = self.focus_handle.is_focused(window);
        let font = window.text_style().font();

        if self.multiline {
            self.render_multiline(t, font, focused, cx)
        } else {
            self.render_single_line(t, font, focused, cx)
        }
    }
}
