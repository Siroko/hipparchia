use crate::app::{BuildUiState, LayoutAreas, Pane, TuiApp};
use crate::explorer::TreeRowKind;
use crate::graphics::halfblock::HalfBlockCanvas;
use crate::graphics::ActiveProtocol;
use crate::syntax::{highlight_rust_line, SyntaxTheme};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use ratatui::Frame;

/// Renders the full TUI layout and records pane rectangles on `app.layout`.
pub fn render(frame: &mut Frame<'_>, app: &mut TuiApp) {
    let root = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(root);

    let main_area = vertical[0];
    let status_area = vertical[1];

    let mut areas = LayoutAreas::default();

    // Horizontal split: optional Explorer | Code | Right (Preview + Output)
    let (explorer_area, code_area, right_area) = if app.explorer_visible && main_area.width >= 72 {
        let exp_width = (main_area.width / 5).clamp(20, 28);
        let preview_width = ((main_area.width - exp_width) * 38 / 100).clamp(24, 68);
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(exp_width),
                Constraint::Min(24),
                Constraint::Length(preview_width),
            ])
            .split(main_area);
        (Some(cols[0]), cols[1], cols[2])
    } else {
        let preview_width = (main_area.width * 40 / 100).clamp(20, 68);
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(20), Constraint::Length(preview_width)])
            .split(main_area);
        (None, cols[0], cols[1])
    };

    let right_split = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(68), Constraint::Percentage(32)])
        .split(right_area);
    let preview_area = right_split[0];
    let output_area = right_split[1];

    areas.explorer = explorer_area;
    areas.code = code_area;
    areas.preview = preview_area;
    areas.output = output_area;

    if let Some(exp_rect) = explorer_area {
        areas.explorer_inner = Some(render_explorer(frame, app, exp_rect));
    }

    let (code_inner, gutter_w) = render_code(frame, app, code_area);
    areas.code_inner = code_inner;
    areas.code_gutter_width = gutter_w;

    areas.preview_inner = render_preview(frame, app, preview_area);
    areas.output_inner = render_output(frame, app, output_area);

    render_status_bar(frame, app, status_area);

    if app.show_help {
        render_help_overlay(frame, root);
    } else if app.focus == Pane::Code {
        place_editor_cursor(frame, app, code_inner, gutter_w);
    }

    app.layout = areas;
}

fn pane_block(title: String, focused: bool) -> Block<'static> {
    let border_style = if focused {
        Style::default().fg(Color::White)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let title_style = if focused {
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(Span::styled(title, title_style))
}

fn render_explorer(frame: &mut Frame<'_>, app: &mut TuiApp, area: Rect) -> Rect {
    let focused = app.focus == Pane::Explorer;
    let block = pane_block(" files ".to_string(), focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return inner;
    }

    app.explorer.ensure_visible(inner.height as usize);
    let rows = app.explorer.rows();
    let selected = app.explorer.selected_index();
    let scroll = app.explorer.scroll_offset();
    let active_path = app.sketch_path.as_deref();

    let mut lines = Vec::with_capacity(inner.height as usize);
    for vis_row in 0..inner.height as usize {
        let idx = scroll + vis_row;
        if let Some(row) = rows.get(idx) {
            let is_selected = idx == selected;
            let text = match &row.kind {
                TreeRowKind::Section {
                    expanded, count, ..
                } => {
                    let glyph = if *expanded { "▾" } else { "▸" };
                    format!("{glyph} {} ({count})", row.label)
                }
                TreeRowKind::File(path) => {
                    let is_open = active_path.is_some_and(|p| p == path.as_path());
                    let marker = if is_open { "*" } else { " " };
                    format!("  {marker}{}", row.label)
                }
            };
            let style = if is_selected && focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::UNDERLINED)
            } else if matches!(row.kind, TreeRowKind::Section { .. }) {
                Style::default()
                    .fg(Color::Gray)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Reset)
            };
            lines.push(Line::from(Span::styled(
                truncate_to_width(&text, inner.width as usize),
                style,
            )));
        } else {
            lines.push(Line::from(Span::styled(
                "~",
                Style::default().fg(Color::DarkGray),
            )));
        }
    }

    frame.render_widget(Paragraph::new(lines), inner);
    inner
}

fn render_code(frame: &mut Frame<'_>, app: &mut TuiApp, area: Rect) -> (Rect, u16) {
    let focused = app.focus == Pane::Code;
    let dirty = if app.editor.is_dirty() { " [+]" } else { "" };
    let title = format!(" {}{dirty} ", app.display_filename());
    let block = pane_block(title, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return (inner, 0);
    }

    let line_count = app.editor.line_count();
    let digits = line_count.max(1).to_string().len().max(3);
    // Format: `<digits>│ ` -> digits + 2 columns
    let gutter_w = (digits + 2) as u16;
    let text_cols = inner.width.saturating_sub(gutter_w).max(1) as usize;
    let text_rows = inner.height as usize;

    app.editor.ensure_cursor_visible(text_rows, text_cols);

    let scroll_row = app.editor.scroll_row();
    let scroll_col = app.editor.scroll_col();
    let selection = app.editor.selection_range();
    let cursor_row = app.editor.cursor().row;
    let theme = SyntaxTheme::default();
    let gutter_style = Style::default().fg(Color::DarkGray);
    let active_gutter_style = Style::default().fg(Color::Gray);
    let tilde_style = Style::default().fg(Color::DarkGray);

    let mut lines = Vec::with_capacity(text_rows);
    for vis_row in 0..text_rows {
        let row_idx = scroll_row + vis_row;
        if row_idx < line_count {
            let line_str = &app.editor.lines()[row_idx];
            let num_str = format!("{:>width$}│ ", row_idx + 1, width = digits);
            let num_style = if focused && row_idx == cursor_row {
                active_gutter_style
            } else {
                gutter_style
            };
            let mut spans = vec![Span::styled(num_str, num_style)];
            spans.extend(render_visible_code_line(
                line_str,
                row_idx,
                scroll_col,
                text_cols,
                selection,
                &theme,
            ));
            lines.push(Line::from(spans));
        } else {
            // Vim-aesthetic tilde marker on lines past EOF.
            let pad = format!("{:>width$}  ", "~", width = digits);
            lines.push(Line::from(Span::styled(pad, tilde_style)));
        }
    }

    frame.render_widget(Paragraph::new(lines), inner);
    (inner, gutter_w)
}

fn render_visible_code_line(
    line: &str,
    row_idx: usize,
    scroll_col: usize,
    max_cols: usize,
    selection: Option<(crate::editor::Cursor, crate::editor::Cursor)>,
    theme: &SyntaxTheme,
) -> Vec<Span<'static>> {
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() || scroll_col >= chars.len() {
        return Vec::new();
    }

    let vis_end = (scroll_col + max_cols).min(chars.len());
    let mut char_styles = vec![theme.normal; chars.len()];
    for (start, end, style) in highlight_rust_line(line, theme) {
        for st in &mut char_styles[start.min(chars.len())..end.min(chars.len())] {
            *st = style;
        }
    }

    if let Some((sel_start, sel_end)) = selection {
        if row_idx >= sel_start.row && row_idx <= sel_end.row {
            let s = if row_idx == sel_start.row {
                sel_start.col.min(chars.len())
            } else {
                0
            };
            let e = if row_idx == sel_end.row {
                sel_end.col.min(chars.len())
            } else {
                chars.len()
            };
            for st in &mut char_styles[s..e] {
                *st = st.bg(theme.selection_bg).fg(Color::White);
            }
        }
    }

    let mut spans = Vec::new();
    let mut i = scroll_col;
    while i < vis_end {
        let style = char_styles[i];
        let start = i;
        i += 1;
        while i < vis_end && char_styles[i] == style {
            i += 1;
        }
        let run: String = chars[start..i].iter().collect();
        spans.push(Span::styled(run, style));
    }
    spans
}

fn place_editor_cursor(frame: &mut Frame<'_>, app: &TuiApp, inner: Rect, gutter_w: u16) {
    let cursor = app.editor.cursor();
    let vis_y = cursor.row.saturating_sub(app.editor.scroll_row());
    let vis_x = cursor.col.saturating_sub(app.editor.scroll_col());
    let x = inner.x.saturating_add(gutter_w).saturating_add(vis_x as u16);
    let y = inner.y.saturating_add(vis_y as u16);
    if x < inner.x.saturating_add(inner.width) && y < inner.y.saturating_add(inner.height) {
        frame.set_cursor_position((x, y));
    }
}

fn render_preview(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) -> Rect {
    let focused = app.focus == Pane::Preview;
    let proto = app.active_protocol().label();
    let state = if let Some(sketch) = &app.active_sketch {
        let fc = sketch.runner.frame_count();
        let fps = sketch.runner.target_fps();
        let play_str = if app.playing {
            format!("{fps}fps")
        } else if app.paused_at_duration {
            "done".to_string()
        } else {
            "paused".to_string()
        };
        format!(" preview [{proto} · f{fc} · {play_str}] ")
    } else {
        format!(" preview [{proto}] ")
    };

    let block = pane_block(state, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return inner;
    }

    if let Some((canvas, _seq)) = app.current_frame() {
        if app.active_protocol() == ActiveProtocol::HalfBlock {
            frame.render_widget(
                HalfBlockCanvas {
                    rgba: canvas.rgba,
                    width: canvas.width,
                    height: canvas.height,
                    color_depth: app.caps.color_depth,
                    cell_px: app.caps.cell_px,
                },
                inner,
            );
        }
        // For Kitty and Sixel, leave `inner` clear in ratatui's buffer; the
        // image escape sequence is written directly after `terminal.draw()`.
    } else {
        let msg = match &app.build_state {
            BuildUiState::Building { .. } => "compiling wasm32 sketch...",
            BuildUiState::Failed { .. } => "build failed (see output)",
            _ => "press Ctrl+S to compile",
        };
        let pad_top = inner.height / 2;
        let mut lines = vec![Line::from(""); pad_top as usize];
        lines.push(Line::from(Span::styled(
            msg,
            Style::default().fg(Color::DarkGray),
        )));
        frame.render_widget(Paragraph::new(lines).centered(), inner);
    }

    inner
}

fn render_output(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) -> Rect {
    let focused = app.focus == Pane::Output;
    let title = match &app.build_state {
        BuildUiState::Failed { .. } => " output [error] ".to_string(),
        BuildUiState::Building { .. } => " output [building...] ".to_string(),
        _ if app.runtime_error.is_some() => " output [runtime error] ".to_string(),
        _ => " output ".to_string(),
    };
    let block = pane_block(title, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return inner;
    }

    let raw_lines = app.output_lines();
    let max_scroll = raw_lines.len().saturating_sub(inner.height as usize);
    let scroll = app.output_scroll.min(max_scroll) as u16;

    let styled: Vec<Line<'static>> = raw_lines
        .into_iter()
        .map(|l| {
            let trimmed = l.trim_start();
            let style = if trimmed.starts_with("error:")
                || trimmed.starts_with("error[")
                || trimmed.starts_with("runtime error:")
            {
                Style::default().fg(Color::Red)
            } else if trimmed.starts_with("warning:") || trimmed.starts_with("warning[") {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::Gray)
            };
            Line::from(Span::styled(l, style))
        })
        .collect();

    frame.render_widget(
        Paragraph::new(styled)
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        inner,
    );
    inner
}

fn render_status_bar(frame: &mut Frame<'_>, app: &TuiApp, area: Rect) {
    let bar_style = Style::default().fg(Color::Black).bg(Color::Gray);

    let cursor = app.editor.cursor();
    let dirty = if app.editor.is_dirty() { " [+]" } else { "" };
    let left = if let Some(notice) = &app.status_notice {
        format!(" {notice}")
    } else {
        format!(
            " {}{dirty}  [{}]  Ln {}, Col {}",
            app.display_filename(),
            app.focus.label(),
            cursor.row + 1,
            cursor.col + 1,
        )
    };

    let build_label = match &app.build_state {
        BuildUiState::Idle => "idle".to_string(),
        BuildUiState::Building { .. } => "building...".to_string(),
        BuildUiState::Ready { duration } => format!("ok {:.2}s", duration.as_secs_f32()),
        BuildUiState::Failed { .. } => "build error".to_string(),
    };
    let right = format!(
        "{build_label} | {} | Ctrl+S save  F1 help ",
        app.active_protocol().label()
    );

    let width = area.width as usize;
    let left_len = left.chars().count();
    let right_len = right.chars().count();

    let full = if left_len + right_len < width {
        let gap = width - left_len - right_len;
        format!("{left}{}{right}", " ".repeat(gap))
    } else {
        truncate_to_width(&format!("{left}  {right}"), width)
    };

    frame.render_widget(Paragraph::new(Span::styled(full, bar_style)), area);
}

fn render_help_overlay(frame: &mut Frame<'_>, root: Rect) {
    let w = root.width.clamp(1, 62);
    let h = root.height.clamp(1, 22);
    let x = root.x + (root.width.saturating_sub(w)) / 2;
    let y = root.y + (root.height.saturating_sub(h)) / 2;
    let popup = Rect::new(x, y, w, h);

    frame.render_widget(Clear, popup);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White))
        .title(Span::styled(
            " hipparchia-tui shortcuts (Esc to close) ",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ));

    let lines = vec![
        Line::from("  Files & Session"),
        Line::from("    Ctrl+S          Save sketch & live reload"),
        Line::from("    Ctrl+O          Focus file explorer"),
        Line::from("    Ctrl+N          New sketch from template"),
        Line::from("    Ctrl+B          Toggle file explorer"),
        Line::from("    Ctrl+Q          Quit"),
        Line::from(""),
        Line::from("  Editing (non-modal)"),
        Line::from("    Arrows / Home   Move cursor (Shift to select)"),
        Line::from("    Ctrl/Alt+Arrows Jump by word"),
        Line::from("    Ctrl+C / X / V  Copy / Cut / Paste"),
        Line::from("    Ctrl+Z / Y      Undo / Redo   Ctrl+A  Select all"),
        Line::from(""),
        Line::from("  Preview & Panes"),
        Line::from("    Ctrl+P          Play / Pause (0% CPU when paused)"),
        Line::from("    Ctrl+R          Restart sketch from frame 1"),
        Line::from("    Ctrl+G          Cycle render (auto/kitty/sixel/half)"),
        Line::from("    F6 / Ctrl+W     Next pane   Alt+1..4  Jump pane"),
        Line::from("    F1 / Ctrl+H     Toggle this help"),
    ];

    frame.render_widget(Paragraph::new(lines).block(block), popup);
}

fn truncate_to_width(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars <= 1 {
        return text.chars().take(max_chars).collect();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explorer::FileExplorer;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;
    use std::fs;

    #[test]
    fn renders_panes_tildes_status_and_help_overlay() {
        let temp = tempfile::tempdir().expect("tempdir");
        let file = temp.path().join("demo.rs");
        fs::write(&file, "fn main() {}\n").unwrap();
        let explorer = FileExplorer::from_roots(temp.path().to_path_buf(), None);
        let mut app = TuiApp::for_test(explorer, "fn main() {}\n");
        app.sketch_path = Some(file);

        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render(f, &mut app)).unwrap();

        let buf = terminal.backend().buffer();
        let screen: String = (0..30)
            .map(|y| {
                (0..100)
                    .map(|x| buf.cell((x, y)).unwrap().symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");

        assert!(screen.contains("files"));
        assert!(screen.contains("demo.rs"));
        assert!(screen.contains("preview [halfblock]"));
        assert!(screen.contains("output"));
        assert!(screen.contains("~"));
        assert!(screen.contains("F1 help"));

        app.show_help = true;
        terminal.draw(|f| render(f, &mut app)).unwrap();
        let buf = terminal.backend().buffer();
        let help_screen: String = (0..30)
            .map(|y| {
                (0..100)
                    .map(|x| buf.cell((x, y)).unwrap().symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(help_screen.contains("hipparchia-tui shortcuts"));
        assert!(help_screen.contains("Ctrl+S"));
    }
}
