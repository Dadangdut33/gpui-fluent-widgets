use super::scan::{next_non_space_is, push_span, scan_number, scan_quoted_string};
use super::{SyntaxSpan, SyntaxTokenKind};

fn is_sql_keyword(upper: &str) -> bool {
    matches!(
        upper,
        "SELECT"
            | "FROM"
            | "WHERE"
            | "JOIN"
            | "INNER"
            | "LEFT"
            | "RIGHT"
            | "FULL"
            | "OUTER"
            | "CROSS"
            | "ON"
            | "GROUP"
            | "BY"
            | "ORDER"
            | "HAVING"
            | "LIMIT"
            | "OFFSET"
            | "INSERT"
            | "INTO"
            | "VALUES"
            | "UPDATE"
            | "SET"
            | "DELETE"
            | "CREATE"
            | "TABLE"
            | "INDEX"
            | "VIEW"
            | "ALTER"
            | "DROP"
            | "IF"
            | "EXISTS"
            | "AS"
            | "AND"
            | "OR"
            | "NOT"
            | "IN"
            | "IS"
            | "NULL"
            | "TRUE"
            | "FALSE"
            | "DISTINCT"
            | "UNION"
            | "ALL"
            | "CASE"
            | "WHEN"
            | "THEN"
            | "ELSE"
            | "END"
            | "WITH"
            | "RETURNING"
            | "ASC"
            | "DESC"
            | "PRIMARY"
            | "KEY"
            | "FOREIGN"
            | "REFERENCES"
            | "DEFAULT"
            | "UNIQUE"
            | "CHECK"
            | "BETWEEN"
            | "LIKE"
            | "ILIKE"
            | "OVER"
            | "PARTITION"
    )
}

fn is_sql_type(upper: &str) -> bool {
    matches!(
        upper,
        "INT"
            | "INTEGER"
            | "BIGINT"
            | "SMALLINT"
            | "SERIAL"
            | "BIGSERIAL"
            | "TEXT"
            | "VARCHAR"
            | "CHAR"
            | "BOOLEAN"
            | "BOOL"
            | "TIMESTAMP"
            | "TIMESTAMPTZ"
            | "DATE"
            | "TIME"
            | "UUID"
            | "JSON"
            | "JSONB"
            | "NUMERIC"
            | "DECIMAL"
            | "FLOAT"
            | "DOUBLE"
            | "REAL"
            | "BYTEA"
    )
}

pub(super) fn tokenize_sql_line(line: &str, state: &mut u64) -> Vec<SyntaxSpan> {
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
        if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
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

        if b == b'\'' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\'' {
                    if i + 1 < len && bytes[i + 1] == b'\'' {
                        i += 2;
                    } else {
                        i += 1;
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::String);
            continue;
        }

        if b == b'"' || b == b'`' {
            let start = i;
            i = scan_quoted_string(bytes, i, b);
            push_span(&mut spans, start, i, SyntaxTokenKind::Property);
            continue;
        }

        if b.is_ascii_digit() {
            let start = i;
            i = scan_number(bytes, i, false);
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let upper = line[start..i].to_ascii_uppercase();
            let kind = if is_sql_keyword(&upper) {
                SyntaxTokenKind::Keyword
            } else if is_sql_type(&upper) {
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

fn is_shell_keyword(word: &str) -> bool {
    matches!(
        word,
        "if" | "then"
            | "else"
            | "elif"
            | "fi"
            | "for"
            | "in"
            | "do"
            | "done"
            | "while"
            | "until"
            | "case"
            | "esac"
            | "function"
            | "export"
            | "local"
            | "readonly"
            | "return"
            | "exit"
            | "echo"
            | "printf"
            | "cd"
            | "set"
            | "unset"
            | "source"
            | "true"
            | "false"
            | "sudo"
            | "cargo"
            | "git"
            | "npm"
            | "pnpm"
            | "docker"
            | "curl"
            | "foreach"
            | "param"
    )
}

pub(super) fn tokenize_shell_line(line: &str) -> Vec<SyntaxSpan> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut spans = Vec::new();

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

        if b == b'$' {
            let start = i;
            i += 1;
            if i < len && bytes[i] == b'{' {
                while i < len && bytes[i] != b'}' {
                    i += 1;
                }
                if i < len {
                    i += 1;
                }
            } else {
                while i < len
                    && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b':'))
                {
                    i += 1;
                }
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Attribute);
            continue;
        }

        if b == b'-'
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
            && i + 1 < len
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'-')
        {
            let start = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_'))
            {
                i += 1;
            }
            push_span(&mut spans, start, i, SyntaxTokenKind::Lifetime);
            continue;
        }

        if b.is_ascii_digit() {
            let start = i;
            i = scan_number(bytes, i, false);
            push_span(&mut spans, start, i, SyntaxTokenKind::Number);
            continue;
        }

        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'-')) {
                i += 1;
            }
            let w = &line[start..i];
            let kind = if is_shell_keyword(w) {
                SyntaxTokenKind::Keyword
            } else if next_non_space_is(bytes, i, b'=') {
                SyntaxTokenKind::Property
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
