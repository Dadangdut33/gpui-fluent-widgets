# CodeView

`gpui_fluent_widgets::components::code_view`

![FluentCodeView](../screenshots/code-view.png)

## Exports

- `FluentCodeView` — GPUI Entity implementing multi-language syntax-highlighted, selectable, copyable code blocks
- `CodeLanguage` — 19 built-in languages: `Rust`, `Python`, `JavaScript`, `TypeScript`, `Json`, `Toml`, `Yaml`, `Html`, `Css`, `Sql`, `Shell`, `C`, `Cpp`, `Go`, `Java`, `CSharp`, `Markdown`, `Diff`, `PlainText`
- `CodeLanguage::from_name(&str)` & `CodeLanguage::from_filename(&str)` — case-insensitive language / extension auto-detection
- `CustomLanguageSpec` — declarative rule builder (keywords, types, line/block comments, string delimiters, attribute prefix) for any additional language (e.g. Zig, Lua, Swift, Kotlin, GLSL, or internal DSLs)
- `CustomTokenizer`, `SyntaxSpan`, `SyntaxTokenKind` — pluggable per-line tokenizer closure (`Arc<dyn Fn(&str, &mut u64) -> Vec<SyntaxSpan> + Send + Sync>`) with automatic UTF-8 boundary clamping and gap filling

## Features

- 19 built-in syntax highlighters adapting automatically to Dark and Light `FluentTheme` palettes
- Extensible custom language support via `with_custom_language` / `set_custom_language` or arbitrary tokenizers via `with_custom_tokenizer` / `set_custom_tokenizer`
- Click, drag, double-click word, triple-click line, `Shift+Arrow`, `Ctrl+A`, and `Ctrl+C` selection
- Optional line numbers gutter, filename header (`with_title` / `set_title`), language badge, and one-click **Copy** button
- Interactive horizontal and vertical scrollbars with `Shift+Wheel` X scrolling and browser-style scroll boundary pass-through

## Usage

### Built-In Languages & Auto-Detection

```rust
let code_view = cx.new(|cx| {
    FluentCodeView::new(source, t, cx)
        .with_language(CodeLanguage::TypeScript)
        // Or infer automatically from a filename or extension:
        // .with_language_from_filename("Cargo.toml")
        // .with_language_from_name("py")
        .with_title("app.tsx")
        .with_line_numbers(true)
        .with_scrollbars(true)
        .with_max_height(260.0)
});

// Switch language, title, and code dynamically at runtime:
code_view.update(cx, |cv, cx| {
    cv.set_language(CodeLanguage::Sql, cx);
    cv.set_title(Some("query.sql".into()), cx);
    cv.set_code("SELECT * FROM users WHERE active = TRUE;", cx);
});
```

### Custom Language via `CustomLanguageSpec`

```rust
let lua = CustomLanguageSpec::new("Lua")
    .with_keywords(&["local", "function", "return", "if", "then", "else", "end", "nil"])
    .with_types(&["string", "table", "math"])
    .with_line_comment("--")
    .with_block_comment("--[[", "]]");

let code_view = cx.new(|cx| {
    FluentCodeView::new(lua_source, t, cx)
        .with_custom_language(lua)
        .with_title("plugin.lua")
});
```

### Arbitrary Custom Tokenizer

```rust
use std::sync::Arc;

let tokenizer: CustomTokenizer = Arc::new(|line, _state| {
    if line.starts_with("ERROR") {
        vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::Removed)]
    } else if line.starts_with("OK") {
        vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::Added)]
    } else {
        vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::Plain)]
    }
});

let log_view = cx.new(|cx| {
    FluentCodeView::new(log_text, t, cx)
        .with_custom_tokenizer("Log", tokenizer)
        .with_title("build.log")
});
```
