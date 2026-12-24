use super::{SyntaxSpan, SyntaxTokenKind};

pub(super) fn push_span(spans: &mut Vec<SyntaxSpan>, s: usize, e: usize, k: SyntaxTokenKind) {
    if e <= s {
        return;
    }
    if let Some(last) = spans.last_mut()
        && last.kind == k
        && last.end == s
    {
        last.end = e;
        return;
    }
    spans.push(SyntaxSpan::new(s, e, k));
}

pub(super) fn scan_quoted_string(bytes: &[u8], start: usize, quote: u8) -> usize {
    let len = bytes.len();
    let mut i = start + 1;
    while i < len {
        if bytes[i] == b'\\' && i + 1 < len {
            i += 2;
        } else if bytes[i] == quote {
            i += 1;
            break;
        } else {
            i += 1;
        }
    }
    i
}

pub(super) fn scan_number(bytes: &[u8], start: usize, allow_ident_suffix: bool) -> usize {
    let len = bytes.len();
    let mut i = start;
    if bytes[i] == b'0'
        && i + 1 < len
        && matches!(bytes[i + 1], b'x' | b'X' | b'b' | b'B' | b'o' | b'O')
    {
        i += 2;
        while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
            i += 1;
        }
    } else {
        while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            i += 1;
        }
        if i + 1 < len && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
            i += 1;
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
            }
        }
        if i < len && matches!(bytes[i], b'e' | b'E') {
            let mut j = i + 1;
            if j < len && matches!(bytes[j], b'+' | b'-') {
                j += 1;
            }
            if j < len && bytes[j].is_ascii_digit() {
                i = j + 1;
                while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                    i += 1;
                }
            }
        }
    }
    if allow_ident_suffix {
        while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
            i += 1;
        }
    }
    i
}

pub(super) fn next_non_space_is(bytes: &[u8], mut i: usize, target: u8) -> bool {
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    i < bytes.len() && bytes[i] == target
}
