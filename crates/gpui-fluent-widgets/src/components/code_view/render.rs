use super::syntax::SyntaxPalette;
use super::{CodeLayout, FluentCodeView};
use crate::common::color::rgba_with_alpha;
use crate::common::icons::fluent_icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;
use std::time::Duration;

struct CodeCanvasArgs {
    raw_lines: Vec<String>,
    offsets: Vec<(usize, usize)>,
    tokenized: Vec<Vec<(usize, usize, Rgba)>>,
    font: Font,
    palette_plain: Rgba,
    focused: bool,
    digits: usize,
    gutter_w: f32,
    line_h_f: f32,
}

#[derive(Clone, Copy)]
struct ScrollbarGeometry {
    size_px: f32,
    offset_frac: f32,
    thumb_ratio: f32,
}

#[derive(Clone, Copy)]
struct ScrollbarColors {
    thumb: Rgba,
    thumb_hover: Rgba,
    track_bg: Rgba,
}

impl FluentCodeView {
    fn build_code_canvas(&self, args: CodeCanvasArgs) -> AnyElement {
        let t = self.theme;
        let sel_chars = self.selection_range();
        let cursor_char = self.cursor;
        let sel_bg = rgba_with_alpha(t.accent, 0.30);
        let accent = t.accent;
        let gutter_col = t.text_muted;
        let gutter_sep = t.border_subtle;
        let show_ln = self.show_line_numbers;
        let font_sz = self.font_size_px;
        let scroll_y = self.scroll_y;
        let scroll_x = self.scroll_x;
        let layout_store = Rc::clone(&self.layout);

        let CodeCanvasArgs {
            raw_lines,
            offsets,
            tokenized,
            font,
            palette_plain,
            focused,
            digits,
            gutter_w,
            line_h_f,
        } = args;

        canvas(
            move |bounds, window, _cx| {
                let mut shaped_lines = Vec::with_capacity(raw_lines.len());
                let mut gutter_lines =
                    Vec::with_capacity(if show_ln { raw_lines.len() } else { 0 });
                let mut max_line_w = 0.0_f32;

                for (i, ((line_str, (sc, c_len)), spans)) in raw_lines
                    .iter()
                    .zip(offsets.iter())
                    .zip(tokenized.iter())
                    .enumerate()
                {
                    let runs: Vec<TextRun> = if line_str.is_empty() {
                        Vec::new()
                    } else if spans.is_empty() {
                        vec![TextRun {
                            len: line_str.len(),
                            font: font.clone(),
                            color: palette_plain.into(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        }]
                    } else {
                        spans
                            .iter()
                            .filter_map(|(s, e, col)| {
                                let seg_len = e.saturating_sub(*s);
                                (seg_len > 0).then(|| TextRun {
                                    len: seg_len,
                                    font: font.clone(),
                                    color: (*col).into(),
                                    background_color: None,
                                    underline: None,
                                    strikethrough: None,
                                })
                            })
                            .collect()
                    };
                    let shaped = window.text_system().shape_line(
                        line_str.clone().into(),
                        px(font_sz),
                        &runs,
                        None,
                    );
                    max_line_w = max_line_w.max(f32::from(shaped.width) + 24.0);
                    shaped_lines.push((*sc, *c_len, shaped));

                    if show_ln {
                        let ln_str = format!("{:>width$}", i + 1, width = digits);
                        let ln_run = TextRun {
                            len: ln_str.len(),
                            font: font.clone(),
                            color: gutter_col.into(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        let ln_shaped = window.text_system().shape_line(
                            ln_str.into(),
                            px(font_sz * 0.92),
                            &[ln_run],
                            None,
                        );
                        gutter_lines.push(ln_shaped);
                    }
                }

                let vh = f32::from(bounds.size.height).max(line_h_f);
                let vw = (f32::from(bounds.size.width) - gutter_w).max(1.0);
                let total_h = shaped_lines.len() as f32 * line_h_f;
                let max_sy = (total_h - vh).max(0.0);
                let max_sx = (max_line_w - vw).max(0.0);
                let clamped_sy = scroll_y.clamp(0.0, max_sy);
                let clamped_sx = scroll_x.clamp(0.0, max_sx);
                (
                    bounds,
                    shaped_lines,
                    gutter_lines,
                    clamped_sy,
                    clamped_sx,
                    max_line_w,
                    max_sy,
                    max_sx,
                    vh,
                    vw,
                    total_h,
                )
            },
            move |bounds,
                  (
                      b,
                      shaped_lines,
                      gutter_lines,
                      sy,
                      sx,
                      max_line_w,
                      max_sy,
                      max_sx,
                      vh,
                      vw,
                      total_h,
                  ),
                  window,
                  cx| {
                let line_h = px(line_h_f);
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    if show_ln {
                        // Subtle gutter divider line
                        window.paint_quad(fill(
                            Bounds::new(
                                point(b.origin.x + px(gutter_w - 6.0), b.origin.y),
                                size(px(1.0), b.size.height),
                            ),
                            gutter_sep,
                        ));
                    }

                    let code_x = b.origin.x + px(gutter_w);
                    for (i, (sc, len, shaped)) in shaped_lines.iter().enumerate() {
                        let y = b.origin.y + px(i as f32 * line_h_f - sy);
                        if f32::from(y + line_h) < f32::from(b.origin.y)
                            || f32::from(y) > f32::from(b.origin.y + b.size.height)
                        {
                            continue;
                        }

                        // Gutter line number
                        if show_ln
                            && let Some(ln) = gutter_lines.get(i)
                        {
                            let _ = ln.paint(
                                point(b.origin.x + px(2.0), y + px(1.0)),
                                line_h,
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            );
                        }

                        // Selection background
                        if let Some((sa, sb)) = sel_chars {
                            let ls = *sc;
                            let le = sc + len;
                            let line_selected = sb > ls && sa <= le && (sa < le || sb > le);
                            if line_selected {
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
                                let x1 = f32::from(shaped.x_for_index(ba)) - sx;
                                let mut x2 = f32::from(shaped.x_for_index(bb)) - sx;
                                if sb > le {
                                    x2 += 7.0;
                                }
                                let draw_x = (f32::from(code_x) + x1).max(f32::from(code_x));
                                let draw_w = ((f32::from(code_x) + x2) - draw_x).max(4.0);
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(px(draw_x), y + px(1.0)),
                                        size(px(draw_w), px(line_h_f - 2.0)),
                                    ),
                                    sel_bg,
                                ));
                            }
                        }

                        // Code line paint (clipped to right of gutter)
                        let code_clip = Bounds::new(
                            point(code_x, b.origin.y),
                            size((b.size.width - px(gutter_w)).max(px(0.0)), b.size.height),
                        );
                        window.with_content_mask(
                            Some(ContentMask { bounds: code_clip }),
                            |window| {
                                let _ = shaped.paint(
                                    point(code_x - px(sx), y),
                                    line_h,
                                    TextAlign::Left,
                                    None,
                                    window,
                                    cx,
                                );

                                // Caret when focused
                                if focused && cursor_char >= *sc && cursor_char <= sc + len {
                                    let local_c = cursor_char - sc;
                                    let line_text = shaped.text.as_ref();
                                    let cb = line_text
                                        .char_indices()
                                        .nth(local_c)
                                        .map(|(bi, _)| bi)
                                        .unwrap_or(line_text.len());
                                    let cx_px = f32::from(shaped.x_for_index(cb)) - sx;
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(code_x + px(cx_px), y + px(2.0)),
                                            size(px(1.5), px(line_h_f - 4.0)),
                                        ),
                                        accent,
                                    ));
                                }
                            },
                        );
                    }
                });

                *layout_store.borrow_mut() = Some(CodeLayout {
                    bounds: b,
                    gutter_w,
                    lines: shaped_lines,
                    line_h: line_h_f,
                    scroll_y: sy,
                    scroll_x: sx,
                    max_line_w,
                    max_sy,
                    max_sx,
                    viewport_h: vh,
                    viewport_w: vw,
                    total_h,
                });
            },
        )
        .size_full()
        .into_any_element()
    }

    fn render_header(
        &self,
        lang_label: SharedString,
        header_title: SharedString,
        copied: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        div()
            .px(px(12.0))
            .py(px(6.0))
            .bg(t.bg_control)
            .border_b_1()
            .border_color(t.border_subtle)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .child(
                        div()
                            .px(px(6.0))
                            .py(px(1.5))
                            .rounded(px(4.0))
                            .bg(rgba_with_alpha(t.accent, 0.16))
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.accent)
                            .child(lang_label),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(t.text_muted)
                            .child(header_title),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!(
                        "code-copy-{:?}",
                        self.focus_handle
                    )))
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if copied { t.success } else { t.text_secondary })
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.bg_control_hover).text_color(t.text_primary))
                    .child(fluent_icon(
                        if copied { "check" } else { "copy" },
                        11.0,
                        if copied { t.success } else { t.text_secondary },
                    ))
                    .child(if copied { "Copied" } else { "Copy" })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.copy_to_clipboard(true, cx);
                    })),
            )
    }

    fn render_v_scrollbar(
        &self,
        geom: ScrollbarGeometry,
        colors: ScrollbarColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.theme;
        let v_dragging = self.v_drag.is_some();
        let v_bounds_store = Rc::clone(&self.v_track_bounds);
        div()
            .id(SharedString::from(format!(
                "code-vbar-{:?}",
                self.focus_handle
            )))
            .relative()
            .w(px(geom.size_px))
            .h_full()
            .bg(colors.track_bg)
            .border_l_1()
            .border_color(t.border_subtle)
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(Self::handle_vbar_mouse_down),
            )
            .child(
                canvas(
                    move |bounds, _, _| {
                        *v_bounds_store.borrow_mut() = Some(bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .left(px(3.0))
                    .right(px(3.0))
                    .top(relative(geom.offset_frac))
                    .h(relative(geom.thumb_ratio))
                    .min_h(px(18.0))
                    .rounded(px(999.0))
                    .bg(if v_dragging { t.accent } else { colors.thumb })
                    .hover(move |s| {
                        s.bg(if v_dragging {
                            t.accent
                        } else {
                            colors.thumb_hover
                        })
                    }),
            )
            .into_any_element()
    }

    fn render_h_scrollbar(
        &self,
        geom: ScrollbarGeometry,
        v_corner_w: Option<f32>,
        colors: ScrollbarColors,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let h_dragging = self.h_drag.is_some();
        let h_bounds_store = Rc::clone(&self.h_track_bounds);
        div()
            .w_full()
            .h(px(geom.size_px))
            .bg(colors.track_bg)
            .border_t_1()
            .border_color(t.border_subtle)
            .flex()
            .flex_row()
            .child(
                div()
                    .id(SharedString::from(format!(
                        "code-hbar-{:?}",
                        self.focus_handle
                    )))
                    .relative()
                    .flex_1()
                    .h_full()
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(Self::handle_hbar_mouse_down),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                *h_bounds_store.borrow_mut() = Some(bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(3.0))
                            .bottom(px(3.0))
                            .left(relative(geom.offset_frac))
                            .w(relative(geom.thumb_ratio))
                            .min_w(px(24.0))
                            .rounded(px(999.0))
                            .bg(if h_dragging { t.accent } else { colors.thumb })
                            .hover(move |s| {
                                s.bg(if h_dragging {
                                    t.accent
                                } else {
                                    colors.thumb_hover
                                })
                            }),
                    ),
            )
            .when_some(v_corner_w, |row, w| {
                row.child(
                    div()
                        .w(px(w))
                        .h_full()
                        .border_l_1()
                        .border_color(t.border_subtle),
                )
            })
    }
}

impl Render for FluentCodeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let palette = SyntaxPalette::for_theme(t);
        let focused = self.focus_handle.is_focused(window);
        let show_ln = self.show_line_numbers;
        let font_sz = self.font_size_px;
        let line_h_f = (font_sz * 1.58).round();
        let lang_label = self.highlighter.label();

        #[cfg(target_os = "windows")]
        let mono_family = "Cascadia Code";
        #[cfg(target_os = "macos")]
        let mono_family = "Menlo";
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let mono_family = "monospace";

        let font = Font {
            family: mono_family.into(),
            features: FontFeatures::default(),
            fallbacks: Some(FontFallbacks::from_fonts(vec![
                "Consolas".to_string(),
                "JetBrains Mono".to_string(),
                "Courier New".to_string(),
                "monospace".to_string(),
            ])),
            weight: FontWeight::NORMAL,
            style: FontStyle::Normal,
        };

        let raw_lines: Vec<String> = self
            .code
            .split('\n')
            .map(|s| s.trim_end_matches('\r').to_string())
            .collect();
        let line_count = raw_lines.len().max(1);
        let digits = line_count.to_string().len().max(2);
        let gutter_w = if show_ln {
            (digits as f32 * (font_sz * 0.65) + 18.0).ceil()
        } else {
            0.0
        };

        // Precompute character offsets per line (accounting for '\n' separator).
        let mut offsets = Vec::with_capacity(raw_lines.len());
        let mut running_char = 0usize;
        for line in &raw_lines {
            let c_len = line.chars().count();
            offsets.push((running_char, c_len));
            running_char += c_len + 1;
        }

        // Pre-tokenize syntax runs for every line.
        let mut lex_state = 0u64;
        let tokenized: Vec<Vec<(usize, usize, Rgba)>> = raw_lines
            .iter()
            .map(|line| {
                self.highlighter
                    .tokenize_line(line, &mut lex_state)
                    .into_iter()
                    .map(|sp| (sp.start, sp.end, palette.color(sp.kind)))
                    .collect()
            })
            .collect();

        let content_h = (line_count as f32 * line_h_f + 16.0).ceil();
        let box_h = content_h.min(self.max_height_px);
        let longest_chars = raw_lines
            .iter()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0);
        let (est_max_line_w, est_vw, est_vh, est_total_h) = {
            let b = self.layout.borrow();
            if let Some(l) = b.as_ref() {
                (l.max_line_w, l.viewport_w, l.viewport_h, l.total_h)
            } else {
                (
                    longest_chars as f32 * (font_sz * 0.62) + 24.0,
                    540.0,
                    (box_h - 16.0).max(line_h_f),
                    line_count as f32 * line_h_f,
                )
            }
        };
        let total_h_cur = line_count as f32 * line_h_f;
        let est_max_sy =
            (total_h_cur.max(est_total_h) - est_vh.min(box_h - 16.0).max(line_h_f)).max(0.0);
        let est_max_sx = (est_max_line_w - est_vw).max(0.0);
        let needs_v = self.show_scrollbars && est_max_sy > 1.0;
        let needs_h = self.show_scrollbars && est_max_sx > 1.0;
        let v_bar_w = if needs_v { 12.0 } else { 0.0 };
        let h_bar_h = if needs_h { 12.0 } else { 0.0 };
        let outer_body_h = (box_h + h_bar_h).min(self.max_height_px + h_bar_h);

        let code_canvas = self.build_code_canvas(CodeCanvasArgs {
            raw_lines,
            offsets,
            tokenized,
            font,
            palette_plain: palette.plain,
            focused,
            digits,
            gutter_w,
            line_h_f,
        });

        let copied = self
            .copied_at
            .is_some_and(|at| at.elapsed() < Duration::from_millis(1600));
        let header_title = self
            .title
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{} (select or Ctrl+C)", lang_label)));

        // Scrollbar thumb geometry
        let v_thumb_ratio = if total_h_cur > 1.0 {
            (est_vh / total_h_cur).clamp(0.12, 1.0)
        } else {
            1.0
        };
        let v_scroll_frac = if est_max_sy > 0.1 {
            (self.scroll_y / est_max_sy).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let v_thumb_top_frac = v_scroll_frac * (1.0 - v_thumb_ratio);

        let h_thumb_ratio = if est_max_line_w > 1.0 {
            (est_vw / est_max_line_w).clamp(0.12, 1.0)
        } else {
            1.0
        };
        let h_scroll_frac = if est_max_sx > 0.1 {
            (self.scroll_x / est_max_sx).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let h_thumb_left_frac = h_scroll_frac * (1.0 - h_thumb_ratio);

        let sb_colors = ScrollbarColors {
            thumb: rgba_with_alpha(t.text_muted, if t.is_dark { 0.45 } else { 0.38 }),
            thumb_hover: rgba_with_alpha(t.text_secondary, if t.is_dark { 0.72 } else { 0.62 }),
            track_bg: rgba_with_alpha(t.bg_control, 0.45),
        };

        let header = self
            .show_header
            .then(|| self.render_header(lang_label, header_title, copied, cx));
        let v_bar = needs_v.then(|| {
            self.render_v_scrollbar(
                ScrollbarGeometry {
                    size_px: v_bar_w,
                    offset_frac: v_thumb_top_frac,
                    thumb_ratio: v_thumb_ratio,
                },
                sb_colors,
                cx,
            )
        });
        let h_bar = needs_h.then(|| {
            self.render_h_scrollbar(
                ScrollbarGeometry {
                    size_px: h_bar_h,
                    offset_frac: h_thumb_left_frac,
                    thumb_ratio: h_thumb_ratio,
                },
                needs_v.then_some(v_bar_w),
                sb_colors,
                cx,
            )
        });

        div()
            .w_full()
            .rounded(px(6.0))
            .bg(if t.is_dark {
                rgb(0x16181d)
            } else {
                rgb(0xf8f9fb)
            })
            .border_1()
            .border_color(if focused { t.accent } else { t.border_subtle })
            .overflow_hidden()
            .flex()
            .flex_col()
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .when_some(header, |d, el| d.child(el))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(outer_body_h))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .flex()
                            .flex_row()
                            .child(
                                div()
                                    .id(SharedString::from(format!(
                                        "code-body-{:?}",
                                        self.focus_handle
                                    )))
                                    .track_focus(&self.focus_handle)
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .h_full()
                                    .px(px(10.0))
                                    .py(px(8.0))
                                    .overflow_hidden()
                                    .cursor_text()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(Self::handle_body_mouse_down),
                                    )
                                    .on_scroll(cx.listener(Self::handle_body_scroll))
                                    .on_key_down(cx.listener(Self::handle_key_down))
                                    .child(code_canvas),
                            )
                            .when_some(v_bar, |d, el| d.child(el)),
                    )
                    .when_some(h_bar, |d, el| d.child(el)),
            )
    }
}
