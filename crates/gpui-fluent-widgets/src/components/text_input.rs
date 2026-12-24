mod editing;
mod render;
mod resize;

pub use resize::{end_textbox_resize, handle_textbox_resize_move};

use crate::common::theme::{FluentTheme, ThemeMode};
use gpui::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum TextInputEvent {
    Changed(String),
    Submit(String),
}

struct PaintLayout {
    bounds: Bounds<Pixels>,
    shaped: ShapedLine,
    scroll_x: f32,
}

struct MultiLineLayout {
    bounds: Bounds<Pixels>,
    lines: Vec<(usize, usize, ShapedLine)>, // (start_char, len_chars, shaped)
    line_h: f32,
    scroll_y: f32,
}

/// Production-grade GPUI `Entity` text input using `window.text_system().shape_line(...)`:
/// - Supports both single-line inputs and true multiline textareas (zero newlines passed to `shape_line`)
/// - Pixel-exact caret rendering, click/drag selection across lines, double-click word, triple-click all
/// - Optional `read_only` mode for selectable/copyable output boxes (e.g. translation test result)
/// - Full Undo/Redo (`Ctrl+Z`, `Ctrl+Y`, `Ctrl+Shift+Z`) & clipboard (`Ctrl+A/C/X/V`)
pub struct FluentTextInput {
    value: String,
    placeholder: SharedString,
    masked: bool,
    multiline: bool,
    read_only: bool,
    bare: bool,
    resizable: bool,
    height_px: f32,
    min_height_px: f32,
    max_height_px: f32,
    theme: Option<FluentTheme>,
    theme_mode: ThemeMode,
    focus_handle: FocusHandle,
    /// Character index (0..=self.char_len())
    cursor: usize,
    /// Optional selection anchor (character index)
    selection_anchor: Option<usize>,
    is_selecting: bool,
    scroll_x: f32,
    scroll_y: f32,
    undo_stack: Vec<(String, usize)>,
    redo_stack: Vec<(String, usize)>,
    last_layout: Rc<RefCell<Option<PaintLayout>>>,
    last_ml_layout: Rc<RefCell<Option<MultiLineLayout>>>,
}

impl EventEmitter<TextInputEvent> for FluentTextInput {}

impl Focusable for FluentTextInput {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl FluentTextInput {
    pub fn new(
        initial: impl Into<String>,
        placeholder: impl Into<SharedString>,
        masked: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let value = initial.into();
        let len = value.chars().count();
        Self {
            value,
            placeholder: placeholder.into(),
            masked,
            multiline: false,
            read_only: false,
            bare: false,
            resizable: false,
            height_px: 30.0,
            min_height_px: 30.0,
            max_height_px: 420.0,
            theme: None,
            theme_mode: ThemeMode::Dark,
            focus_handle: cx.focus_handle(),
            cursor: len,
            selection_anchor: None,
            is_selecting: false,
            scroll_x: 0.0,
            scroll_y: 0.0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_layout: Rc::new(RefCell::new(None)),
            last_ml_layout: Rc::new(RefCell::new(None)),
        }
    }

    pub fn new_multiline(
        initial: impl Into<String>,
        placeholder: impl Into<SharedString>,
        height_px: f32,
        read_only: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut inp = Self::new(initial, placeholder, false, cx);
        let h = height_px.max(56.0);
        inp.multiline = true;
        inp.read_only = read_only;
        inp.height_px = h;
        inp.min_height_px = 56.0_f32.min(h);
        inp.max_height_px = 480.0;
        inp.cursor = 0;
        inp
    }

    /// Creates a multiline textarea with optional vertical drag-to-resize grip enabled.
    pub fn new_multiline_resizable(
        initial: impl Into<String>,
        placeholder: impl Into<SharedString>,
        height_px: f32,
        min_height_px: f32,
        max_height_px: f32,
        read_only: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut inp = Self::new_multiline(initial, placeholder, height_px, read_only, cx);
        inp.resizable = true;
        inp.min_height_px = min_height_px.max(48.0);
        inp.max_height_px = max_height_px.max(inp.min_height_px + 20.0);
        inp.height_px = height_px.clamp(inp.min_height_px, inp.max_height_px);
        inp
    }

    /// Enables or disables drag-to-resize on multiline textboxes.
    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn set_resizable(&mut self, resizable: bool, cx: &mut Context<Self>) {
        self.resizable = resizable;
        cx.notify();
    }

    pub fn is_resizable(&self) -> bool {
        self.resizable
    }

    pub fn height_px(&self) -> f32 {
        self.height_px
    }

    pub fn set_height_px(&mut self, height_px: f32, cx: &mut Context<Self>) {
        self.height_px = height_px.clamp(self.min_height_px, self.max_height_px);
        cx.notify();
    }

    /// Removes outer border/background when embedded inside shells such as `search_line_edit`
    /// or `editable_combo_box`, preventing double borders.
    pub fn with_bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        self.masked = masked;
        cx.notify();
    }

    pub fn with_theme(mut self, theme: FluentTheme) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn set_theme(&mut self, theme: FluentTheme, cx: &mut Context<Self>) {
        self.theme = Some(theme);
        cx.notify();
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.value = value.into();
        self.cursor = self.value.chars().count();
        self.selection_anchor = None;
        self.scroll_x = 0.0;
        self.undo_stack.clear();
        self.redo_stack.clear();
        cx.notify();
    }

    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.selection_anchor = Some(0);
        self.cursor = self.char_len();
        cx.notify();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        self.theme = None;
    }

    pub(crate) fn sanitize_for_single_line(text: &str) -> String {
        text.chars()
            .map(|c| match c {
                '\n' => '↵',
                '\r' => ' ',
                _ => c,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::FluentTextInput;

    #[test]
    fn sanitize_single_line_strips_newlines_with_1_to_1_char_count() {
        let raw = "localhost\n127.0.0.1\r\n::1";
        let safe = FluentTextInput::sanitize_for_single_line(raw);
        assert!(!safe.contains('\n'));
        assert!(!safe.contains('\r'));
        assert_eq!(safe.chars().count(), raw.chars().count());
    }
}
