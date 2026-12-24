use super::scan::{next_non_space_is, push_span, scan_number, scan_quoted_string};
use super::{SyntaxSpan, SyntaxTokenKind};

pub(super) fn tokenize_html_line(line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
    // state: 0 = normal, 5 = inside <!-- ... -->
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();

    while i < len {
        if *state == 5 {
            let start = i;
            while i < len {
                if i + 2 < len
                    && bytes[i] == b'-'
                    && bytes[i + 1] == b'-'
                    && bytes[i + 2] == b'>'
                {
                    i += 3;
                    *state = 0;
                    break;
                }
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
            continue;
        }

        if bytes[i] == b'<' {
            // Comment `<!-- ... -->`
            if i + 3 < len
                && bytes[i + 1] == b'!'
                && bytes[i + 2] == b'-'
                && bytes[i + 3] == b'-'
            {
                let start = i;
                *state = 5;
                i += 4;
                while i < len {
                    if i + 2 < len
                        && bytes[i] == b'-'
                        && bytes[i + 1] == b'-'
                        && bytes[i + 2] == b'>'
                    {
                        i += 3;
                        *state = 0;
                        break;
                    }
                    i += 1;
                }
                push_span(&mut spans, start, i, SyntaxTokenKind::Comment);
                continue;
            }

            // Doctype `<!DOCTYPE ...>`
            if i + 1 < len && bytes[i + 1] == b'!' {
                let start = i;
                while i < len && bytes[i] != b'>' {
                    i += 1;
                }
                if i < len {
                    i += 1;
                }
                push_span(&mut spans, start, i, SyntaxTokenKind::Attribute);
                continue;
            }

            // Opening or closing tag `<div class="card">`
            let tag_open_end = if i + 1 < len && bytes[i + 1] == b'/' {
                i + 2
            } else {
                i + 1
            };
            push_span(&mut spans, i, tag_open_end, SyntaxTokenKind::Punctuation);
            i = tag_open_end;

            let name_start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_' | b':'))
            {
                i += 1;
            }
            push_span(&mut spans, name_start, i, SyntaxTokenKind::Tag);

            // Attributes until `>`
            while i < len && bytes[i] != b'>' {
                let b = bytes[i];
                if b.is_ascii_whitespace() {
                    let s = i;
                    while i < len && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    push_span(&mut spans, s, i, SyntaxTokenKind::Plain);
                } else if b == b'"' || b == b'\'' {
                    let s = i;
                    i = scan_quoted_string(bytes, i, b);
                    push_span(&mut spans, s, i, SyntaxTokenKind::String);
                } else if b == b'/' && i + 1 < len && bytes[i + 1] == b'>' {
                    push_span(&mut spans, i, i + 2, SyntaxTokenKind::Punctuation);
                    i += 2;
                    break;
                } else if b == b'=' {
                    push_span(&mut spans, i, i + 1, SyntaxTokenKind::Punctuation);
                    i += 1;
                } else if b.is_ascii_alphabetic() || b == b'_' || b == b'@' || b == b':' {
                    let s = i;
                    while i < len
                        && (bytes[i].is_ascii_alphanumeric()
                            || matches!(bytes[i], b'-' | b'_' | b':' | b'@' | b'.'))
                    {
                        i += 1;
                    }
                    push_span(&mut spans, s, i, SyntaxTokenKind::Property);
                } else {
                    let ch_len = line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                    push_span(&mut spans, i, i + ch_len, SyntaxTokenKind::Punctuation);
                    i += ch_len;
                }
            }
            if i < len && bytes[i] == b'>' {
                push_span(&mut spans, i, i + 1, SyntaxTokenKind::Punctuation);
                i += 1;
            }
            continue;
        }

        // Entity `&nbsp;`
        if bytes[i] == b'&' {
            let start = i;
            let mut j = i + 1;
            while j < len && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'#') {
                j += 1;
            }
            if j < len && bytes[j] == b';' {
                push_span(&mut spans, start, j + 1, SyntaxTokenKind::Macro);
                i = j + 1;
                continue;
            }
        }

        let start = i;
        while i < len && bytes[i] != b'<' && bytes[i] != b'&' {
            i += 1;
        }
        push_span(&mut spans, start, i, SyntaxTokenKind::Plain);
    }

    spans
}

pub(super) fn tokenize_css_line(line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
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

        if b == b'@' {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Keyword);
            continue;
        }

        if b == b'"' || b == b'\'' {
            let start = i;
            i = scan_quoted_string(bytes, i, b);
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        // Hex color `#22d3ee` or `#id` selector
        if b == b'#' {
            let start = i;
            i += 1;
            let mut all_hex = true;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-' || bytes[i] == b'_')
            {
                if !bytes[i].is_ascii_hexdigit() {
                    all_hex = false;
                }
                i += 1;
            }
            let hex_len = i - start - 1;
            let kind = if all_hex && matches!(hex_len, 3 | 4 | 6 | 8) {
                SyntaxTokenKind::Number
            } else {
                SyntaxTokenKind::Tag
            };
            push_span(&mut spans, start, i, kind);
            continue;
        }

        // Class selector `.btn-primary`
        if b == b'.'
            && i + 1 < len
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_')
        {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_')) {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Tag);
            continue;
        }

        // Numbers with units (`12px`, `1.5rem`, `100%`, `200ms`)
        if b.is_ascii_digit() {
            let start = i;
            i = scan_number(bytes, i, true);
            if i < len && bytes[i] == b'%' {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        // Custom property `--accent-color` or property name `background:` or function `rgba(`
        if b.is_ascii_alphabetic() || b == b'-' || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_')) {
                i += 1;
            }
            let w = &line[start..i];
            let kind = if w.starts_with("--") {
                SyntaxTokenKind::Attribute
            } else if next_non_space_is(bytes, i, b'(') {
                SyntaxTokenKind::Function
            } else if next_non_space_is(bytes, i, b':') {
                SyntaxTokenKind::Property
            } else if matches!(
                w,
                "important"
                    | "auto"
                    | "none"
                    | "inherit"
                    | "initial"
                    | "solid"
                    | "flex"
                    | "grid"
                    | "block"
                    | "inline"
            ) {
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

pub(super) fn tokenize_markdown_line(line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
    // state: 0 = normal, 6 = inside fenced code block
    let trimmed = line.trim_start();
    if trimmed.starts_with("```") {
        *state = if *state == 6 { 0 } else { 6 };
        return vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::Attribute)];
    }
    if *state == 6 {
        return vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::String)];
    }
    if trimmed.starts_with('#') {
        return vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::Tag)];
    }
    if trimmed.starts_with('>') {
        return vec![SyntaxSpan::new(0, line.len(), SyntaxTokenKind::Comment)];
    }

    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();

    while i < len {
        if bytes[i] == b'`' {
            let start = i;
            i += 1;
            while i < len && bytes[i] != b'`' {
                i += 1;
            }
            if i < len {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }
        if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'*') {
                i += 1;
            }
            if i + 1 < len {
                i += 2;
            } else {
                i = len;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Keyword);
            continue;
        }
        if bytes[i] == b'[' {
            let start = i;
            if let Some(close_br) = line[i..].find("](") {
                let mid = i + close_br;
                if let Some(close_p) = line[mid + 2..].find(')') {
                    let end = mid + 2 + close_p + 1;
                    push_span(&mut spans, start, mid + 1, SyntaxTokenKind::Function);
                    push_span(&mut spans, mid + 1, end, SyntaxTokenKind::String);
                    i = end;
                    continue;
                }
            }
        }
        let ch_len = line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        push_span(&mut spans, i, i + ch_len, SyntaxTokenKind::Plain);
        i += ch_len;
    }

    spans
}

pub(super) fn tokenize_diff_line(line: &str) -> Vec<SyntaxSpan> {
    let kind = if line.starts_with("diff ") || line.starts_with("index ") {
        SyntaxTokenKind::Keyword
    } else if line.starts_with("+++ ") || line.starts_with("--- ") {
        SyntaxTokenKind::Attribute
    } else if line.starts_with("@@") {
        SyntaxTokenKind::Function
    } else if line.starts_with('+') {
        SyntaxTokenKind::Added
    } else if line.starts_with('-') {
        SyntaxTokenKind::Removed
    } else {
        SyntaxTokenKind::Plain
    };
    vec![SyntaxSpan::new(0, line.len(), kind)]
}
