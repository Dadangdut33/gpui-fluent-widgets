use super::scan::{next_non_space_is, push_span, scan_number, scan_quoted_string};
use super::{SyntaxSpan, SyntaxTokenKind};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CFamilyFlavor {
    JavaScript,
    TypeScript,
    C,
    Cpp,
    Go,
    Java,
    CSharp,
}

fn is_c_family_keyword(flavor: CFamilyFlavor, word: &str) -> bool {
    match flavor {
        CFamilyFlavor::JavaScript => matches!(
            word,
            "async"
                | "await"
                | "break"
                | "case"
                | "catch"
                | "class"
                | "const"
                | "continue"
                | "debugger"
                | "default"
                | "delete"
                | "do"
                | "else"
                | "export"
                | "extends"
                | "false"
                | "finally"
                | "for"
                | "from"
                | "function"
                | "if"
                | "import"
                | "in"
                | "instanceof"
                | "let"
                | "new"
                | "null"
                | "of"
                | "return"
                | "static"
                | "super"
                | "switch"
                | "this"
                | "throw"
                | "true"
                | "try"
                | "typeof"
                | "undefined"
                | "var"
                | "void"
                | "while"
                | "yield"
        ),
        CFamilyFlavor::TypeScript => {
            is_c_family_keyword(CFamilyFlavor::JavaScript, word)
                || matches!(
                    word,
                    "abstract"
                        | "as"
                        | "asserts"
                        | "declare"
                        | "enum"
                        | "implements"
                        | "infer"
                        | "interface"
                        | "is"
                        | "keyof"
                        | "module"
                        | "namespace"
                        | "override"
                        | "private"
                        | "protected"
                        | "public"
                        | "readonly"
                        | "satisfies"
                        | "type"
                )
        }
        CFamilyFlavor::C => matches!(
            word,
            "auto"
                | "break"
                | "case"
                | "const"
                | "continue"
                | "default"
                | "do"
                | "else"
                | "enum"
                | "extern"
                | "for"
                | "goto"
                | "if"
                | "inline"
                | "register"
                | "restrict"
                | "return"
                | "sizeof"
                | "static"
                | "struct"
                | "switch"
                | "typedef"
                | "union"
                | "volatile"
                | "while"
                | "NULL"
                | "true"
                | "false"
        ),
        CFamilyFlavor::Cpp => {
            is_c_family_keyword(CFamilyFlavor::C, word)
                || matches!(
                    word,
                    "alignas"
                        | "alignof"
                        | "catch"
                        | "class"
                        | "co_await"
                        | "co_return"
                        | "co_yield"
                        | "concept"
                        | "consteval"
                        | "constexpr"
                        | "constinit"
                        | "decltype"
                        | "delete"
                        | "explicit"
                        | "final"
                        | "friend"
                        | "mutable"
                        | "namespace"
                        | "new"
                        | "noexcept"
                        | "nullptr"
                        | "operator"
                        | "override"
                        | "private"
                        | "protected"
                        | "public"
                        | "requires"
                        | "template"
                        | "this"
                        | "throw"
                        | "try"
                        | "typename"
                        | "using"
                        | "virtual"
                )
        }
        CFamilyFlavor::Go => matches!(
            word,
            "break"
                | "case"
                | "chan"
                | "const"
                | "continue"
                | "default"
                | "defer"
                | "else"
                | "fallthrough"
                | "false"
                | "for"
                | "func"
                | "go"
                | "goto"
                | "if"
                | "import"
                | "interface"
                | "iota"
                | "map"
                | "nil"
                | "package"
                | "range"
                | "return"
                | "select"
                | "struct"
                | "switch"
                | "true"
                | "type"
                | "var"
        ),
        CFamilyFlavor::Java => matches!(
            word,
            "abstract"
                | "assert"
                | "break"
                | "case"
                | "catch"
                | "class"
                | "continue"
                | "default"
                | "do"
                | "else"
                | "enum"
                | "extends"
                | "false"
                | "final"
                | "finally"
                | "for"
                | "if"
                | "implements"
                | "import"
                | "instanceof"
                | "interface"
                | "native"
                | "new"
                | "null"
                | "package"
                | "permits"
                | "private"
                | "protected"
                | "public"
                | "record"
                | "return"
                | "sealed"
                | "static"
                | "super"
                | "switch"
                | "synchronized"
                | "this"
                | "throw"
                | "throws"
                | "transient"
                | "true"
                | "try"
                | "var"
                | "volatile"
                | "while"
                | "yield"
        ),
        CFamilyFlavor::CSharp => matches!(
            word,
            "abstract"
                | "as"
                | "async"
                | "await"
                | "base"
                | "break"
                | "case"
                | "catch"
                | "checked"
                | "class"
                | "const"
                | "continue"
                | "default"
                | "delegate"
                | "do"
                | "else"
                | "enum"
                | "event"
                | "explicit"
                | "extern"
                | "false"
                | "finally"
                | "fixed"
                | "for"
                | "foreach"
                | "get"
                | "goto"
                | "if"
                | "implicit"
                | "in"
                | "init"
                | "interface"
                | "internal"
                | "is"
                | "lock"
                | "namespace"
                | "new"
                | "null"
                | "operator"
                | "out"
                | "override"
                | "params"
                | "partial"
                | "private"
                | "protected"
                | "public"
                | "readonly"
                | "record"
                | "ref"
                | "required"
                | "return"
                | "sealed"
                | "set"
                | "sizeof"
                | "static"
                | "struct"
                | "switch"
                | "this"
                | "throw"
                | "true"
                | "try"
                | "typeof"
                | "unchecked"
                | "unsafe"
                | "using"
                | "var"
                | "virtual"
                | "where"
                | "while"
                | "with"
                | "yield"
        ),
    }
}

fn is_c_family_type(flavor: CFamilyFlavor, word: &str) -> bool {
    match flavor {
        CFamilyFlavor::JavaScript | CFamilyFlavor::TypeScript => matches!(
            word,
            "string"
                | "number"
                | "boolean"
                | "any"
                | "unknown"
                | "never"
                | "object"
                | "symbol"
                | "bigint"
                | "Promise"
                | "Array"
                | "Record"
                | "Map"
                | "Set"
                | "Partial"
                | "Required"
                | "Readonly"
                | "Omit"
                | "Pick"
        ),
        CFamilyFlavor::C | CFamilyFlavor::Cpp => matches!(
            word,
            "void"
                | "bool"
                | "char"
                | "short"
                | "int"
                | "long"
                | "float"
                | "double"
                | "signed"
                | "unsigned"
                | "size_t"
                | "ssize_t"
                | "ptrdiff_t"
                | "int8_t"
                | "int16_t"
                | "int32_t"
                | "int64_t"
                | "uint8_t"
                | "uint16_t"
                | "uint32_t"
                | "uint64_t"
                | "uintptr_t"
                | "std"
                | "string"
                | "string_view"
                | "vector"
                | "optional"
                | "unique_ptr"
                | "shared_ptr"
                | "span"
        ),
        CFamilyFlavor::Go => matches!(
            word,
            "any"
                | "bool"
                | "byte"
                | "comparable"
                | "complex64"
                | "complex128"
                | "error"
                | "float32"
                | "float64"
                | "int"
                | "int8"
                | "int16"
                | "int32"
                | "int64"
                | "rune"
                | "string"
                | "uint"
                | "uint8"
                | "uint16"
                | "uint32"
                | "uint64"
                | "uintptr"
        ),
        CFamilyFlavor::Java => matches!(
            word,
            "boolean" | "byte" | "char" | "short" | "int" | "long" | "float" | "double" | "void"
        ),
        CFamilyFlavor::CSharp => matches!(
            word,
            "bool"
                | "byte"
                | "sbyte"
                | "char"
                | "decimal"
                | "double"
                | "float"
                | "int"
                | "uint"
                | "nint"
                | "nuint"
                | "long"
                | "ulong"
                | "short"
                | "ushort"
                | "object"
                | "string"
                | "void"
                | "dynamic"
        ),
    }
}

pub(super) fn tokenize_c_family_line(
    line: &str,
    state: &mut u64,
    flavor: CFamilyFlavor,
) -> Vec<SyntaxSpan> {
    // state: 0 = normal, 1 = inside /* ... */, 2 = inside `...`
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();
    let allow_backtick = matches!(
        flavor,
        CFamilyFlavor::JavaScript | CFamilyFlavor::TypeScript | CFamilyFlavor::Go
    );
    let allow_preproc = matches!(flavor, CFamilyFlavor::C | CFamilyFlavor::Cpp);
    let allow_at_attr = matches!(
        flavor,
        CFamilyFlavor::JavaScript | CFamilyFlavor::TypeScript | CFamilyFlavor::Java
    );

    // Preprocessor directive line for C/C++ (e.g. `#include <stdio.h>`, `#define FOO 1`)
    if *state == 0 && allow_preproc {
        let trimmed_start = bytes.iter().take_while(|b| b.is_ascii_whitespace()).count();
        if trimmed_start < len && bytes[trimmed_start] == b'#' {
            if trimmed_start > 0 {
                push_span(&mut spans, 0, trimmed_start, SyntaxTokenKind::Plain);
            }
            let mut j = trimmed_start + 1;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            while j < len && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            push_span(&mut spans, trimmed_start, j, SyntaxTokenKind::Attribute);
            i = j;
            if line[trimmed_start..j].contains("include") {
                let ws_start = i;
                while i < len && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                push_span(&mut spans, ws_start, i, SyntaxTokenKind::Plain);
                if i < len && bytes[i] == b'<' {
                    let s = i;
                    while i < len && bytes[i] != b'>' {
                        i += 1;
                    }
                    if i < len {
                        i += 1;
                    }
                    push_span(&mut spans, s, i, SyntaxTokenKind::String);
                }
            }
        }
    }

    while i < len {
        if *state == 1 {
            let start = i;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    *state = 0;
                    break;
                }
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
            continue;
        }
        if *state == 2 {
            let start = i;
            while i < len {
                if bytes[i] == b'\\' && flavor != CFamilyFlavor::Go && i + 1 < len {
                    i += 2;
                } else if bytes[i] == b'`' {
                    i += 1;
                    *state = 0;
                    break;
                } else {
                    i += 1;
                }
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        let b = bytes[i];

        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            push_span(&mut spans, i, len, SyntaxTokenKind::Comment);
            break;
        }

        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start = i;
            *state = 1;
            i += 2;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    *state = 0;
                    break;
                }
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
            continue;
        }

        if allow_at_attr && b == b'@' {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Attribute);
            continue;
        }

        if b == b'"' || b == b'\'' {
            let start = i;
            i = scan_quoted_string(bytes, i, b);
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        if allow_backtick && b == b'`' {
            let start = i;
            *state = 2;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && flavor != CFamilyFlavor::Go && i + 1 < len {
                    i += 2;
                } else if bytes[i] == b'`' {
                    i += 1;
                    *state = 0;
                    break;
                } else {
                    i += 1;
                }
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        if b.is_ascii_digit() {
            let start = i;
            i = scan_number(bytes, i, true);
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        if b.is_ascii_alphabetic()
            || b == b'_'
            || (b == b'$'
                && matches!(
                    flavor,
                    CFamilyFlavor::JavaScript | CFamilyFlavor::TypeScript
                ))
        {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || bytes[i] == b'_'
                    || (bytes[i] == b'$'
                        && matches!(
                            flavor,
                            CFamilyFlavor::JavaScript | CFamilyFlavor::TypeScript
                        )))
            {
                i += 1;
            }
            let word = &line[start..i];
            let kind = if is_c_family_keyword(flavor, word) {
                SyntaxTokenKind::Keyword
            } else if is_c_family_type(flavor, word)
                || word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            {
                SyntaxTokenKind::TypeName
            } else if next_non_space_is(bytes, i, b'(') {
                SyntaxTokenKind::Function
            } else {
                SyntaxTokenKind::Plain
            };
            push_span(&mut spans, start, i, kind);
            continue;
        }

        if b.is_ascii_whitespace() {
            let start = i;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Plain);
            continue;
        }

        let ch_len = line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        push_span(&mut spans, i, i + ch_len, SyntaxTokenKind::Punctuation);
        i += ch_len;
    }

    spans
}
