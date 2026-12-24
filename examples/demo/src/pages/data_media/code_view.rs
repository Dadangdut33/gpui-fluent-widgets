use crate::DemoApp;
use crate::doc_kit::{
    ComponentDoc, PropDoc, StyleTokenDoc, doc_page_header, doc_section, param_block, param_row,
    param_switch,
};
use gpui::*;
use gpui_fluent_widgets::prelude::*;

// ===========================================================================
// 8. CODE VIEW PAGE (Multi-Language Syntax Highlighted Selectable Code Block!)
// ===========================================================================
fn demo_lua_custom_spec() -> CustomLanguageSpec {
    CustomLanguageSpec::new("Lua")
        .with_keywords(&[
            "local", "function", "return", "if", "then", "else", "elseif", "for", "in", "do",
            "while", "end", "and", "or", "not", "true", "false", "nil",
        ])
        .with_types(&["string", "table", "math", "ipairs", "pairs"])
        .with_line_comment("--")
        .with_block_comment("--[[", "]]")
}

fn demo_code_sample(key: &str) -> (&'static str, &'static str, &'static str) {
    match key {
        "ts" => (
            "TypeScript",
            "fluent_table.tsx",
            r#"import { useMemo } from "react";

interface ColumnSpec<T> {
  key: keyof T;
  title: string;
  sortable?: boolean;
}

/* Multi-line TypeScript example */
export async function fetchRows<T>(endpoint: string, limit = 50): Promise<T[]> {
  const res = await fetch(`${endpoint}?limit=${limit}`);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return (await res.json()) as T[];
}"#,
        ),
        "py" => (
            "Python",
            "theme_tokens.py",
            r##"from dataclasses import dataclass
from typing import Optional

@dataclass(frozen=True)
class ThemeConfig:
    """Windows 11 Fluent palette settings."""
    accent: str = "#22d3ee"
    backdrop: str = "mica"
    max_fps: Optional[int] = None

def format_summary(cfg: ThemeConfig) -> str:
    # Build human-readable summary string
    fps = cfg.max_fps or 240
    return f"Fluent({cfg.backdrop}, accent={cfg.accent}, fps={fps})""##,
        ),
        "json" => (
            "JSON",
            "settings.json",
            r##"{
  "theme": "dark",
  "backdrop": "mica",
  "accent": "#22d3ee",
  "motion": {
    "preset": "standard",
    "followMonitorFps": true,
    "durationMs": 180
  },
  "smoothScroll": true,
  "pinnedRoutes": ["data-table", "combobox", "code-view"]
}"##,
        ),
        "toml" => (
            "TOML",
            "Cargo.toml",
            r#"[package]
name = "my-fluent-app"
version = "0.1.0"
edition = "2024"
rust-version = "1.88"

# Pin to a tagged release or branch = "main"
[dependencies]
gpui = "0.3.0"
gpui_platform = "0.3.0"
gpui-fluent-widgets = { git = "https://github.com/Dadangdut33/gpui-fluent-widgets.git", tag = "v0.1.0" }"#,
        ),
        "sql" => (
            "SQL",
            "analytics.sql",
            r#"-- Active widgets ranked by interaction count
WITH recent_events AS (
    SELECT widget_name, COUNT(*) AS hits, MAX(created_at) AS last_seen
    FROM telemetry_events
    WHERE is_active = TRUE AND latency_ms < 16.6
    GROUP BY widget_name
)
SELECT widget_name, hits, last_seen
FROM recent_events
ORDER BY hits DESC
LIMIT 25;"#,
        ),
        "html" => (
            "HTML",
            "card.html",
            r#"<!DOCTYPE html>
<!-- Fluent elevation surface -->
<section class="fluent-card" data-theme="dark">
  <header class="card-header">
    <h2>Fluent Design &amp; GPUI</h2>
  </header>
  <p>Hardware-accelerated native desktop UI components.</p>
</section>"#,
        ),
        "css" => (
            "CSS",
            "fluent.css",
            r##"/* Fluent surface & accent tokens */
@layer components {
  .fluent-card {
    --accent: #22d3ee;
    background: rgba(43, 43, 43, 0.85);
    border: 1px solid #333333;
    border-radius: 8px;
    padding: 16px 20px;
    transition: border-color 180ms ease-out;
  }
}"##,
        ),
        "sh" => (
            "Shell",
            "preview.sh",
            r#"#!/usr/bin/env bash
# Install and launch the interactive demo directly from GitHub
TAG="v0.1.0"
cargo install --git https://github.com/Dadangdut33/gpui-fluent-widgets.git --tag "$TAG" demo
demo --page code-view --backdrop mica --theme dark"#,
        ),
        "diff" => (
            "Diff",
            "backdrop.diff",
            r#"diff --git a/src/components/window.rs b/src/components/window.rs
index 8a12f0c..4d91e2b 100644
--- a/src/components/window.rs
+++ b/src/components/window.rs
@@ -12,4 +12,8 @@ pub fn apply_window_backdrop(window: &Window, t: FluentTheme) {
-    window.set_background_appearance(t.backdrop.to_gpui_appearance());
+    // Clear both DWMWA_SYSTEMBACKDROP_TYPE and SWCA before switching materials
+    clear_windows_backdrop(window, hwnd);
+    if t.backdrop != WindowBackdrop::Opaque {
+        window.set_background_appearance(t.backdrop.to_gpui_appearance());
+    }
 }"#,
        ),
        "lua" => (
            "Lua (Custom)",
            "plugin.lua",
            r#"--[[ Custom language highlighting via CustomLanguageSpec! ]]
local function build_badge(name, count)
  -- Highlight comments, keywords, strings, numbers & calls
  if count <= 0 then
    return nil
  end
  return string.format("%s (%d)", name, count)
end

return build_badge("Fluent", 19)"#,
        ),
        "txt" => (
            "PlainText",
            "notes.txt",
            r#"gpui-fluent-widgets — PlainText Mode

No syntax tokenization is applied when using CodeLanguage::PlainText.
All selection, copy, line-number gutter, and X/Y scrollbar features still work."#,
        ),
        _ => (
            "Rust",
            "demo_snippet.rs",
            r#"use gpui::*;
use gpui_fluent_widgets::prelude::*;

/// Syntax-highlighted, selectable Rust code viewer with X & Y scrollbars!
pub fn greet(name: &str, count: usize) -> String {
    let mut out = String::new();
    for i in 0..count {
        out.push_str(&format!("[{i}] Hello, {name}! This is a slightly longer line so you can test the horizontal Fluent scrollbar smoothly.\n"));
    }
    out
}

pub fn build_card(t: FluentTheme) -> Div {
    div()
        .p(px(16.0))
        .rounded(px(8.0))
        .bg(t.bg_card)
        .border_1()
        .border_color(t.border_subtle)
        .child("Fluent Design System")
}"#,
        ),
    }
}

pub(crate) fn render_code_view_page(
    app: &DemoApp,
    t: FluentTheme,
    cx: &mut Context<DemoApp>,
) -> Div {
    let (lang_badge, filename, _) = demo_code_sample(&app.code_demo_lang_key);

    let code = if app.code_demo_lang_key == "lua" {
        format!(
            r#"let lua = CustomLanguageSpec::new("Lua")
    .with_keywords(&["local", "function", "return", "if", "then", "end", "nil"])
    .with_line_comment("--")
    .with_block_comment("--[[", "]]");

let viewer = cx.new(|cx| {{
    FluentCodeView::new(source, t, cx)
        .with_custom_language(lua)
        .with_title("{filename}")
        .with_line_numbers({})
        .with_scrollbars({})
        .with_max_height(230.0)
}});"#,
            app.code_demo_line_numbers, app.code_demo_scrollbars
        )
    } else {
        let enum_variant = match app.code_demo_lang_key.as_str() {
            "ts" => "TypeScript",
            "py" => "Python",
            "json" => "Json",
            "toml" => "Toml",
            "sql" => "Sql",
            "html" => "Html",
            "css" => "Css",
            "sh" => "Shell",
            "diff" => "Diff",
            "txt" => "PlainText",
            _ => "Rust",
        };
        format!(
            r#"let viewer = cx.new(|cx| {{
    FluentCodeView::new(source, t, cx)
        .with_language(CodeLanguage::{enum_variant})
        .with_title("{filename}")
        .with_line_numbers({})
        .with_scrollbars({})
        .with_max_height(230.0)
}});"#,
            app.code_demo_line_numbers, app.code_demo_scrollbars
        )
    };

    let typical_code = r##"// 1. Pick any of 19 built-in languages or infer automatically from filename:
let code_view = cx.new(|cx| {
    FluentCodeView::new(source, t, cx)
        .with_language_from_filename("Cargo.toml") // -> CodeLanguage::Toml
        .with_title("Cargo.toml")
        .with_line_numbers(true)
        .with_scrollbars(true)
});

// 2. Or define any extra language (Zig, Lua, Swift, GLSL, DSL) with CustomLanguageSpec:
let zig = CustomLanguageSpec::new("Zig")
    .with_keywords(&["const", "var", "pub", "fn", "return", "if", "else", "try"])
    .with_types(&["usize", "u32", "void", "bool"])
    .with_line_comment("//")
    .without_block_comment();

self.code_view.update(cx, |cv, cx| {
    cv.set_custom_language(zig, cx);
    cv.set_title(Some("main.zig".into()), cx);
    cv.set_code(zig_source, cx);
});

// 3. Or plug in a completely custom tokenizer closure (e.g. tree-sitter):
// cv.set_custom_tokenizer("MyDSL", Arc::new(|line, state| vec![...]), cx);"##;

    let lang_choices: &[(&str, &str)] = &[
        ("rust", "Rust"),
        ("ts", "TypeScript"),
        ("py", "Python"),
        ("json", "JSON"),
        ("toml", "TOML"),
        ("sql", "SQL"),
        ("html", "HTML"),
        ("css", "CSS"),
        ("sh", "Shell"),
        ("diff", "Diff"),
        ("lua", "Lua (Custom)"),
        ("txt", "PlainText"),
    ];

    let lang_pills = div()
        .flex()
        .flex_wrap()
        .gap(px(5.0))
        .children(lang_choices.iter().map(|&(key, label)| {
            let active = app.code_demo_lang_key == key;
            let key_owned = key.to_string();
            div()
                .id(SharedString::from(format!("cv-lang-{key}")))
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(5.0))
                .border_1()
                .border_color(if active { t.accent } else { t.border_control })
                .bg(if active {
                    rgba_with_alpha(t.accent, 0.16)
                } else {
                    t.bg_control
                })
                .text_size(px(10.5))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if active { t.accent } else { t.text_secondary })
                .cursor_pointer()
                .hover(move |s| {
                    if active {
                        s
                    } else {
                        s.bg(t.bg_control_hover).text_color(t.text_primary)
                    }
                })
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.code_demo_lang_key = key_owned.clone();
                    let (_, fname, sample) = demo_code_sample(&key_owned);
                    this.standalone_code_view.update(cx, |cv, cx| {
                        if key_owned == "lua" {
                            cv.set_custom_language(demo_lua_custom_spec(), cx);
                        } else {
                            let lang = match key_owned.as_str() {
                                "ts" => CodeLanguage::TypeScript,
                                "py" => CodeLanguage::Python,
                                "json" => CodeLanguage::Json,
                                "toml" => CodeLanguage::Toml,
                                "sql" => CodeLanguage::Sql,
                                "html" => CodeLanguage::Html,
                                "css" => CodeLanguage::Css,
                                "sh" => CodeLanguage::Shell,
                                "diff" => CodeLanguage::Diff,
                                "txt" => CodeLanguage::PlainText,
                                _ => CodeLanguage::Rust,
                            };
                            cv.set_language(lang, cx);
                        }
                        cv.set_title(Some(SharedString::from(fname)), cx);
                        cv.set_code(sample, cx);
                    });
                    cx.notify();
                }))
        }));

    let preview = app.standalone_code_view.clone();
    let controls = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_block(
            t,
            "language",
            Some(SharedString::from(lang_badge)),
            lang_pills,
        ))
        .child(param_row(
            t,
            "line_numbers",
            param_switch(
                t,
                "cv-ln",
                app.code_demo_line_numbers,
                cx.listener(|this, _, _, cx| {
                    this.code_demo_line_numbers = !this.code_demo_line_numbers;
                    let show = this.code_demo_line_numbers;
                    this.standalone_code_view
                        .update(cx, |cv, cx| cv.set_show_line_numbers(show, cx));
                    cx.notify();
                }),
            ),
        ))
        .child(param_row(
            t,
            "scrollbars",
            param_switch(
                t,
                "cv-sb",
                app.code_demo_scrollbars,
                cx.listener(|this, _, _, cx| {
                    this.code_demo_scrollbars = !this.code_demo_scrollbars;
                    let show = this.code_demo_scrollbars;
                    this.standalone_code_view
                        .update(cx, |cv, cx| cv.set_show_scrollbars(show, cx));
                    cx.notify();
                }),
            ),
        ))
        .into_any_element();

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(doc_page_header(
            t,
            "DATA DISPLAY",
            "CodeView",
            "Multi-language syntax-highlighted code viewer supporting 19 built-in languages, declarative CustomLanguageSpec rules, arbitrary CustomTokenizer hooks, interactive X/Y scrollbars, text selection, and one-click Copy.",
        ))
        .child(doc_section(
            app,
            t,
            cx,
            ComponentDoc {
                id: "dd-codeview",
                title: "FluentCodeView",
                qt_equiv: "FluentCodeView",
                summary: "Supports 19 built-in languages (`CodeLanguage`), filename auto-detection (`from_filename`), declarative custom languages (`CustomLanguageSpec`), and arbitrary tokenizers (`CustomTokenizer`).",
                props: &[
                    PropDoc::new("language", "CodeLanguage", "Rust", "19 built-in languages (`Rust`, `Python`, `TypeScript`, `Json`, `Toml`, `Yaml`, `Html`, `Css`, `Sql`, `Shell`, `C`, `Cpp`, `Go`, `Java`, `CSharp`, `Markdown`, `Diff`, `PlainText`)."),
                    PropDoc::new("custom_language", "CustomLanguageSpec", "—", "Declarative syntax rules (keywords, types, comments, quotes) for any extra language like Zig, Lua, or Swift."),
                    PropDoc::new("custom_tokenizer", "CustomTokenizer", "—", "Arbitrary `Fn(&str, &mut u64) -> Vec<SyntaxSpan>` hook with automatic UTF-8 & gap normalization."),
                    PropDoc::new("show_line_numbers", "bool", "true", "Displays right-aligned line numbers gutter."),
                    PropDoc::new("show_scrollbars", "bool", "true", "Renders draggable vertical and horizontal scrollbars when code overflows."),
                    PropDoc::new("max_height_px", "f32", "340.0", "Enables vertical scrolling when code exceeds this height."),
                ],
                style_tokens: &[
                    StyleTokenDoc::color("t.accent", t.accent, "Language badge, selection highlight, active scrollbar thumb & focus border"),
                    StyleTokenDoc::color("t.success", t.success, "Copied confirmation checkmark"),
                ],
                style_notes: &[
                    "Adapts automatically between Dark+ and Light+ syntax token palettes when you toggle themes; hold Shift+Wheel to scroll horizontally.",
                    "Use `CodeLanguage::from_filename(\"Cargo.toml\")` or `CodeLanguage::from_name(\"tsx\")` for automatic language resolution.",
                ],
                code,
                typical_code,
            },
            preview,
            Some(controls),
        ))
}
