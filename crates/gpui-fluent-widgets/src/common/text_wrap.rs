/// Character width classification for CJK/Latin-aware text wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharType {
    Space,
    Asian,
    Latin,
}

/// CJK/Latin-aware text wrapper matching `TextWrap`.
pub struct TextWrap;

impl TextWrap {
    pub fn char_type(ch: char) -> CharType {
        if ch.is_whitespace() {
            CharType::Space
        } else if ('\u{1100}'..='\u{11FF}').contains(&ch)
            || ('\u{2E80}'..='\u{A4CF}').contains(&ch)
            || ('\u{AC00}'..='\u{D7A3}').contains(&ch)
            || ('\u{F900}'..='\u{FAFF}').contains(&ch)
            || ('\u{FE30}'..='\u{FE4F}').contains(&ch)
            || ('\u{FF00}'..='\u{FFEF}').contains(&ch)
            || ('\u{20000}'..='\u{2A6DF}').contains(&ch)
        {
            CharType::Asian
        } else {
            CharType::Latin
        }
    }

    pub fn char_width(ch: char) -> usize {
        if Self::char_type(ch) == CharType::Asian {
            2
        } else {
            1
        }
    }

    pub fn display_width(text: &str) -> usize {
        text.chars().map(Self::char_width).sum()
    }

    /// Wraps `text` cleanly to at most `max_width` display columns (CJK counts as 2).
    pub fn wrap(text: &str, max_width: usize) -> String {
        let limit = max_width.max(4);
        let mut lines = Vec::new();
        for paragraph in text.lines() {
            if paragraph.is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut cur = String::new();
            let mut cur_w = 0usize;
            for ch in paragraph.chars() {
                let w = Self::char_width(ch);
                if cur_w + w > limit && !cur.is_empty() {
                    if Self::char_type(ch) != CharType::Asian
                        && let Some(pos) = cur.rfind(' ')
                    {
                        let rest = cur[pos + 1..].to_string();
                        cur.truncate(pos);
                        lines.push(cur);
                        cur = rest;
                        cur_w = Self::display_width(&cur);
                    } else {
                        lines.push(std::mem::take(&mut cur));
                        cur_w = 0;
                    }
                }
                if cur.is_empty() && ch == ' ' {
                    continue;
                }
                cur.push(ch);
                cur_w += w;
            }
            if !cur.is_empty() {
                lines.push(cur);
            }
        }
        lines.join("\n")
    }
}
