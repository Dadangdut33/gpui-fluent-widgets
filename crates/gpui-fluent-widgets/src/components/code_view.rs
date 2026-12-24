mod input;
mod render;
mod syntax;

pub use syntax::{
    CodeLanguage, CustomLanguageSpec, CustomTokenizer, SyntaxSpan, SyntaxTokenKind,
};

use crate::common::theme::FluentTheme;
use gpui::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;
use syntax::CodeHighlightSource;

struct CodeLayout {
    bounds: Bounds<Pixels>,
    gutter_w: f32,
    lines: Vec<(usize, usize, ShapedLine)>, // (start_char, len_chars, shaped)
    line_h: f32,
    scroll_y: f32,
    scroll_x: f32,
    max_line_w: f32,
    max_sy: f32,
    max_sx: f32,
    viewport_h: f32,
    viewport_w: f32,
    total_h: f32,
}

/// Interactive, syntax-highlighted, selectable and copyable code block (`CodeHighlight` / `FluentCodeView`).
///
/// Supports:
/// - Built-in syntax coloring for 19 languages (`Rust`, `Python`, `JavaScript`, `TypeScript`,
///   `Json`, `Toml`, `Yaml`, `Html`, `Css`, `Sql`, `Shell`, `C`, `Cpp`, `Go`, `Java`, `CSharp`,
///   `Markdown`, `Diff`, and `PlainText`) adapting to Dark and Light [`FluentTheme`] palettes
/// - Extensible highlighting for any other language via [`CustomLanguageSpec`] or [`CustomTokenizer`]
/// - Click, drag, double-click word, triple-click line, Shift+Arrow, `Ctrl+A`, and `Ctrl+C` selection
/// - Optional line numbers gutter, filename header, and one-click Copy button with live feedback
/// - Vertical and horizontal scrolling with interactive Fluent scrollbars when content overflows
pub struct FluentCodeView {
    code: String,
    highlighter: CodeHighlightSource,
    title: Option<SharedString>,
    show_header: bool,
    show_line_numbers: bool,
    show_scrollbars: bool,
    /// Optional smooth scroll override (`None` inherits `self.theme.scroll.smooth`).
    pub smooth_scroll: Option<bool>,
    font_size_px: f32,
    max_height_px: f32,
    theme: FluentTheme,
    focus_handle: FocusHandle,
    cursor: usize,
    selection_anchor: Option<usize>,
    is_selecting: bool,
    scroll_y: f32,
    scroll_x: f32,
    v_drag: Option<(f32, f32)>,
    h_drag: Option<(f32, f32)>,
    copied_at: Option<Instant>,
    layout: Rc<RefCell<Option<CodeLayout>>>,
    v_track_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    h_track_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
}

impl Focusable for FluentCodeView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl FluentCodeView {
    pub fn new(code: impl Into<String>, theme: FluentTheme, cx: &mut Context<Self>) -> Self {
        Self {
            code: code.into(),
            highlighter: CodeHighlightSource::BuiltIn(CodeLanguage::Rust),
            title: None,
            show_header: true,
            show_line_numbers: true,
            show_scrollbars: true,
            smooth_scroll: None,
            font_size_px: 12.0,
            max_height_px: 340.0,
            theme,
            focus_handle: cx.focus_handle(),
            cursor: 0,
            selection_anchor: None,
            is_selecting: false,
            scroll_y: 0.0,
            scroll_x: 0.0,
            v_drag: None,
            h_drag: None,
            copied_at: None,
            layout: Rc::new(RefCell::new(None)),
            v_track_bounds: Rc::new(RefCell::new(None)),
            h_track_bounds: Rc::new(RefCell::new(None)),
        }
    }

    pub fn with_language(mut self, language: CodeLanguage) -> Self {
        self.highlighter = CodeHighlightSource::BuiltIn(language);
        self
    }

    /// Sets the language by name or file extension (e.g. `"tsx"`, `"python"`, `"toml"`).
    pub fn with_language_from_name(mut self, name: &str) -> Self {
        self.highlighter = CodeHighlightSource::BuiltIn(CodeLanguage::from_name(name));
        self
    }

    /// Infers the language from a filename or path (e.g. `"Cargo.toml"`, `"src/app.py"`).
    pub fn with_language_from_filename(mut self, filename: &str) -> Self {
        self.highlighter = CodeHighlightSource::BuiltIn(CodeLanguage::from_filename(filename));
        self
    }

    /// Configures a declarative custom language (e.g. Zig, Lua, Swift, GLSL, or a DSL).
    pub fn with_custom_language(mut self, spec: CustomLanguageSpec) -> Self {
        self.highlighter = CodeHighlightSource::CustomSpec(Arc::new(spec));
        self
    }

    /// Configures an arbitrary line-by-line custom tokenizer with a custom badge label.
    pub fn with_custom_tokenizer(
        mut self,
        label: impl Into<SharedString>,
        tokenizer: CustomTokenizer,
    ) -> Self {
        self.highlighter = CodeHighlightSource::CustomFn {
            label: label.into(),
            tokenizer,
        };
        self
    }

    pub fn with_title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn with_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    pub fn with_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    pub fn with_scrollbars(mut self, show: bool) -> Self {
        self.show_scrollbars = show;
        self
    }

    pub fn with_smooth_scroll(mut self, smooth: Option<bool>) -> Self {
        self.smooth_scroll = smooth;
        self
    }

    pub fn set_show_scrollbars(&mut self, show: bool, cx: &mut Context<Self>) {
        if self.show_scrollbars != show {
            self.show_scrollbars = show;
            cx.notify();
        }
    }

    pub fn with_font_size(mut self, size_px: f32) -> Self {
        self.font_size_px = size_px.clamp(10.0, 20.0);
        self
    }

    pub fn with_max_height(mut self, max_h: f32) -> Self {
        self.max_height_px = max_h.max(80.0);
        self
    }

    pub fn set_theme(&mut self, theme: FluentTheme, cx: &mut Context<Self>) {
        if self.theme.is_dark != theme.is_dark
            || self.theme.accent != theme.accent
            || self.theme.bg_canvas != theme.bg_canvas
            || self.theme.bg_control != theme.bg_control
        {
            self.theme = theme;
            cx.notify();
        }
    }

    pub fn set_show_line_numbers(&mut self, show: bool, cx: &mut Context<Self>) {
        if self.show_line_numbers != show {
            self.show_line_numbers = show;
            cx.notify();
        }
    }

    pub fn set_language(&mut self, language: CodeLanguage, cx: &mut Context<Self>) {
        if !matches!(self.highlighter, CodeHighlightSource::BuiltIn(cur) if cur == language) {
            self.highlighter = CodeHighlightSource::BuiltIn(language);
            cx.notify();
        }
    }

    pub fn set_language_from_name(&mut self, name: &str, cx: &mut Context<Self>) {
        self.set_language(CodeLanguage::from_name(name), cx);
    }

    pub fn set_language_from_filename(&mut self, filename: &str, cx: &mut Context<Self>) {
        self.set_language(CodeLanguage::from_filename(filename), cx);
    }

    pub fn set_custom_language(&mut self, spec: CustomLanguageSpec, cx: &mut Context<Self>) {
        self.highlighter = CodeHighlightSource::CustomSpec(Arc::new(spec));
        cx.notify();
    }

    pub fn set_custom_tokenizer(
        &mut self,
        label: impl Into<SharedString>,
        tokenizer: CustomTokenizer,
        cx: &mut Context<Self>,
    ) {
        self.highlighter = CodeHighlightSource::CustomFn {
            label: label.into(),
            tokenizer,
        };
        cx.notify();
    }

    pub fn set_title(&mut self, title: Option<SharedString>, cx: &mut Context<Self>) {
        if self.title != title {
            self.title = title;
            cx.notify();
        }
    }

    pub fn language(&self) -> CodeLanguage {
        self.highlighter.built_in()
    }

    pub fn language_label(&self) -> SharedString {
        self.highlighter.label()
    }

    pub fn set_code(&mut self, code: impl Into<String>, cx: &mut Context<Self>) {
        let next = code.into();
        if self.code != next {
            self.code = next;
            let max_c = self.char_len();
            self.cursor = self.cursor.min(max_c);
            if let Some(a) = self.selection_anchor {
                self.selection_anchor = Some(a.min(max_c));
            }
            self.scroll_y = 0.0;
            self.scroll_x = 0.0;
            cx.notify();
        }
    }

    pub fn code(&self) -> &str {
        &self.code
    }
}
