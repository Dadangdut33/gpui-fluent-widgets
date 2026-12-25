mod c_family;
mod custom;
mod data_formats;
mod python;
mod rust;
mod scan;
mod sql_shell;
mod web_markup;

use crate::common::theme::FluentTheme;
use c_family::{CFamilyFlavor, tokenize_c_family_line};
use custom::tokenize_custom_spec_line;
use data_formats::{tokenize_json_line, tokenize_toml_line, tokenize_yaml_line};
use gpui::*;
use python::tokenize_python_line;
use rust::tokenize_rust_line;
use scan::push_span;
use sql_shell::{tokenize_shell_line, tokenize_sql_line};
use std::sync::Arc;
use web_markup::{
    tokenize_css_line, tokenize_diff_line, tokenize_html_line, tokenize_markdown_line,
};

/// Built-in syntax highlighting languages supported by [`super::FluentCodeView`].
///
/// For any language not listed here (e.g., Zig, Lua, Swift, Kotlin, GLSL, or a custom DSL), use
/// [`CustomLanguageSpec`] with [`super::FluentCodeView::with_custom_language`] or bring an
/// arbitrary parser via [`CustomTokenizer`] and [`super::FluentCodeView::with_custom_tokenizer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CodeLanguage {
    #[default]
    Rust,
    Python,
    JavaScript,
    TypeScript,
    Json,
    Toml,
    Yaml,
    Html,
    Css,
    Sql,
    Shell,
    C,
    Cpp,
    Go,
    Java,
    CSharp,
    Markdown,
    Diff,
    PlainText,
}

impl CodeLanguage {
    /// All built-in languages in display order.
    pub const ALL: &'static [Self] = &[
        Self::Rust,
        Self::Python,
        Self::JavaScript,
        Self::TypeScript,
        Self::Json,
        Self::Toml,
        Self::Yaml,
        Self::Html,
        Self::Css,
        Self::Sql,
        Self::Shell,
        Self::C,
        Self::Cpp,
        Self::Go,
        Self::Java,
        Self::CSharp,
        Self::Markdown,
        Self::Diff,
        Self::PlainText,
    ];

    /// Display badge label rendered in the code header.
    pub fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Json => "JSON",
            Self::Toml => "TOML",
            Self::Yaml => "YAML",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Sql => "SQL",
            Self::Shell => "Shell",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Go => "Go",
            Self::Java => "Java",
            Self::CSharp => "C#",
            Self::Markdown => "Markdown",
            Self::Diff => "Diff",
            Self::PlainText => "Text",
        }
    }

    /// Parses a language name, alias, or file extension (case-insensitive), falling back to
    /// [`Self::PlainText`].
    pub fn from_name(name: &str) -> Self {
        let normalized = name.trim().trim_start_matches('.').to_ascii_lowercase();
        match normalized.as_str() {
            "rs" | "rust" => Self::Rust,
            "py" | "pyw" | "pyi" | "python" => Self::Python,
            "js" | "jsx" | "mjs" | "cjs" | "javascript" => Self::JavaScript,
            "ts" | "tsx" | "mts" | "cts" | "typescript" => Self::TypeScript,
            "json" | "jsonc" | "json5" => Self::Json,
            "toml" => Self::Toml,
            "yml" | "yaml" => Self::Yaml,
            "htm" | "html" | "xml" | "svg" | "xhtml" => Self::Html,
            "css" | "scss" | "sass" | "less" => Self::Css,
            "sql" | "psql" | "sqlite" | "mysql" => Self::Sql,
            "sh" | "bash" | "zsh" | "fish" | "shell" | "ps1" | "powershell" | "pwsh" | "bat"
            | "cmd" => Self::Shell,
            "c" | "h" => Self::C,
            "cpp" | "cc" | "cxx" | "c++" | "hpp" | "hh" | "hxx" => Self::Cpp,
            "go" | "golang" => Self::Go,
            "java" => Self::Java,
            "cs" | "csharp" | "c#" => Self::CSharp,
            "md" | "markdown" | "mdx" => Self::Markdown,
            "diff" | "patch" => Self::Diff,
            _ => Self::PlainText,
        }
    }

    /// Infers a built-in language from a file name or path (e.g. `"Cargo.toml"`, `"src/app.tsx"`).
    pub fn from_filename(filename: &str) -> Self {
        let base = filename
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(filename)
            .trim();
        let lower = base.to_ascii_lowercase();
        match lower.as_str() {
            "cargo.lock" => return Self::Toml,
            "makefile" | ".bashrc" | ".zshrc" | ".profile" => return Self::Shell,
            _ => {}
        }
        if let Some((_, ext)) = base.rsplit_once('.') {
            Self::from_name(ext)
        } else {
            Self::from_name(base)
        }
    }
}

/// Semantic syntax token classification used by built-in and custom highlighters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SyntaxTokenKind {
    Plain,
    Keyword,
    TypeName,
    Function,
    Macro,
    String,
    Comment,
    Number,
    Lifetime,
    Attribute,
    Punctuation,
    Property,
    Tag,
    Added,
    Removed,
}

/// Byte-range syntax token span within a single source line (`start..end`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxSpan {
    pub start: usize,
    pub end: usize,
    pub kind: SyntaxTokenKind,
}

impl SyntaxSpan {
    pub const fn new(start: usize, end: usize, kind: SyntaxTokenKind) -> Self {
        Self { start, end, kind }
    }
}

/// Arbitrary line-by-line custom tokenizer closure.
///
/// Receives `(line, state)` where `state` persists across lines (starting at `0`) so custom
/// highlighters can track multi-line comments, heredocs, or strings. Returned spans are
/// automatically clamped to valid UTF-8 boundaries and gap-filled with [`SyntaxTokenKind::Plain`].
pub type CustomTokenizer = Arc<dyn Fn(&str, &mut u64) -> Vec<SyntaxSpan> + Send + Sync>;

/// Declarative rule specification for adding syntax highlighting for any extra language
/// (e.g., Zig, Lua, Swift, Kotlin, GLSL, or domain-specific languages) without writing a lexer.
#[derive(Debug, Clone)]
pub struct CustomLanguageSpec {
    pub name: SharedString,
    pub keywords: Vec<SharedString>,
    pub types: Vec<SharedString>,
    pub line_comment: Option<SharedString>,
    pub block_comment: Option<(SharedString, SharedString)>,
    pub nested_block_comments: bool,
    pub single_quoted_strings: bool,
    pub double_quoted_strings: bool,
    pub backtick_strings: bool,
    pub case_insensitive_keywords: bool,
    pub attribute_prefix: Option<char>,
    pub highlight_pascal_types: bool,
    pub highlight_call_functions: bool,
}

impl CustomLanguageSpec {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            keywords: Vec::new(),
            types: Vec::new(),
            line_comment: Some("//".into()),
            block_comment: Some(("/*".into(), "*/".into())),
            nested_block_comments: false,
            single_quoted_strings: true,
            double_quoted_strings: true,
            backtick_strings: false,
            case_insensitive_keywords: false,
            attribute_prefix: None,
            highlight_pascal_types: true,
            highlight_call_functions: true,
        }
    }

    pub fn with_keywords(mut self, keywords: &[&str]) -> Self {
        self.keywords = keywords
            .iter()
            .map(|&k| SharedString::from(k.to_string()))
            .collect();
        self
    }

    pub fn with_types(mut self, types: &[&str]) -> Self {
        self.types = types
            .iter()
            .map(|&t| SharedString::from(t.to_string()))
            .collect();
        self
    }

    pub fn with_line_comment(mut self, prefix: impl Into<SharedString>) -> Self {
        self.line_comment = Some(prefix.into());
        self
    }

    pub fn without_line_comment(mut self) -> Self {
        self.line_comment = None;
        self
    }

    pub fn with_block_comment(
        mut self,
        open: impl Into<SharedString>,
        close: impl Into<SharedString>,
    ) -> Self {
        self.block_comment = Some((open.into(), close.into()));
        self
    }

    pub fn without_block_comment(mut self) -> Self {
        self.block_comment = None;
        self
    }

    pub fn with_nested_block_comments(mut self, nested: bool) -> Self {
        self.nested_block_comments = nested;
        self
    }

    pub fn with_strings(mut self, double_q: bool, single_q: bool, backtick: bool) -> Self {
        self.double_quoted_strings = double_q;
        self.single_quoted_strings = single_q;
        self.backtick_strings = backtick;
        self
    }

    pub fn with_case_insensitive_keywords(mut self, insensitive: bool) -> Self {
        self.case_insensitive_keywords = insensitive;
        self
    }

    pub fn with_attribute_prefix(mut self, prefix: Option<char>) -> Self {
        self.attribute_prefix = prefix;
        self
    }

    pub fn with_pascal_types(mut self, enabled: bool) -> Self {
        self.highlight_pascal_types = enabled;
        self
    }

    pub fn with_call_functions(mut self, enabled: bool) -> Self {
        self.highlight_call_functions = enabled;
        self
    }
}

/// Active highlighting source for [`super::FluentCodeView`].
#[derive(Clone)]
pub(super) enum CodeHighlightSource {
    BuiltIn(CodeLanguage),
    CustomSpec(Arc<CustomLanguageSpec>),
    CustomFn {
        label: SharedString,
        tokenizer: CustomTokenizer,
    },
}

impl CodeHighlightSource {
    pub(super) fn label(&self) -> SharedString {
        match self {
            Self::BuiltIn(lang) => SharedString::from(lang.label()),
            Self::CustomSpec(spec) => spec.name.clone(),
            Self::CustomFn { label, .. } => label.clone(),
        }
    }

    pub(super) fn built_in(&self) -> CodeLanguage {
        match self {
            Self::BuiltIn(lang) => *lang,
            _ => CodeLanguage::PlainText,
        }
    }

    pub(super) fn tokenize_line(&self, line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
        if line.is_empty() {
            return Vec::new();
        }
        let raw = match self {
            Self::BuiltIn(lang) => tokenize_builtin_line(*lang, line, state),
            Self::CustomSpec(spec) => tokenize_custom_spec_line(spec, line, state),
            Self::CustomFn { tokenizer, .. } => tokenizer(line, state),
        };
        normalize_spans(line, raw)
    }
}

pub(super) struct SyntaxPalette {
    pub(super) plain: Rgba,
    keyword: Rgba,
    type_name: Rgba,
    function: Rgba,
    macro_name: Rgba,
    string: Rgba,
    comment: Rgba,
    number: Rgba,
    lifetime: Rgba,
    attribute: Rgba,
    punctuation: Rgba,
    property: Rgba,
    tag: Rgba,
    added: Rgba,
    removed: Rgba,
}

impl SyntaxPalette {
    pub(super) fn for_theme(t: FluentTheme) -> Self {
        if t.is_dark {
            Self {
                plain: rgb(0xd4d4d4),
                keyword: rgb(0xc586c0),
                type_name: rgb(0x4ec9b0),
                function: rgb(0xdcdcaa),
                macro_name: rgb(0x569cd6),
                string: rgb(0xce9178),
                comment: rgb(0x6a9955),
                number: rgb(0xb5cea8),
                lifetime: rgb(0x569cd6),
                attribute: rgb(0x9cdcfe),
                punctuation: rgb(0x9ea7b3),
                property: rgb(0x9cdcfe),
                tag: rgb(0x569cd6),
                added: rgb(0x4ade80),
                removed: rgb(0xf87171),
            }
        } else {
            Self {
                plain: rgb(0x24292f),
                keyword: rgb(0xaf00db),
                type_name: rgb(0x267f99),
                function: rgb(0x795e26),
                macro_name: rgb(0x0000ff),
                string: rgb(0xa31515),
                comment: rgb(0x008000),
                number: rgb(0x098658),
                lifetime: rgb(0x0000ff),
                attribute: rgb(0x0070c1),
                punctuation: rgb(0x57606a),
                property: rgb(0x0451a5),
                tag: rgb(0x800000),
                added: rgb(0x15803d),
                removed: rgb(0xc42b1c),
            }
        }
    }

    pub(super) fn color(&self, kind: SyntaxTokenKind) -> Rgba {
        match kind {
            SyntaxTokenKind::Plain => self.plain,
            SyntaxTokenKind::Keyword => self.keyword,
            SyntaxTokenKind::TypeName => self.type_name,
            SyntaxTokenKind::Function => self.function,
            SyntaxTokenKind::Macro => self.macro_name,
            SyntaxTokenKind::String => self.string,
            SyntaxTokenKind::Comment => self.comment,
            SyntaxTokenKind::Number => self.number,
            SyntaxTokenKind::Lifetime => self.lifetime,
            SyntaxTokenKind::Attribute => self.attribute,
            SyntaxTokenKind::Punctuation => self.punctuation,
            SyntaxTokenKind::Property => self.property,
            SyntaxTokenKind::Tag => self.tag,
            SyntaxTokenKind::Added => self.added,
            SyntaxTokenKind::Removed => self.removed,
        }
    }
}

fn snap_floor_char(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn snap_ceil_char(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx < s.len() && !s.is_char_boundary(idx) {
        idx += 1;
    }
    idx
}

/// Ensures returned spans are sorted, UTF-8 boundary aligned, non-overlapping, and cover `0..line.len()`.
pub(super) fn normalize_spans(line: &str, mut raw: Vec<SyntaxSpan>) -> Vec<SyntaxSpan> {
    let len = line.len();
    if len == 0 {
        return Vec::new();
    }
    if raw.is_empty() {
        return vec![SyntaxSpan::new(0, len, SyntaxTokenKind::Plain)];
    }

    // Fast path: already normalized (common for built-in lexers)
    let mut fast_ok = raw[0].start == 0;
    let mut prev_end = 0usize;
    if fast_ok {
        for sp in &raw {
            if sp.start != prev_end
                || sp.end <= sp.start
                || sp.end > len
                || !line.is_char_boundary(sp.start)
                || !line.is_char_boundary(sp.end)
            {
                fast_ok = false;
                break;
            }
            prev_end = sp.end;
        }
        if fast_ok && prev_end == len {
            return raw;
        }
    }

    raw.sort_by_key(|sp| (sp.start, sp.end));
    let mut out = Vec::with_capacity(raw.len() + 2);
    let mut cursor = 0usize;
    for sp in raw {
        let s = snap_floor_char(line, sp.start).max(cursor);
        let e = snap_ceil_char(line, sp.end).min(len);
        if s > cursor {
            push_span(&mut out, cursor, s, SyntaxTokenKind::Plain);
        }
        if e > s {
            push_span(&mut out, s, e, sp.kind);
            cursor = e;
        }
    }
    if cursor < len {
        push_span(&mut out, cursor, len, SyntaxTokenKind::Plain);
    }
    out
}

fn tokenize_builtin_line(lang: CodeLanguage, line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
    match lang {
        CodeLanguage::Rust => tokenize_rust_line(line, state),
        CodeLanguage::Python => tokenize_python_line(line, state),
        CodeLanguage::JavaScript => tokenize_c_family_line(line, state, CFamilyFlavor::JavaScript),
        CodeLanguage::TypeScript => tokenize_c_family_line(line, state, CFamilyFlavor::TypeScript),
        CodeLanguage::C => tokenize_c_family_line(line, state, CFamilyFlavor::C),
        CodeLanguage::Cpp => tokenize_c_family_line(line, state, CFamilyFlavor::Cpp),
        CodeLanguage::Go => tokenize_c_family_line(line, state, CFamilyFlavor::Go),
        CodeLanguage::Java => tokenize_c_family_line(line, state, CFamilyFlavor::Java),
        CodeLanguage::CSharp => tokenize_c_family_line(line, state, CFamilyFlavor::CSharp),
        CodeLanguage::Json => tokenize_json_line(line, state),
        CodeLanguage::Toml => tokenize_toml_line(line, state),
        CodeLanguage::Yaml => tokenize_yaml_line(line),
        CodeLanguage::Html => tokenize_html_line(line, state),
        CodeLanguage::Css => tokenize_css_line(line, state),
        CodeLanguage::Sql => tokenize_sql_line(line, state),
        CodeLanguage::Shell => tokenize_shell_line(line),
        CodeLanguage::Markdown => tokenize_markdown_line(line, state),
        CodeLanguage::Diff => tokenize_diff_line(line),
        CodeLanguage::PlainText => vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::Plain)],
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CodeHighlightSource, CodeLanguage, CustomLanguageSpec, CustomTokenizer, SyntaxSpan,
        SyntaxTokenKind,
    };
    use std::sync::Arc;

    fn assert_full_coverage(line: &str, spans: &[SyntaxSpan]) {
        if line.is_empty() {
            assert!(spans.is_empty());
            return;
        }
        let mut cursor = 0usize;
        for sp in spans {
            assert_eq!(sp.start, cursor, "gap/overlap on line: {line:?}");
            assert!(sp.end > sp.start);
            assert!(line.is_char_boundary(sp.start));
            assert!(line.is_char_boundary(sp.end));
            cursor = sp.end;
        }
        assert_eq!(
            cursor,
            line.len(),
            "spans did not reach end of line: {line:?}"
        );
    }

    #[test]
    fn code_language_name_and_filename_detection() {
        assert_eq!(CodeLanguage::from_name("rs"), CodeLanguage::Rust);
        assert_eq!(
            CodeLanguage::from_name("TypeScript"),
            CodeLanguage::TypeScript
        );
        assert_eq!(CodeLanguage::from_name(".tsx"), CodeLanguage::TypeScript);
        assert_eq!(CodeLanguage::from_name("py"), CodeLanguage::Python);
        assert_eq!(CodeLanguage::from_name("c++"), CodeLanguage::Cpp);
        assert_eq!(CodeLanguage::from_name("ps1"), CodeLanguage::Shell);
        assert_eq!(
            CodeLanguage::from_name("unknown_xyz"),
            CodeLanguage::PlainText
        );

        assert_eq!(
            CodeLanguage::from_filename("Cargo.toml"),
            CodeLanguage::Toml
        );
        assert_eq!(
            CodeLanguage::from_filename("src/components/App.tsx"),
            CodeLanguage::TypeScript
        );
        assert_eq!(
            CodeLanguage::from_filename("queries/report.sql"),
            CodeLanguage::Sql
        );
        assert_eq!(
            CodeLanguage::from_filename("changes.patch"),
            CodeLanguage::Diff
        );
    }

    #[test]
    fn builtin_languages_tokenize_and_cover_every_byte() {
        let samples: &[(CodeLanguage, &str)] = &[
            (
                CodeLanguage::Rust,
                "pub fn hi<'a>(x: &'a str) -> usize { println!(\"{x}\"); 42 }",
            ),
            (
                CodeLanguage::Python,
                "@dataclass\ndef greet(name: str) -> int:\n    return len(name) # ok",
            ),
            (
                CodeLanguage::TypeScript,
                "export async function fetchUser(id: number): Promise<User> {\n  return `u_${id}`;\n}",
            ),
            (
                CodeLanguage::Json,
                "{\n  \"name\": \"fluent\",\n  \"count\": 42,\n  \"enabled\": true\n}",
            ),
            (
                CodeLanguage::Toml,
                "[package]\nname = \"demo\"\nversion = \"0.1.0\" # semver",
            ),
            (
                CodeLanguage::Yaml,
                "---\nname: gpui-fluent\nretries: 3\nenabled: true",
            ),
            (
                CodeLanguage::Html,
                "<!-- hi --><div class=\"card\">Hello &amp; world</div>",
            ),
            (
                CodeLanguage::Css,
                ".card { background: #22d3ee; padding: 12px; }",
            ),
            (
                CodeLanguage::Sql,
                "SELECT id, COUNT(*) FROM users WHERE active = TRUE; -- filter",
            ),
            (
                CodeLanguage::Shell,
                "cargo run -p demo --release -- --page $TARGET # launch",
            ),
            (
                CodeLanguage::Cpp,
                "#include <vector>\nconstexpr int n = 10; // items",
            ),
            (
                CodeLanguage::Go,
                "func main() { msg := `hello`; println(msg) }",
            ),
            (
                CodeLanguage::Markdown,
                "# Title\nUse `code` and **bold** [docs](README.md)",
            ),
            (CodeLanguage::Diff, "@@ -1,2 +1,2 @@\n-old line\n+new line"),
            (CodeLanguage::PlainText, "Plain UTF-8 café 日本語 text"),
        ];

        for &(lang, src) in samples {
            let source = CodeHighlightSource::BuiltIn(lang);
            let mut state = 0u64;
            let mut found_non_plain = false;
            for line in src.lines() {
                let spans = source.tokenize_line(line, &mut state);
                assert_full_coverage(line, &spans);
                if spans.iter().any(|s| s.kind != SyntaxTokenKind::Plain) {
                    found_non_plain = true;
                }
            }
            if lang != CodeLanguage::PlainText {
                assert!(found_non_plain, "expected syntax tokens for {lang:?}");
            }
        }
    }

    #[test]
    fn custom_language_spec_and_custom_tokenizer_normalize_safely() {
        let lua = CustomLanguageSpec::new("Lua")
            .with_keywords(&["local", "function", "return", "end"])
            .with_line_comment("--")
            .with_block_comment("--[[", "]]");
        let source = CodeHighlightSource::CustomSpec(Arc::new(lua));
        let mut state = 0u64;
        let line1 = "--[[ multi-line";
        let line2 = "still comment ]] local x = greet(\"hi\")";
        let s1 = source.tokenize_line(line1, &mut state);
        assert_full_coverage(line1, &s1);
        assert_eq!(s1[0].kind, SyntaxTokenKind::Comment);
        let s2 = source.tokenize_line(line2, &mut state);
        assert_full_coverage(line2, &s2);
        assert!(s2.iter().any(|s| s.kind == SyntaxTokenKind::Keyword));
        assert!(s2.iter().any(|s| s.kind == SyntaxTokenKind::Function));
        assert!(s2.iter().any(|s| s.kind == SyntaxTokenKind::String));

        // Even an unsorted, out-of-bounds, non-UTF8-aligned custom tokenizer normalizes safely
        let messy: CustomTokenizer = Arc::new(|_line, _| {
            vec![
                SyntaxSpan::new(5, 999, SyntaxTokenKind::String),
                SyntaxSpan::new(1, 3, SyntaxTokenKind::Keyword),
            ]
        });
        let fn_source = CodeHighlightSource::CustomFn {
            label: "Custom".into(),
            tokenizer: messy,
        };
        let mut st = 0u64;
        let utf8_line = "é café";
        let norm = fn_source.tokenize_line(utf8_line, &mut st);
        assert_full_coverage(utf8_line, &norm);
    }
}
