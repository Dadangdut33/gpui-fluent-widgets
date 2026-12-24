use super::scan::{next_non_space_is, push_span, scan_number, scan_quoted_string};
use super::{CustomLanguageSpec, SyntaxSpan, SyntaxTokenKind};

pub(super) fn tokenize_custom_spec_line(
    spec: &CustomLanguageSpec,
    line: &str,
    block_depth: &mut u64,
) -> Vec<SyntaxSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();
    let line_cmt = spec.line_comment.as_deref().filter(|s| !s.is_empty());
    let blk_cmt = spec
        .block_comment
        .as_ref()
        .filter(|(o, c)| !o.is_empty() && !c.is_empty())
        .map(|(o, c)| (o.as_ref(), c.as_ref()));

    while i < len {
        if *block_depth > 0 {
            if let Some((open, close)) = blk_cmt {
                let start = i;
                while i < len {
                    if spec.nested_block_comments && line[i..].starts_with(open) {
                        *block_depth += 1;
                        i += open.len();
                    } else if line[i..].starts_with(close) {
                        *block_depth = block_depth.saturating_sub(1);
                        i += close.len();
                        if *block_depth == 0 {
                            break;
                        }
                    } else {
                        i += line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                    }
                }
                push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
                continue;
            } else {
                *block_depth = 0;
            }
        }

        // Check block comment BEFORE line comment so e.g. Lua `--[[` wins over `--`!
        if let Some((open, close)) = blk_cmt
            && line[i..].starts_with(open)
        {
            let start = i;
            *block_depth = 1;
            i += open.len();
            while i < len && *block_depth > 0 {
                if spec.nested_block_comments && line[i..].starts_with(open) {
                    *block_depth += 1;
                    i += open.len();
                } else if line[i..].starts_with(close) {
                    *block_depth = block_depth.saturating_sub(1);
                    i += close.len();
                } else {
                    i += line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                }
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
            continue;
        }

        if let Some(lc) = line_cmt
            && line[i..].starts_with(lc)
        {
            push_span(&mut spans, i, len, SyntaxTokenKind::Comment);
            break;
        }

        let b = bytes[i];

        if let Some(prefix) = spec.attribute_prefix
            && line[i..].starts_with(prefix)
        {
            let start = i;
            i += prefix.len_utf8();
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Attribute);
            continue;
        }

        if (b == b'"' && spec.double_quoted_strings)
            || (b == b'\'' && spec.single_quoted_strings)
            || (b == b'`' && spec.backtick_strings)
        {
            let start = i;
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
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let is_kw = spec.keywords.iter().any(|k| {
                if spec.case_insensitive_keywords {
                    k.as_ref().eq_ignore_ascii_case(word)
                } else {
                    k.as_ref() == word
                }
            });
            let is_ty = spec.types.iter().any(|t| {
                if spec.case_insensitive_keywords {
                    t.as_ref().eq_ignore_ascii_case(word)
                } else {
                    t.as_ref() == word
                }
            });
            let kind = if is_kw {
                SyntaxTokenKind::Keyword
            } else if is_ty
                || (spec.highlight_pascal_types
                    && word.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
            {
                SyntaxTokenKind::TypeName
            } else if spec.highlight_call_functions && next_non_space_is(bytes, i, b'(') {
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
