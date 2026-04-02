use crate::tui::ratatui_vi::util::utf8::{byte_index_at_char, clamp_to_char_boundary, next_char_boundary};

#[derive(Debug, Clone)]
pub struct TextBuffer {
    pub(crate) lines: Vec<String>,
    pub(crate) cursor_row: usize,
    pub(crate) cursor_col_byte: usize,
    pub(crate) cursor_col_char: usize,
    pub(crate) desired_col_char: Option<usize>,
    pub(crate) revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditInput {
    InsertChar(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Tab,
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col_byte: 0,
            cursor_col_char: 0,
            desired_col_char: None,
            revision: 0,
        }
    }
}

impl TextBuffer {
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn from_text(text: &str) -> Self {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let mut e = Self {
            lines,
            ..Self::default()
        };
        e.set_cursor_end();
        e
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn cursor(&self) -> (usize, usize) {
        (self.cursor_row, self.cursor_col_char)
    }

    pub fn cursor_pos_bytes(&self) -> (usize, usize) {
        if self.lines.is_empty() {
            return (0, 0);
        }
        let row = self.cursor_row.min(self.lines.len().saturating_sub(1));
        let col_byte = clamp_to_char_boundary(&self.lines[row], self.cursor_col_byte);
        (row, col_byte)
    }

    pub fn next_char_boundary_in_line(&self, row: usize, col_byte: usize) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let row = row.min(self.lines.len().saturating_sub(1));
        let line = &self.lines[row];
        if col_byte >= line.len() {
            return line.len();
        }
        next_char_boundary(line, col_byte)
    }

    pub fn set_cursor_end(&mut self) {
        self.cursor_row = self.lines.len().saturating_sub(1);
        self.cursor_col_byte = self.lines[self.cursor_row].len();
        self.cursor_col_byte =
            clamp_to_char_boundary(&self.lines[self.cursor_row], self.cursor_col_byte);
        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
            .chars()
            .count();
        self.desired_col_char = None;
    }

    pub fn set_cursor(&mut self, row: usize, col_char: usize) {
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.cursor_row = row.min(self.lines.len().saturating_sub(1));
        self.cursor_col_byte = byte_index_at_char(self.current_line(), col_char);
        self.cursor_col_byte = clamp_to_char_boundary(self.current_line(), self.cursor_col_byte);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
        self.desired_col_char = None;
    }

    pub fn set_cursor_bytes(&mut self, row: usize, col_byte: usize) {
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.cursor_row = row.min(self.lines.len().saturating_sub(1));
        let line = &self.lines[self.cursor_row];
        let col_byte = col_byte.min(line.len());
        self.cursor_col_byte = clamp_to_char_boundary(line, col_byte);
        self.cursor_col_char = line[..self.cursor_col_byte].chars().count();
        self.desired_col_char = None;
    }

    pub fn set_cursor_pos_bytes(&mut self, pos: (usize, usize)) {
        self.set_cursor_bytes(pos.0, pos.1);
    }

    pub(super) fn current_line(&self) -> &str {
        &self.lines[self.cursor_row]
    }

    pub(super) fn current_line_mut(&mut self) -> &mut String {
        &mut self.lines[self.cursor_row]
    }

    pub(super) fn bump_revision(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    #[cfg(test)]
    pub(super) fn sync_cursor_col_char(&mut self) {
        if self.lines.is_empty() {
            self.cursor_row = 0;
            self.cursor_col_byte = 0;
            self.cursor_col_char = 0;
            return;
        }
        if self.cursor_row >= self.lines.len() {
            self.cursor_row = self.lines.len().saturating_sub(1);
        }
        let line = &self.lines[self.cursor_row];
        self.cursor_col_byte = clamp_to_char_boundary(line, self.cursor_col_byte);
        self.cursor_col_char = line[..self.cursor_col_byte].chars().count();
    }
}
