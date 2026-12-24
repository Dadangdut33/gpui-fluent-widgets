use super::scan::{next_non_space_is, push_span, scan_number, scan_quoted_string};
use super::{SyntaxSpan, SyntaxTokenKind};

pub(super) fn tokenize_json_line(line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();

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

        if b == b'"' {
            let start = i;
            i = scan_quoted_string(bytes, i, b'"');
            let kind = if next_non_space_is(bytes, i, b':') {
                SyntaxTokenKind::Property
            } else {
                SyntaxTokenKind::String
            };
            push_span(&mut spans, start, i, kind);
            continue;
        }

        if b.is_ascii_digit() || (b == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit()) {
            let start = i;
            if b == b'-' {
                i += 1;
            }
            i = scan_number(bytes, i, false);
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        if b.is_ascii_alphabetic() {
            let start = i;
            while i < len && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            let w = &line[start..i];
            let kind = if matches!(w, "true" | "false" | "null") {
                SyntaxTokenKind::Keyword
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

pub(super) fn tokenize_toml_line(line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();
    let mut seen_eq = false;

    while i < len {
        if *state == 3 {
            let start = i;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                } else if i + 2 < len
                    && bytes[i] == b'"'
                    && bytes[i + 1] == b'"'
                    && bytes[i + 2] == b'"'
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

        let b = bytes[i];
        if b == b'#' {
            push_span(&mut spans, i, len, SyntaxTokenKind::Comment);
            break;
        }

        // Table header `[section]` or `[[array]]`
        if i == bytes.iter().take_while(|c| c.is_ascii_whitespace()).count() && b == b'[' {
            let start = i;
            while i < len && bytes[i] != b']' {
                i += 1;
            }
            while i < len && bytes[i] == b']' {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Tag);
            continue;
        }

        if b == b'=' {
            seen_eq = true;
            push_span(&mut spans, i, i + 1, SyntaxTokenKind::Punctuation);
            i += 1;
            continue;
        }

        if b == b'"' {
            let start = i;
            if i + 2 < len && bytes[i + 1] == b'"' && bytes[i + 2] == b'"' {
                *state = 3;
                i += 3;
                while i < len {
                    if bytes[i] == b'\\' && i + 1 < len {
                        i += 2;
                    } else if i + 2 < len
                        && bytes[i] == b'"'
                        && bytes[i + 1] == b'"'
                        && bytes[i + 2] == b'"'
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
            i = scan_quoted_string(bytes, i, b'"');
            let kind = if !seen_eq && next_non_space_is(bytes, i, b'=') {
                SyntaxTokenKind::Property
            } else {
                SyntaxTokenKind::String
            };
            push_span(&mut spans, start, i, kind);
            continue;
        }

        if b == b'\'' {
            let start = i;
            i += 1;
            while i < len && bytes[i] != b'\'' {
                i += 1;
            }
            if i < len {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        if seen_eq
            && (b.is_ascii_digit() || (b == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit()))
        {
            let start = i;
            if b == b'-' {
                i += 1;
            }
            i = scan_number(bytes, i, false);
            // Allow ISO date/time suffixes like 2026-12-25T10:00:00Z
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b':' | b'.'))
            {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || matches!(bytes[i], b'_' | b'-' | b'.'))
            {
                i += 1;
            }
            let w = &line[start..i];
            let kind = if !seen_eq || next_non_space_is(bytes, i, b'=') {
                SyntaxTokenKind::Property
            } else if matches!(w, "true" | "false" | "inf" | "nan") {
                SyntaxTokenKind::Keyword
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

pub(super) fn tokenize_yaml_line(line: &str) -> Vec<SyntaxSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();

    let trimmed = line.trim();
    if trimmed == "---" || trimmed == "..." {
        return vec![SyntaxSpan::new(0, len, SyntaxTokenKind::Attribute)];
    }

    let mut seen_colon = false;
    while i < len {
        let b = bytes[i];

        if b == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
            push_span(&mut spans, i, len, SyntaxTokenKind::Comment);
            break;
        }

        if b == b'"' || b == b'\'' {
            let start = i;
            i = scan_quoted_string(bytes, i, b);
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        if matches!(b, b'&' | b'*') && i + 1 < len && !bytes[i + 1].is_ascii_whitespace() {
            let start = i;
            i += 1;
            while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b',' {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Lifetime);
            continue;
        }

        // Key before `: ` or trailing `:`
        if !seen_colon
            && (b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            && let Some(colon_rel) = line[i..].find(':')
        {
            let colon_abs = i + colon_rel;
            let after_colon_ok =
                colon_abs + 1 == len || bytes[colon_abs + 1].is_ascii_whitespace();
            let key_slice = &line[i..colon_abs];
            if after_colon_ok && !key_slice.contains('#') && !key_slice.contains('"') {
                push_span(&mut spans, i, colon_abs, SyntaxTokenKind::Property);
                push_span(
                    &mut spans,
                    colon_abs,
                    colon_abs + 1,
                    SyntaxTokenKind::Punctuation,
                );
                i = colon_abs + 1;
                seen_colon = true;
                continue;
            }
        }

        if seen_colon
            && (b.is_ascii_digit() || (b == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit()))
        {
            let start = i;
            if b == b'-' {
                i += 1;
            }
            i = scan_number(bytes, i, false);
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        if b.is_ascii_alphabetic() || b == b'_' || b == b'~' {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'-' | b'~'))
            {
                i += 1;
            }
            let w = &line[start..i];
            let kind = if matches!(
                w,
                "true" | "false" | "null" | "yes" | "no" | "~" | "True" | "False" | "Null"
            ) {
                SyntaxTokenKind::Keyword
            } else {
                SyntaxTokenKind::String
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
