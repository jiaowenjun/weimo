use crate::tui::ratatui_vi::register::RegisterKind;
use crate::tui::ratatui_vi::selection::{CursorPos, Selection};
use crate::tui::ratatui_vi::util::utf8::{byte_index_at_char, clamp_to_char_boundary, next_char_boundary};

use super::{TextBuffer, is_word_char_big, is_word_char_small, normalize_charwise_range};

impl TextBuffer {
    pub fn yank_selection(&self, selection: Selection) -> (String, RegisterKind) {
        match selection {
            Selection::Charwise { start, end } => {
                let ((start_row, start_col_byte), (end_row, end_col_byte)) =
                    normalize_charwise_range(start, end);
                (
                    self.yank_range_bytes(start_row, start_col_byte, end_row, end_col_byte),
                    RegisterKind::Charwise,
                )
            }
            Selection::Linewise { start_row, end_row } => {
                if self.lines.is_empty() || start_row > end_row {
                    return (String::new(), RegisterKind::Linewise);
                }
                let start_row = start_row.min(self.lines.len().saturating_sub(1));
                let end_row = end_row.min(self.lines.len().saturating_sub(1));
                let text = self.lines[start_row..=end_row].join("\n");
                (text, RegisterKind::Linewise)
            }
            Selection::Blockwise { start, end } => self.yank_blockwise(start, end),
        }
    }

    pub fn yank_current_line(&self) -> String {
        self.lines
            .get(self.cursor_row)
            .cloned()
            .unwrap_or_else(String::new)
    }

    pub fn yank_to_word_start_small(&self) -> String {
        self.yank_to_word_start(is_word_char_small)
    }

    pub fn yank_to_word_start_big(&self) -> String {
        self.yank_to_word_start(is_word_char_big)
    }

    pub fn yank_to_word_end_small(&self) -> String {
        self.yank_to_word_end(is_word_char_small)
    }

    pub fn yank_to_word_end_big(&self) -> String {
        self.yank_to_word_end(is_word_char_big)
    }

    pub fn yank_to_line_end(&self) -> String {
        let row = self.cursor_row;
        let start = clamp_to_char_boundary(&self.lines[row], self.cursor_col_byte);
        let end = self.lines[row].len();
        self.yank_range_bytes(row, start, row, end)
    }

    pub fn paste_line_below(&mut self, line: &str) -> bool {
        self.desired_col_char = None;
        let text = line.replace("\r\n", "\n").replace('\r', "\n");
        let parts: Vec<&str> = text.split('\n').collect();
        if parts.is_empty() {
            return false;
        }

        let insert_at = (self.cursor_row + 1).min(self.lines.len());
        for (i, part) in parts.iter().enumerate() {
            self.lines.insert(insert_at + i, (*part).to_string());
        }
        self.cursor_row = insert_at;
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
        self.bump_revision();
        true
    }

    pub fn paste_line_above(&mut self, line: &str) -> bool {
        self.desired_col_char = None;
        let text = line.replace("\r\n", "\n").replace('\r', "\n");
        let parts: Vec<&str> = text.split('\n').collect();
        if parts.is_empty() {
            return false;
        }

        let insert_at = self.cursor_row.min(self.lines.len());
        for (i, part) in parts.iter().enumerate() {
            self.lines.insert(insert_at + i, (*part).to_string());
        }
        self.cursor_row = insert_at;
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
        self.bump_revision();
        true
    }

    pub fn paste_before_cursor(&mut self, text: &str) -> bool {
        self.paste_at(self.cursor_row, self.cursor_col_byte, text)
    }

    pub fn paste_after_cursor(&mut self, text: &str) -> bool {
        let row = self.cursor_row;
        let line_len = self.current_line().len();
        let insert_at = if self.cursor_col_byte >= line_len {
            line_len
        } else {
            next_char_boundary(self.current_line(), self.cursor_col_byte)
        };
        self.paste_at(row, insert_at, text)
    }

    pub fn paste_block_before_cursor(&mut self, text: &str) -> bool {
        self.paste_block_at(self.cursor_row, self.cursor_col_byte, text)
    }

    pub fn paste_block_after_cursor(&mut self, text: &str) -> bool {
        let row = self.cursor_row;
        let line_len = self.current_line().len();
        let insert_at = if self.cursor_col_byte >= line_len {
            line_len
        } else {
            next_char_boundary(self.current_line(), self.cursor_col_byte)
        };
        self.paste_block_at(row, insert_at, text)
    }

    fn yank_blockwise(&self, start: CursorPos, end: CursorPos) -> (String, RegisterKind) {
        if self.lines.is_empty() {
            return (String::new(), RegisterKind::Blockwise);
        }

        let (row_a, row_b) = if start.row <= end.row {
            (start.row, end.row)
        } else {
            (end.row, start.row)
        };
        let (col_a, col_b) = if start.col_byte <= end.col_byte {
            (start.col_byte, end.col_byte)
        } else {
            (end.col_byte, start.col_byte)
        };

        let row_a = row_a.min(self.lines.len().saturating_sub(1));
        let row_b = row_b.min(self.lines.len().saturating_sub(1));
        if row_a > row_b {
            return (String::new(), RegisterKind::Blockwise);
        }

        let mut out = String::new();
        for row in row_a..=row_b {
            if row > row_a {
                out.push('\n');
            }
            let line = &self.lines[row];
            let start = clamp_to_char_boundary(line, col_a.min(line.len()));
            let end = clamp_to_char_boundary(line, col_b.min(line.len()));
            if start < end {
                out.push_str(&line[start..end]);
            }
        }
        (out, RegisterKind::Blockwise)
    }

    fn paste_block_at(&mut self, row: usize, col_byte: usize, text: &str) -> bool {
        self.desired_col_char = None;
        let row = row.min(self.lines.len().saturating_sub(1));
        let col = clamp_to_char_boundary(&self.lines[row], col_byte);

        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let parts: Vec<&str> = normalized.split('\n').collect();
        if parts.is_empty() {
            return false;
        }

        while self.lines.len() < row + parts.len() {
            self.lines.push(String::new());
        }

        let mut changed = false;
        for (i, part) in parts.iter().enumerate() {
            let r = row + i;
            let line = &mut self.lines[r];
            if col > line.len() {
                line.push_str(&" ".repeat(col - line.len()));
            }
            let col_r = clamp_to_char_boundary(line, col);
            line.insert_str(col_r, part);
            changed = true;
        }

        self.cursor_row = row;
        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[self.cursor_row], col);
        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
            .chars()
            .count();
        if changed {
            self.bump_revision();
        }
        changed
    }

    fn yank_to_word_start(&self, is_word: fn(char) -> bool) -> String {
        let start_row = self.cursor_row;
        let start_col_byte = clamp_to_char_boundary(&self.lines[start_row], self.cursor_col_byte);

        let mut tmp = self.clone();
        tmp.move_word_start(is_word);
        let (end_row, end_col_char) = tmp.cursor();
        let end_col_byte = byte_index_at_char(&tmp.lines[end_row], end_col_char);

        self.yank_range_bytes(start_row, start_col_byte, end_row, end_col_byte)
    }

    fn yank_to_word_end(&self, is_word: fn(char) -> bool) -> String {
        let start_row = self.cursor_row;
        let start_col_byte = clamp_to_char_boundary(&self.lines[start_row], self.cursor_col_byte);

        let mut tmp = self.clone();
        tmp.move_word_end(is_word);
        let (end_row, end_col_char) = tmp.cursor();
        let end_col_byte = byte_index_at_char(&tmp.lines[end_row], end_col_char + 1);

        self.yank_range_bytes(start_row, start_col_byte, end_row, end_col_byte)
    }

    fn yank_range_bytes(
        &self,
        start_row: usize,
        start_col_byte: usize,
        end_row: usize,
        end_col_byte: usize,
    ) -> String {
        if self.lines.is_empty() || start_row > end_row {
            return String::new();
        }

        let start_row = start_row.min(self.lines.len().saturating_sub(1));
        let end_row = end_row.min(self.lines.len().saturating_sub(1));

        if start_row == end_row {
            let line = &self.lines[start_row];
            let start = clamp_to_char_boundary(line, start_col_byte);
            let end = clamp_to_char_boundary(line, end_col_byte);
            if start >= end {
                return String::new();
            }
            return line[start..end].to_string();
        }

        let mut out = String::new();
        let start_line = &self.lines[start_row];
        let start = clamp_to_char_boundary(start_line, start_col_byte);
        out.push_str(&start_line[start..]);
        out.push('\n');

        for row in (start_row + 1)..end_row {
            out.push_str(&self.lines[row]);
            out.push('\n');
        }

        let end_line = &self.lines[end_row];
        let end = clamp_to_char_boundary(end_line, end_col_byte);
        out.push_str(&end_line[..end]);
        out
    }

    fn paste_at(&mut self, row: usize, col_byte: usize, text: &str) -> bool {
        self.desired_col_char = None;
        let row = row.min(self.lines.len().saturating_sub(1));
        let col = clamp_to_char_boundary(&self.lines[row], col_byte);

        if !text.contains('\n') {
            let line = &mut self.lines[row];
            line.insert_str(col, text);
            self.cursor_row = row;
            self.cursor_col_byte =
                clamp_to_char_boundary(&self.lines[self.cursor_row], col + text.len());
            self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
                .chars()
                .count();
            self.bump_revision();
            return true;
        }

        let parts: Vec<&str> = text.split('\n').collect();
        if parts.is_empty() {
            return false;
        }

        let original = self.lines[row].clone();
        let prefix = original[..col].to_string();
        let suffix = original[col..].to_string();

        let mut new_lines: Vec<String> = Vec::new();
        new_lines.push(format!("{}{}", prefix, parts[0]));
        for part in parts.iter().skip(1).take(parts.len().saturating_sub(2)) {
            new_lines.push((*part).to_string());
        }
        if parts.len() >= 2 {
            let last = parts[parts.len() - 1];
            new_lines.push(format!("{}{}", last, suffix));
        }

        self.lines.remove(row);
        for (i, line) in new_lines.iter().enumerate() {
            self.lines.insert(row + i, line.clone());
        }

        self.cursor_row = row + new_lines.len().saturating_sub(1);
        self.cursor_col_byte = self.lines[self.cursor_row]
            .len()
            .saturating_sub(suffix.len());
        self.cursor_col_byte =
            clamp_to_char_boundary(&self.lines[self.cursor_row], self.cursor_col_byte);
        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
            .chars()
            .count();
        self.bump_revision();
        true
    }
}
