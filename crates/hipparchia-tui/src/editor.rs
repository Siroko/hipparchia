use std::cmp::Ordering;

const MAX_UNDO_HISTORY: usize = 200;
const TAB_WIDTH: usize = 4;

/// A 0-based `(line, char_col)` position in the text buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cursor {
    pub row: usize,
    pub col: usize,
}

impl Ord for Cursor {
    fn cmp(&self, other: &Self) -> Ordering {
        self.row.cmp(&other.row).then_with(|| self.col.cmp(&other.col))
    }
}

impl PartialOrd for Cursor {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone)]
struct Snapshot {
    lines: Vec<String>,
    cursor: Cursor,
    selection_anchor: Option<Cursor>,
}

/// Ordinary (non-modal) UTF-8 text buffer with standard cursor movement,
/// Shift-selection, clipboard operations, undo/redo, and viewport scrolling.
#[derive(Debug, Clone)]
pub struct TextBuffer {
    lines: Vec<String>,
    cursor: Cursor,
    selection_anchor: Option<Cursor>,
    scroll_row: usize,
    scroll_col: usize,
    dirty: bool,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    clipboard: String,
}

impl TextBuffer {
    pub fn from_text(text: &str) -> Self {
        let lines = split_lines(text);
        Self {
            lines,
            cursor: Cursor::default(),
            selection_anchor: None,
            scroll_row: 0,
            scroll_col: 0,
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: String::new(),
        }
    }

    pub fn load_text(&mut self, text: &str) {
        self.lines = split_lines(text);
        self.cursor = Cursor::default();
        self.selection_anchor = None;
        self.scroll_row = 0;
        self.scroll_col = 0;
        self.dirty = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn to_text(&self) -> String {
        let mut out = self.lines.join("\n");
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn cursor(&self) -> Cursor {
        self.cursor
    }

    pub fn scroll_row(&self) -> usize {
        self.scroll_row
    }

    pub fn scroll_col(&self) -> usize {
        self.scroll_col
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    pub fn selection_range(&self) -> Option<(Cursor, Cursor)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor {
            return None;
        }
        if anchor < self.cursor {
            Some((anchor, self.cursor))
        } else {
            Some((self.cursor, anchor))
        }
    }

    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.selection_range()?;
        if start.row == end.row {
            let line = &self.lines[start.row];
            let s = char_to_byte(line, start.col);
            let e = char_to_byte(line, end.col);
            return Some(line[s..e].to_string());
        }
        let mut out = String::new();
        let first = &self.lines[start.row];
        out.push_str(&first[char_to_byte(first, start.col)..]);
        for line in &self.lines[(start.row + 1)..end.row] {
            out.push('\n');
            out.push_str(line);
        }
        out.push('\n');
        let last = &self.lines[end.row];
        out.push_str(&last[..char_to_byte(last, end.col)]);
        Some(out)
    }

    pub fn clear_selection(&mut self) {
        self.selection_anchor = None;
    }

    pub fn select_all(&mut self) {
        self.selection_anchor = Some(Cursor { row: 0, col: 0 });
        let last_row = self.lines.len().saturating_sub(1);
        let last_col = line_char_len(&self.lines[last_row]);
        self.cursor = Cursor {
            row: last_row,
            col: last_col,
        };
    }

    pub fn set_cursor(&mut self, row: usize, col: usize, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        let clamped_row = row.min(self.lines.len().saturating_sub(1));
        let clamped_col = col.min(line_char_len(&self.lines[clamped_row]));
        self.cursor = Cursor {
            row: clamped_row,
            col: clamped_col,
        };
        if !extend_selection {
            self.selection_anchor = None;
        }
    }

    pub fn move_left(&mut self, extend_selection: bool) {
        if !extend_selection {
            if let Some((start, _)) = self.selection_range() {
                self.cursor = start;
                self.selection_anchor = None;
                return;
            }
        }
        self.prepare_selection(extend_selection);
        if self.cursor.col > 0 {
            self.cursor.col -= 1;
        } else if self.cursor.row > 0 {
            self.cursor.row -= 1;
            self.cursor.col = line_char_len(&self.lines[self.cursor.row]);
        }
    }

    pub fn move_right(&mut self, extend_selection: bool) {
        if !extend_selection {
            if let Some((_, end)) = self.selection_range() {
                self.cursor = end;
                self.selection_anchor = None;
                return;
            }
        }
        self.prepare_selection(extend_selection);
        let len = line_char_len(&self.lines[self.cursor.row]);
        if self.cursor.col < len {
            self.cursor.col += 1;
        } else if self.cursor.row + 1 < self.lines.len() {
            self.cursor.row += 1;
            self.cursor.col = 0;
        }
    }

    pub fn move_up(&mut self, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        if self.cursor.row > 0 {
            self.cursor.row -= 1;
            self.cursor.col = self.cursor.col.min(line_char_len(&self.lines[self.cursor.row]));
        } else {
            self.cursor.col = 0;
        }
    }

    pub fn move_down(&mut self, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        if self.cursor.row + 1 < self.lines.len() {
            self.cursor.row += 1;
            self.cursor.col = self.cursor.col.min(line_char_len(&self.lines[self.cursor.row]));
        } else {
            self.cursor.col = line_char_len(&self.lines[self.cursor.row]);
        }
    }

    pub fn move_home(&mut self, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        let line = &self.lines[self.cursor.row];
        let first_non_ws = line
            .chars()
            .position(|c| !c.is_whitespace())
            .unwrap_or(0);
        if self.cursor.col == first_non_ws {
            self.cursor.col = 0;
        } else {
            self.cursor.col = first_non_ws;
        }
    }

    pub fn move_end(&mut self, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        self.cursor.col = line_char_len(&self.lines[self.cursor.row]);
    }

    pub fn move_page_up(&mut self, page_rows: usize, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        let step = page_rows.max(1);
        self.cursor.row = self.cursor.row.saturating_sub(step);
        self.cursor.col = self.cursor.col.min(line_char_len(&self.lines[self.cursor.row]));
    }

    pub fn move_page_down(&mut self, page_rows: usize, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        let step = page_rows.max(1);
        self.cursor.row = (self.cursor.row + step).min(self.lines.len().saturating_sub(1));
        self.cursor.col = self.cursor.col.min(line_char_len(&self.lines[self.cursor.row]));
    }

    pub fn move_word_left(&mut self, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        if self.cursor.col == 0 {
            if self.cursor.row > 0 {
                self.cursor.row -= 1;
                self.cursor.col = line_char_len(&self.lines[self.cursor.row]);
            }
            return;
        }
        let chars: Vec<char> = self.lines[self.cursor.row].chars().collect();
        let mut idx = self.cursor.col;
        while idx > 0 && !is_word_char(chars[idx - 1]) {
            idx -= 1;
        }
        while idx > 0 && is_word_char(chars[idx - 1]) {
            idx -= 1;
        }
        self.cursor.col = idx;
    }

    pub fn move_word_right(&mut self, extend_selection: bool) {
        self.prepare_selection(extend_selection);
        let chars: Vec<char> = self.lines[self.cursor.row].chars().collect();
        if self.cursor.col >= chars.len() {
            if self.cursor.row + 1 < self.lines.len() {
                self.cursor.row += 1;
                self.cursor.col = 0;
            }
            return;
        }
        let mut idx = self.cursor.col;
        while idx < chars.len() && is_word_char(chars[idx]) {
            idx += 1;
        }
        while idx < chars.len() && !is_word_char(chars[idx]) {
            idx += 1;
        }
        self.cursor.col = idx;
    }

    pub fn insert_char(&mut self, ch: char) {
        self.push_undo();
        self.delete_selection_inner();
        let byte_idx = char_to_byte(&self.lines[self.cursor.row], self.cursor.col);
        self.lines[self.cursor.row].insert(byte_idx, ch);
        self.cursor.col += 1;
        self.dirty = true;
    }

    pub fn insert_tab(&mut self) {
        self.insert_str(&" ".repeat(TAB_WIDTH));
    }

    pub fn insert_newline(&mut self) {
        self.push_undo();
        self.delete_selection_inner();

        let line = &self.lines[self.cursor.row];
        let indent_len = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        let indent: String = line.chars().take(indent_len.min(self.cursor.col)).collect();
        let split_byte = char_to_byte(line, self.cursor.col);
        let tail = self.lines[self.cursor.row].split_off(split_byte);
        let new_line = format!("{indent}{tail}");
        let new_col = indent.chars().count();

        self.cursor.row += 1;
        self.cursor.col = new_col;
        self.lines.insert(self.cursor.row, new_line);
        self.dirty = true;
    }

    pub fn insert_str(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.push_undo();
        self.delete_selection_inner();
        self.insert_str_raw(text);
        self.dirty = true;
    }

    pub fn backspace(&mut self) {
        if self.selection_range().is_some() {
            self.push_undo();
            self.delete_selection_inner();
            self.dirty = true;
            return;
        }
        if self.cursor.col == 0 && self.cursor.row == 0 {
            return;
        }
        self.push_undo();
        if self.cursor.col > 0 {
            let start = char_to_byte(&self.lines[self.cursor.row], self.cursor.col - 1);
            let end = char_to_byte(&self.lines[self.cursor.row], self.cursor.col);
            self.lines[self.cursor.row].replace_range(start..end, "");
            self.cursor.col -= 1;
        } else {
            let current = self.lines.remove(self.cursor.row);
            self.cursor.row -= 1;
            self.cursor.col = line_char_len(&self.lines[self.cursor.row]);
            self.lines[self.cursor.row].push_str(&current);
        }
        self.dirty = true;
    }

    pub fn delete(&mut self) {
        if self.selection_range().is_some() {
            self.push_undo();
            self.delete_selection_inner();
            self.dirty = true;
            return;
        }
        let len = line_char_len(&self.lines[self.cursor.row]);
        if self.cursor.col < len {
            self.push_undo();
            let start = char_to_byte(&self.lines[self.cursor.row], self.cursor.col);
            let end = char_to_byte(&self.lines[self.cursor.row], self.cursor.col + 1);
            self.lines[self.cursor.row].replace_range(start..end, "");
            self.dirty = true;
        } else if self.cursor.row + 1 < self.lines.len() {
            self.push_undo();
            let next = self.lines.remove(self.cursor.row + 1);
            self.lines[self.cursor.row].push_str(&next);
            self.dirty = true;
        }
    }

    pub fn copy(&mut self) -> Option<String> {
        if let Some(selected) = self.selected_text() {
            self.clipboard = selected.clone();
            return Some(selected);
        }
        // Standard editor convenience: copying with no selection copies the current line.
        let line = format!("{}\n", self.lines[self.cursor.row]);
        self.clipboard = line.clone();
        Some(line)
    }

    pub fn cut(&mut self) -> Option<String> {
        if let Some(selected) = self.selected_text() {
            self.clipboard = selected.clone();
            self.push_undo();
            self.delete_selection_inner();
            self.dirty = true;
            return Some(selected);
        }
        // Cut current line when no selection is active.
        self.push_undo();
        let line = format!("{}\n", self.lines[self.cursor.row]);
        self.clipboard = line.clone();
        if self.lines.len() == 1 {
            self.lines[0].clear();
            self.cursor.col = 0;
        } else {
            self.lines.remove(self.cursor.row);
            if self.cursor.row >= self.lines.len() {
                self.cursor.row = self.lines.len() - 1;
            }
            self.cursor.col = self.cursor.col.min(line_char_len(&self.lines[self.cursor.row]));
        }
        self.dirty = true;
        Some(line)
    }

    pub fn paste(&mut self) -> bool {
        if self.clipboard.is_empty() {
            return false;
        }
        let text = self.clipboard.clone();
        self.insert_str(&text);
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(self.snapshot());
        self.restore(prev);
        self.dirty = true;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(self.snapshot());
        self.restore(next);
        self.dirty = true;
        true
    }

    pub fn ensure_cursor_visible(&mut self, viewport_rows: usize, viewport_cols: usize) {
        let rows = viewport_rows.max(1);
        let cols = viewport_cols.max(1);

        if self.cursor.row < self.scroll_row {
            self.scroll_row = self.cursor.row;
        } else if self.cursor.row >= self.scroll_row + rows {
            self.scroll_row = self.cursor.row + 1 - rows;
        }

        if self.cursor.col < self.scroll_col {
            self.scroll_col = self.cursor.col;
        } else if self.cursor.col >= self.scroll_col + cols {
            self.scroll_col = self.cursor.col + 1 - cols;
        }
    }

    pub fn scroll_by(&mut self, delta_rows: isize) {
        let max_scroll = self.lines.len().saturating_sub(1);
        if delta_rows < 0 {
            self.scroll_row = self.scroll_row.saturating_sub(delta_rows.unsigned_abs());
        } else {
            self.scroll_row = (self.scroll_row + delta_rows as usize).min(max_scroll);
        }
    }

    fn prepare_selection(&mut self, extend: bool) {
        if extend {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor);
            }
        } else {
            self.selection_anchor = None;
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            lines: self.lines.clone(),
            cursor: self.cursor,
            selection_anchor: self.selection_anchor,
        }
    }

    fn restore(&mut self, snap: Snapshot) {
        self.lines = snap.lines;
        self.cursor = snap.cursor;
        self.selection_anchor = snap.selection_anchor;
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.snapshot());
        self.redo_stack.clear();
    }

    fn delete_selection_inner(&mut self) -> bool {
        let Some((start, end)) = self.selection_range() else {
            self.selection_anchor = None;
            return false;
        };
        if start.row == end.row {
            let s = char_to_byte(&self.lines[start.row], start.col);
            let e = char_to_byte(&self.lines[start.row], end.col);
            self.lines[start.row].replace_range(s..e, "");
        } else {
            let start_byte = char_to_byte(&self.lines[start.row], start.col);
            let end_byte = char_to_byte(&self.lines[end.row], end.col);
            let suffix = self.lines[end.row][end_byte..].to_string();
            self.lines[start.row].truncate(start_byte);
            self.lines[start.row].push_str(&suffix);
            self.lines.drain((start.row + 1)..=end.row);
        }
        self.cursor = start;
        self.selection_anchor = None;
        true
    }

    fn insert_str_raw(&mut self, text: &str) {
        let normalized = text.replace("\r\n", "\n");
        let parts: Vec<&str> = normalized.split('\n').collect();
        if parts.len() == 1 {
            let byte_idx = char_to_byte(&self.lines[self.cursor.row], self.cursor.col);
            self.lines[self.cursor.row].insert_str(byte_idx, parts[0]);
            self.cursor.col += parts[0].chars().count();
            return;
        }
        let split_byte = char_to_byte(&self.lines[self.cursor.row], self.cursor.col);
        let tail = self.lines[self.cursor.row].split_off(split_byte);
        self.lines[self.cursor.row].push_str(parts[0]);

        let mut insert_at = self.cursor.row + 1;
        for mid in &parts[1..parts.len() - 1] {
            self.lines.insert(insert_at, (*mid).to_string());
            insert_at += 1;
        }
        let last_part = parts[parts.len() - 1];
        let mut last_line = last_part.to_string();
        last_line.push_str(&tail);
        self.lines.insert(insert_at, last_line);

        self.cursor.row = insert_at;
        self.cursor.col = last_part.chars().count();
    }
}

fn split_lines(text: &str) -> Vec<String> {
    let normalized = text.replace("\r\n", "\n");
    let trimmed = normalized.strip_suffix('\n').unwrap_or(&normalized);
    if trimmed.is_empty() {
        vec![String::new()]
    } else {
        trimmed.split('\n').map(ToOwned::to_owned).collect()
    }
}

fn line_char_len(line: &str) -> usize {
    line.chars().count()
}

fn char_to_byte(line: &str, char_idx: usize) -> usize {
    line.char_indices()
        .nth(char_idx)
        .map(|(byte_idx, _)| byte_idx)
        .unwrap_or(line.len())
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_typing_selection_and_undo_redo() {
        let mut buf = TextBuffer::from_text("let x = 10;\nlet y = 20;\n");
        assert!(!buf.is_dirty());

        // Move right 4 chars ("let ") and select "x"
        for _ in 0..4 {
            buf.move_right(false);
        }
        buf.move_right(true);
        assert_eq!(buf.selected_text().as_deref(), Some("x"));

        // Replace selection by typing directly (non-modal!)
        buf.insert_char('z');
        assert_eq!(buf.lines()[0], "let z = 10;");
        assert!(buf.is_dirty());

        // Undo restores "x", redo reapplies "z"
        assert!(buf.undo());
        assert_eq!(buf.lines()[0], "let x = 10;");
        assert!(buf.redo());
        assert_eq!(buf.lines()[0], "let z = 10;");
    }

    #[test]
    fn copy_cut_paste_multiline_selection() {
        let mut buf = TextBuffer::from_text("alpha\nbeta\ngamma\n");
        buf.set_cursor(0, 2, false);
        buf.set_cursor(1, 2, true);
        assert_eq!(buf.selected_text().as_deref(), Some("pha\nbe"));

        let cut = buf.cut();
        assert_eq!(cut.as_deref(), Some("pha\nbe"));
        assert_eq!(buf.lines(), &["alta", "gamma"]);

        buf.set_cursor(1, 5, false);
        buf.insert_char(' ');
        assert!(buf.paste());
        assert_eq!(buf.lines(), &["alta", "gamma pha", "be"]);
    }

    #[test]
    fn auto_indent_on_newline() {
        let mut buf = TextBuffer::from_text("    h.circle(64.0, 64.0, 20.0);\n");
        buf.move_end(false);
        buf.insert_newline();
        assert_eq!(buf.cursor(), Cursor { row: 1, col: 4 });
        assert_eq!(buf.lines()[1], "    ");
    }

    #[test]
    fn handles_multibyte_utf8_safely() {
        let mut buf = TextBuffer::from_text("// café ▀\n");
        buf.move_end(false);
        buf.backspace();
        buf.insert_char('!');
        assert_eq!(buf.lines()[0], "// café !");
    }
}
