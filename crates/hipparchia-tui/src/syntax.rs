use ratatui::style::{Color, Modifier, Style};

/// Subtle, low-ink permacomputing syntax palette for Rust sketches.
/// Avoids harsh neon colors while preserving clear structural scannability.
#[derive(Debug, Clone, Copy)]
pub struct SyntaxTheme {
    pub normal: Style,
    pub keyword: Style,
    pub ty: Style,
    pub string: Style,
    pub number: Style,
    pub comment: Style,
    pub macro_call: Style,
    pub selection_bg: Color,
}

impl Default for SyntaxTheme {
    fn default() -> Self {
        Self {
            normal: Style::default().fg(Color::Reset),
            keyword: Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ty: Style::default().fg(Color::Cyan),
            string: Style::default().fg(Color::Yellow),
            number: Style::default().fg(Color::Gray),
            comment: Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::ITALIC),
            macro_call: Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD),
            selection_bg: Color::DarkGray,
        }
    }
}

/// Tokenizes a single line of Rust source into `(char_start, char_end, Style)` runs.
pub fn highlight_rust_line(line: &str, theme: &SyntaxTheme) -> Vec<(usize, usize, Style)> {
    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    let mut out = Vec::new();
    let mut i = 0;

    while i < len {
        // Line comment `//...`
        if chars[i] == '/' && i + 1 < len && chars[i + 1] == '/' {
            out.push((i, len, theme.comment));
            break;
        }

        // String literal `"..."`
        if chars[i] == '"' {
            let start = i;
            i += 1;
            while i < len {
                if chars[i] == '\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push((start, i, theme.string));
            continue;
        }

        // Character literal `'x'` (skip lifetimes like `'a`)
        if chars[i] == '\'' && i + 2 < len {
            if chars[i + 1] == '\\' && i + 3 < len && chars[i + 3] == '\'' {
                out.push((i, i + 4, theme.string));
                i += 4;
                continue;
            } else if chars[i + 2] == '\'' {
                out.push((i, i + 3, theme.string));
                i += 3;
                continue;
            }
        }

        // Numeric literal
        if chars[i].is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            out.push((start, i, theme.number));
            continue;
        }

        // Identifier / keyword / type / macro
        if chars[i].is_alphabetic() || chars[i] == '_' {
            let start = i;
            i += 1;
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let style = if i < len && chars[i] == '!' {
                i += 1;
                theme.macro_call
            } else if is_rust_keyword(&word) {
                theme.keyword
            } else if is_rust_type(&word)
                || word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            {
                theme.ty
            } else {
                theme.normal
            };
            out.push((start, i, style));
            continue;
        }

        // Punctuation / whitespace
        let start = i;
        i += 1;
        while i < len
            && !chars[i].is_alphabetic()
            && !chars[i].is_ascii_digit()
            && chars[i] != '_'
            && chars[i] != '"'
            && chars[i] != '\''
            && !(chars[i] == '/' && i + 1 < len && chars[i + 1] == '/')
        {
            i += 1;
        }
        out.push((start, i, theme.normal));
    }

    out
}

fn is_rust_keyword(word: &str) -> bool {
    matches!(
        word,
        "as" | "break"
            | "const"
            | "continue"
            | "crate"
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

fn is_rust_type(word: &str) -> bool {
    matches!(
        word,
        "bool"
            | "char"
            | "str"
            | "f32"
            | "f64"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_keywords_comments_strings_and_types() {
        let theme = SyntaxTheme::default();
        let line = "let x: f32 = 12.0; // hello \"world\"";
        let spans = highlight_rust_line(line, &theme);
        assert!(spans.iter().any(|(s, e, st)| &line[*s..*e] == "let" && *st == theme.keyword));
        assert!(spans.iter().any(|(s, e, st)| &line[*s..*e] == "f32" && *st == theme.ty));
        assert!(spans.iter().any(|(s, e, st)| &line[*s..*e] == "12.0" && *st == theme.number));
        assert!(spans
            .iter()
            .any(|(s, e, st)| line[*s..*e].starts_with("//") && *st == theme.comment));
    }
}
