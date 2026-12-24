use super::scan::{next_non_space_is, push_span, scan_number, scan_quoted_string};
use super::{SyntaxSpan, SyntaxTokenKind};

fn is_python_keyword(word: &str) -> bool {
    matches!(
        word,
        "False"
            | "None"
            | "True"
            | "and"
            | "as"
            | "assert"
            | "async"
            | "await"
            | "break"
            | "case"
            | "class"
            | "continue"
            | "def"
            | "del"
            | "elif"
            | "else"
            | "except"
            | "finally"
            | "for"
            | "from"
            | "global"
            | "if"
            | "import"
            | "in"
            | "is"
            | "lambda"
            | "match"
            | "nonlocal"
            | "not"
            | "or"
            | "pass"
            | "raise"
            | "return"
            | "try"
            | "while"
            | "with"
            | "yield"
    )
}

fn is_python_type(word: &str) -> bool {
    matches!(
        word,
        "int"
            | "float"
            | "str"
            | "bool"
            | "bytes"
            | "bytearray"
            | "list"
            | "dict"
            | "set"
            | "frozenset"
            | "tuple"
            | "object"
            | "type"
            | "self"
            | "cls"
            | "Any"
            | "Optional"
            | "Union"
            | "Callable"
            | "Sequence"
            | "Mapping"
            | "Iterable"
            | "Self"
    )
}

pub(super) fn tokenize_python_line(line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
    // state: 0 = normal, 3 = inside """...""", 4 = inside '''...'''
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();

    while i < len {
        if *state == 3 || *state == 4 {
            let q = if *state == 3 { b'"' } else { b'\'' };
            let start = i;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                } else if i + 2 < len && bytes[i] == q && bytes[i + 1] == q && bytes[i + 2] == q {
                    i += 3;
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

        if b == b'#' {
            push_span(&mut spans, i, len, SyntaxTokenKind::Comment);
            break;
        }

        // Decorator `@foo.bar`
        if b == b'@' {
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

        // Prefixed string `f"..."`, `r'...'`, `rb"""..."""`
        if matches!(b, b'f' | b'F' | b'r' | b'R' | b'b' | b'B' | b'u' | b'U') {
            let mut j = i + 1;
            if j < len && matches!(bytes[j], b'f' | b'F' | b'r' | b'R' | b'b' | b'B') {
                j += 1;
            }
            if j < len && (bytes[j] == b'"' || bytes[j] == b'\'') {
                let q = bytes[j];
                let start = i;
                if j + 2 < len && bytes[j + 1] == q && bytes[j + 2] == q {
                    *state = if q == b'"' { 3 } else { 4 };
                    i = j + 3;
                    while i < len {
                        if bytes[i] == b'\\' && i + 1 < len {
                            i += 2;
                        } else if i + 2 < len
                            && bytes[i] == q
                            && bytes[i + 1] == q
                            && bytes[i + 2] == q
                        {
                            i += 3;
                            *state = 0;
                            break;
                        } else {
                            i += 1;
                        }
                    }
                    push_span(&mut spans, start, i, SyntaxTokenKind::String);
                    continue;
                } else {
                    i = scan_quoted_string(bytes, j, q);
                    push_span(&mut spans, start, i, SyntaxTokenKind::String);
                    continue;
                }
            }
        }

        if b == b'"' || b == b'\'' {
            let start = i;
            if i + 2 < len && bytes[i + 1] == b && bytes[i + 2] == b {
                *state = if b == b'"' { 3 } else { 4 };
                i += 3;
                while i < len {
                    if bytes[i] == b'\\' && i + 1 < len {
                        i += 2;
                    } else if i + 2 < len
                        && bytes[i] == b
                        && bytes[i + 1] == b
                        && bytes[i + 2] == b
                    {
                        i += 3;
                        *state = 0;
                        break;
                    } else {
                        i += 1;
                    }
                }
                push_span(&mut spans, start, i, SyntaxTokenKind::String);
                continue;
            }
            i = scan_quoted_string(bytes, i, b);
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        if b.is_ascii_digit() {
            let start = i;
            i = scan_number(bytes, i, true);
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let kind = if is_python_keyword(word) {
                SyntaxTokenKind::Keyword
            } else if is_python_type(word)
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
