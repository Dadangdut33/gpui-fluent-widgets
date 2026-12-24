use super::scan::{next_non_space_is, push_span, scan_number, scan_quoted_string};
use super::{SyntaxSpan, SyntaxTokenKind};

fn is_rust_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
    )
}

fn is_rust_primitive(word: &str) -> bool {
    matches!(
        word,
        "bool"
            | "char"
            | "str"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "f32"
            | "f64"
            | "String"
            | "Option"
            | "Result"
            | "Vec"
            | "Arc"
            | "Rc"
            | "Box"
            | "Some"
            | "None"
            | "Ok"
            | "Err"
    )
}

pub(super) fn tokenize_rust_line(line: &str, block_comment_depth: &mut u64) -> Vec<SyntaxSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();

    while i < len {
        if *block_comment_depth > 0 {
            let start = i;
            while i < len {
                if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    *block_comment_depth += 1;
                    i += 2;
                } else if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    *block_comment_depth -= 1;
                    i += 2;
                    if *block_comment_depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
            continue;
        }

        let b = bytes[i];

        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            push_span(&mut spans, i, len, SyntaxTokenKind::Comment);
            break;
        }

        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start = i;
            *block_comment_depth = 1;
            i += 2;
            while i < len && *block_comment_depth > 0 {
                if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    *block_comment_depth += 1;
                    i += 2;
                } else if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    *block_comment_depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
            continue;
        }

        if b == b'#'
            && ((i + 1 < len && bytes[i + 1] == b'[')
                || (i + 2 < len && bytes[i + 1] == b'!' && bytes[i + 2] == b'['))
        {
            let start = i;
            let mut depth = 0usize;
            while i < len {
                if bytes[i] == b'[' {
                    depth += 1;
                } else if bytes[i] == b']' {
                    depth = depth.saturating_sub(1);
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                    continue;
                }
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Attribute);
            continue;
        }

        if b == b'r' && i + 1 < len && (bytes[i + 1] == b'"' || bytes[i + 1] == b'#') {
            let start = i;
            let mut j = i + 1;
            let mut hashes = 0usize;
            while j < len && bytes[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < len && bytes[j] == b'"' {
                j += 1;
                while j < len {
                    if bytes[j] == b'"' {
                        let mut ok = true;
                        for k in 0..hashes {
                            if j + 1 + k >= len || bytes[j + 1 + k] != b'#' {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            j += 1 + hashes;
                            break;
                        }
                    }
                    j += 1;
                }
                push_span(&mut spans, start, j, SyntaxTokenKind::String);
                i = j;
                continue;
            }
        }

        if b == b'"' {
            let start = i;
            i = scan_quoted_string(bytes, i, b'"');
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        if b == b'\'' {
            let start = i;
            if i + 2 < len && bytes[i + 1] == b'\\' {
                i += 2;
                while i < len && bytes[i] != b'\'' {
                    i += 1;
                }
                if i < len {
                    i += 1;
                }
                push_span(&mut spans, start, i, SyntaxTokenKind::String);
                continue;
            }
            let rest = &line[i + 1..];
            let mut ch_it = rest.char_indices();
            if let Some((_, c0)) = ch_it.next() {
                let after_c0 = c0.len_utf8();
                if rest.as_bytes().get(after_c0) == Some(&b'\'') {
                    i = i + 1 + after_c0 + 1;
                    push_span(&mut spans, start, i, SyntaxTokenKind::String);
                    continue;
                }
            }
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Lifetime);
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
            let kind = if i < len && bytes[i] == b'!' {
                i += 1;
                SyntaxTokenKind::Macro
            } else if is_rust_keyword(word) {
                SyntaxTokenKind::Keyword
            } else if is_rust_primitive(word)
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
