use crate::diagnostics::{CompilerDiagnostic, DiagnosticSeverity};
use eframe::egui::{
    text::{LayoutJob, TextFormat, TextWrapping},
    Color32, FontId, Stroke,
};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Theme, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

struct HighlightAssets {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
}

static HIGHLIGHT_ASSETS: OnceLock<HighlightAssets> = OnceLock::new();

fn assets() -> &'static HighlightAssets {
    HIGHLIGHT_ASSETS.get_or_init(|| HighlightAssets {
        syntax_set: SyntaxSet::load_defaults_newlines(),
        theme_set: ThemeSet::load_defaults(),
    })
}

fn select_theme(dark_mode: bool) -> &'static Theme {
    let ts = &assets().theme_set;
    if dark_mode {
        ts.themes
            .get("base16-ocean.dark")
            .or_else(|| ts.themes.values().next())
            .expect("syntect default themes should be non-empty")
    } else {
        ts.themes
            .get("InspiredGitHub")
            .or_else(|| ts.themes.get("base16-ocean.light"))
            .or_else(|| ts.themes.values().next())
            .expect("syntect default themes should be non-empty")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CacheKey {
    code_hash: u64,
    code_len: usize,
    diagnostics_hash: u64,
    dark_mode: bool,
    highlighted_line: Option<usize>,
    font_size_bits: u32,
}

/// Cached Rust syntax highlighter that produces an `egui::text::LayoutJob`
/// with syntect token colors, diagnostic underlines, and line-level tints.
#[derive(Default)]
pub struct RustSyntaxHighlighter {
    last_key: Option<CacheKey>,
    last_job: Option<LayoutJob>,
}

impl RustSyntaxHighlighter {
    pub fn layout_job(
        &mut self,
        code: &str,
        diagnostics: &[CompilerDiagnostic],
        dark_mode: bool,
        highlighted_line: Option<usize>,
        font_size: f32,
    ) -> LayoutJob {
        let key = CacheKey {
            code_hash: hash_value(&code),
            code_len: code.len(),
            diagnostics_hash: hash_value(&diagnostics),
            dark_mode,
            highlighted_line,
            font_size_bits: font_size.to_bits(),
        };

        if self.last_key.as_ref() == Some(&key) {
            if let Some(job) = &self.last_job {
                return job.clone();
            }
        }

        let job = build_rust_layout_job(code, diagnostics, dark_mode, highlighted_line, font_size);
        self.last_key = Some(key);
        self.last_job = Some(job.clone());
        job
    }
}

/// Builds a non-wrapping `LayoutJob` with Rust syntax highlighting and inline
/// diagnostic styling (line background tints + span underlines).
pub fn build_rust_layout_job(
    code: &str,
    diagnostics: &[CompilerDiagnostic],
    dark_mode: bool,
    highlighted_line: Option<usize>,
    font_size: f32,
) -> LayoutJob {
    let assets = assets();
    let syntax = assets
        .syntax_set
        .find_syntax_by_extension("rs")
        .unwrap_or_else(|| assets.syntax_set.find_syntax_plain_text());
    let theme = select_theme(dark_mode);
    let mut highlighter = HighlightLines::new(syntax, theme);

    let mut job = LayoutJob {
        wrap: TextWrapping::no_max_width(),
        ..Default::default()
    };
    let font_id = FontId::monospace(font_size);

    for (idx, line_with_ending) in LinesWithEndings::from(code).enumerate() {
        let line_no = idx + 1;
        let line_bg = line_background_color(line_no, diagnostics, highlighted_line, dark_mode);
        let underline_spans = collect_line_underlines(line_no, diagnostics);

        let ranges = highlighter
            .highlight_line(line_with_ending, &assets.syntax_set)
            .unwrap_or_default();

        if ranges.is_empty() {
            let mut fmt = TextFormat::simple(
                font_id.clone(),
                if dark_mode {
                    Color32::from_gray(220)
                } else {
                    Color32::from_gray(30)
                },
            );
            fmt.background = line_bg;
            job.append(line_with_ending, 0.0, fmt);
            continue;
        }

        let mut col_cursor = 1usize; // 1-based char column within this line
        for (style, text) in ranges {
            let fg = syntect_to_color32(style.foreground);
            let italics = style.font_style.contains(FontStyle::ITALIC);

            if underline_spans.is_empty() {
                let mut fmt = TextFormat {
                    font_id: font_id.clone(),
                    color: fg,
                    background: line_bg,
                    italics,
                    ..Default::default()
                };
                if style.font_style.contains(FontStyle::UNDERLINE) {
                    fmt.underline = Stroke::new(1.0, fg);
                }
                job.append(text, 0.0, fmt);
                col_cursor += text.chars().count();
            } else {
                append_with_underlines(
                    &mut job,
                    text,
                    &mut col_cursor,
                    &font_id,
                    fg,
                    line_bg,
                    italics,
                    &underline_spans,
                );
            }
        }
    }

    job
}

#[allow(clippy::too_many_arguments)]
fn append_with_underlines(
    job: &mut LayoutJob,
    text: &str,
    col_cursor: &mut usize,
    font_id: &FontId,
    fg: Color32,
    line_bg: Color32,
    italics: bool,
    underlines: &[(usize, usize, DiagnosticSeverity)],
) {
    let mut chunk_start_byte = 0usize;
    let mut current_sev: Option<DiagnosticSeverity> = None;
    let mut has_started = false;

    for (byte_idx, ch) in text.char_indices() {
        let col = *col_cursor;
        *col_cursor += 1;

        let sev = if ch == '\n' || ch == '\r' {
            None
        } else {
            strongest_underline_at(col, underlines)
        };

        if !has_started {
            has_started = true;
            current_sev = sev;
            chunk_start_byte = byte_idx;
        } else if sev != current_sev {
            let slice = &text[chunk_start_byte..byte_idx];
            append_styled_slice(job, slice, font_id, fg, line_bg, italics, current_sev);
            chunk_start_byte = byte_idx;
            current_sev = sev;
        }
    }

    if has_started && chunk_start_byte < text.len() {
        let slice = &text[chunk_start_byte..];
        append_styled_slice(job, slice, font_id, fg, line_bg, italics, current_sev);
    }
}

fn append_styled_slice(
    job: &mut LayoutJob,
    slice: &str,
    font_id: &FontId,
    fg: Color32,
    line_bg: Color32,
    italics: bool,
    underline_sev: Option<DiagnosticSeverity>,
) {
    let underline = match underline_sev {
        Some(DiagnosticSeverity::Error) => Stroke::new(1.5, Color32::from_rgb(240, 82, 82)),
        Some(DiagnosticSeverity::Warning) => Stroke::new(1.5, Color32::from_rgb(235, 185, 60)),
        _ => Stroke::NONE,
    };
    job.append(
        slice,
        0.0,
        TextFormat {
            font_id: font_id.clone(),
            color: fg,
            background: line_bg,
            italics,
            underline,
            ..Default::default()
        },
    );
}

fn strongest_underline_at(
    col: usize,
    underlines: &[(usize, usize, DiagnosticSeverity)],
) -> Option<DiagnosticSeverity> {
    let mut best: Option<DiagnosticSeverity> = None;
    for &(start, end, sev) in underlines {
        let end_eff = end.max(start + 1);
        if col >= start && col < end_eff {
            best = Some(match best {
                Some(prev) => prev.min(sev),
                None => sev,
            });
        }
    }
    best
}

fn collect_line_underlines(
    line_no: usize,
    diagnostics: &[CompilerDiagnostic],
) -> Vec<(usize, usize, DiagnosticSeverity)> {
    let mut out = Vec::new();
    for d in diagnostics {
        if line_no < d.line_start || line_no > d.line_end {
            continue;
        }
        let col_start = if line_no == d.line_start {
            d.column_start.max(1)
        } else {
            1
        };
        let col_end = if line_no == d.line_end {
            d.column_end.max(col_start + 1)
        } else {
            usize::MAX
        };
        out.push((col_start, col_end, d.severity));
    }
    out
}

fn line_background_color(
    line_no: usize,
    diagnostics: &[CompilerDiagnostic],
    highlighted_line: Option<usize>,
    dark_mode: bool,
) -> Color32 {
    if highlighted_line == Some(line_no) {
        return if dark_mode {
            Color32::from_rgba_unmultiplied(70, 130, 220, 65)
        } else {
            Color32::from_rgba_unmultiplied(70, 130, 220, 45)
        };
    }

    let mut worst: Option<DiagnosticSeverity> = None;
    for d in diagnostics {
        if line_no >= d.line_start && line_no <= d.line_end {
            worst = Some(match worst {
                Some(prev) => prev.min(d.severity),
                None => d.severity,
            });
        }
    }

    match worst {
        Some(DiagnosticSeverity::Error) => {
            if dark_mode {
                Color32::from_rgba_unmultiplied(220, 60, 60, 36)
            } else {
                Color32::from_rgba_unmultiplied(220, 60, 60, 28)
            }
        }
        Some(DiagnosticSeverity::Warning) => Color32::from_rgba_unmultiplied(230, 175, 45, 28),
        _ => Color32::TRANSPARENT,
    }
}

fn syntect_to_color32(c: syntect::highlighting::Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

fn hash_value<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Converts a 1-based `(line, col)` location into a 0-based Unicode character
/// offset suitable for `egui::text::CCursor::new`.
pub fn line_col_to_char_index(code: &str, target_line: usize, target_col: usize) -> usize {
    let target_line = target_line.max(1);
    let target_col = target_col.max(1);

    let mut current_line = 1usize;
    let mut current_col = 1usize;
    let mut char_idx = 0usize;

    for ch in code.chars() {
        if current_line == target_line && current_col >= target_col {
            return char_idx;
        }
        if ch == '\n' {
            if current_line == target_line {
                return char_idx;
            }
            current_line += 1;
            current_col = 1;
        } else {
            current_col += 1;
        }
        char_idx += 1;
    }

    char_idx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_job_preserves_exact_source_text_and_produces_colored_sections() {
        let code = "use hipparchia::prelude::*;\nfn main() {\n    let x: u32 = \"oops\";\n}\n";
        let diag = CompilerDiagnostic {
            severity: DiagnosticSeverity::Error,
            code: Some("E0308".to_string()),
            message: "mismatched types".to_string(),
            label: Some("expected `u32`, found `&str`".to_string()),
            notes: Vec::new(),
            line_start: 3,
            line_end: 3,
            column_start: 18,
            column_end: 24,
            rendered: String::new(),
        };

        let job = build_rust_layout_job(code, &[diag], true, None, 13.0);
        assert_eq!(job.text, code);
        assert!(
            job.sections.len() > 3,
            "expected multiple syntax-highlighted sections"
        );
        assert!(
            job.sections.iter().any(|s| s.format.underline != Stroke::NONE),
            "expected diagnostic underline on error span"
        );
    }

    #[test]
    fn line_col_to_char_index_handles_multiline_and_clamping() {
        let code = "line1\nline2\nline3";
        assert_eq!(line_col_to_char_index(code, 1, 1), 0);
        assert_eq!(line_col_to_char_index(code, 2, 1), 6);
        assert_eq!(line_col_to_char_index(code, 2, 4), 9);
        assert_eq!(line_col_to_char_index(code, 2, 99), 11);
        assert_eq!(line_col_to_char_index(code, 99, 1), code.chars().count());
    }
}
