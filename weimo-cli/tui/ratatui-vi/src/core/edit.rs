use crate::tui::ratatui_vi::selection::{CursorPos, Selection};
use crate::tui::ratatui_vi::util::utf8::{
    byte_index_at_char, clamp_to_char_boundary, next_char_boundary, prev_char_boundary,
};

use super::{
    EditInput, TextBuffer, is_word_char_big, is_word_char_small, normalize_charwise_range,
};

impl TextBuffer {
    pub fn insert_line_below(&mut self) -> bool {
        self.desired_col_char = None;
        let idx = (self.cursor_row + 1).min(self.lines.len());
        self.lines.insert(idx, String::new());
        self.cursor_row = idx;
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
        self.bump_revision();
        true
    }

    pub fn insert_line_above(&mut self) -> bool {
        self.desired_col_char = None;
        let idx = self.cursor_row.min(self.lines.len());
        self.lines.insert(idx, String::new());
        self.cursor_row = idx;
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
        self.bump_revision();
        true
    }

    pub fn delete_current_line(&mut self) -> bool {
        self.desired_col_char = None;
        if self.lines.len() == 1 {
            if self.lines[0].is_empty() {
                self.cursor_row = 0;
                self.cursor_col_byte = 0;
                self.cursor_col_char = 0;
                return false;
            }
            self.lines[0].clear();
            self.cursor_row = 0;
            self.cursor_col_byte = 0;
            self.cursor_col_char = 0;
            self.bump_revision();
            return true;
        }

        self.lines.remove(self.cursor_row);
        if self.cursor_row >= self.lines.len() {
            self.cursor_row = self.lines.len().saturating_sub(1);
        }
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
        self.bump_revision();
        true
    }

    pub fn clear_current_line_keep_line(&mut self) -> bool {
        self.desired_col_char = None;
        let line = self.current_line_mut();
        if line.is_empty() {
            self.cursor_col_byte = 0;
            self.cursor_col_char = 0;
            return false;
        }
        line.clear();
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
        self.bump_revision();
        true
    }

    pub fn join_line_with_next(&mut self) -> bool {
        self.desired_col_char = None;
        if self.cursor_row + 1 >= self.lines.len() {
            return false;
        }

        let row = self.cursor_row;
        let saved_col = self.cursor_col_byte;

        let next = self.lines.remove(row + 1);
        let next = next.trim_start().to_string();

        let needs_space = {
            let line = &self.lines[row];
            let ends_with_whitespace = line
                .chars()
                .last()
                .map(|c| c.is_whitespace())
                .unwrap_or(false);
            !line.is_empty() && !ends_with_whitespace && !next.is_empty()
        };

        if needs_space {
            self.lines[row].push(' ');
        }
        self.lines[row].push_str(&next);

        self.cursor_row = row;
        self.cursor_col_byte = saved_col.min(self.lines[row].len());
        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[row], self.cursor_col_byte);
        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
            .chars()
            .count();
        self.bump_revision();
        true
    }

    pub fn delete_to_word_start_small(&mut self) -> bool {
        let changed = self.delete_to_word_start(is_word_char_small);
        if changed {
            self.bump_revision();
        }
        changed
    }

    pub fn delete_to_word_start_big(&mut self) -> bool {
        let changed = self.delete_to_word_start(is_word_char_big);
        if changed {
            self.bump_revision();
        }
        changed
    }

    pub fn delete_to_word_end_small(&mut self) -> bool {
        let changed = self.delete_to_word_end(is_word_char_small);
        if changed {
            self.bump_revision();
        }
        changed
    }

    pub fn delete_to_word_end_big(&mut self) -> bool {
        let changed = self.delete_to_word_end(is_word_char_big);
        if changed {
            self.bump_revision();
        }
        changed
    }

    pub fn delete_to_line_end(&mut self) -> bool {
        self.desired_col_char = None;
        let row = self.cursor_row;
        let start_col_byte = clamp_to_char_boundary(&self.lines[row], self.cursor_col_byte);
        let end_col_byte = self.lines[row].len();
        let changed = self.delete_range_bytes(row, start_col_byte, row, end_col_byte);
        if changed {
            self.bump_revision();
        }
        changed
    }

    pub fn delete_selection(&mut self, selection: Selection) -> bool {
        let changed = match selection {
            Selection::Charwise { start, end } => {
                let ((start_row, start_col_byte), (end_row, end_col_byte)) =
                    normalize_charwise_range(start, end);
                self.delete_range_bytes(start_row, start_col_byte, end_row, end_col_byte)
            }
            Selection::Linewise { start_row, end_row } => {
                self.delete_line_range(start_row, end_row)
            }
            Selection::Blockwise { start, end } => self.delete_blockwise(start, end),
        };
        if changed {
            self.bump_revision();
        }
        changed
    }

    pub fn apply(&mut self, input: EditInput) -> bool {
        let changed = match input {
            EditInput::InsertChar(c) => {
                self.insert_char(c);
                true
            }
            EditInput::Enter => {
                self.insert_newline();
                true
            }
            EditInput::Backspace => self.backspace(),
            EditInput::Delete => self.delete(),
            EditInput::Left => {
                self.move_left();
                false
            }
            EditInput::Right => {
                self.move_right();
                false
            }
            EditInput::Up => {
                self.move_up();
                false
            }
            EditInput::Down => {
                self.move_down();
                false
            }
            EditInput::Home => {
                self.move_home();
                false
            }
            EditInput::End => {
                self.move_end();
                false
            }
            EditInput::Tab => {
                self.insert_char('\t');
                true
            }
        };
        if changed {
            self.bump_revision();
        }
        changed
    }

    pub fn delete_char_under_cursor_in_line(&mut self) -> bool {
        self.desired_col_char = None;
        let line_len = self.current_line().len();
        if self.cursor_col_byte >= line_len {
            return false;
        }
        let cursor_col_byte = self.cursor_col_byte;
        let end = next_char_boundary(self.current_line(), cursor_col_byte);
        let line = self.current_line_mut();
        line.replace_range(cursor_col_byte..end, "");
        self.bump_revision();
        true
    }

    pub fn replace_char_under_cursor_in_line(&mut self, c: char) -> bool {
        self.desired_col_char = None;
        let line_len = self.current_line().len();
        if self.cursor_col_byte >= line_len {
            return false;
        }

        let start = self.cursor_col_byte;
        let end = next_char_boundary(self.current_line(), start);
        let line = self.current_line_mut();
        line.replace_range(start..end, &c.to_string());
        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[self.cursor_row], start);
        self.bump_revision();
        true
    }

    fn delete_to_word_start(&mut self, is_word: fn(char) -> bool) -> bool {
        self.desired_col_char = None;
        let start_row = self.cursor_row;
        let start_col_byte = clamp_to_char_boundary(&self.lines[start_row], self.cursor_col_byte);

        let mut tmp = self.clone();
        tmp.move_word_start(is_word);
        let (end_row, end_col_char) = tmp.cursor();
        let end_col_byte = byte_index_at_char(&tmp.lines[end_row], end_col_char);

        self.delete_range_bytes(start_row, start_col_byte, end_row, end_col_byte)
    }

    fn delete_to_word_end(&mut self, is_word: fn(char) -> bool) -> bool {
        self.desired_col_char = None;
        let start_row = self.cursor_row;
        let start_col_byte = clamp_to_char_boundary(&self.lines[start_row], self.cursor_col_byte);

        let mut tmp = self.clone();
        tmp.move_word_end(is_word);
        let (end_row, end_col_char) = tmp.cursor();
        let end_col_byte = byte_index_at_char(&tmp.lines[end_row], end_col_char + 1);

        self.delete_range_bytes(start_row, start_col_byte, end_row, end_col_byte)
    }

    fn delete_range_bytes(
        &mut self,
        start_row: usize,
        start_col_byte: usize,
        end_row: usize,
        end_col_byte: usize,
    ) -> bool {
        self.desired_col_char = None;
        if self.lines.is_empty() {
            self.lines.push(String::new());
            self.cursor_row = 0;
            self.cursor_col_byte = 0;
            return false;
        }

        if start_row > end_row {
            return false;
        }

        if start_row == end_row && start_col_byte >= end_col_byte {
            return false;
        }

        if start_row == end_row {
            let row = start_row.min(self.lines.len().saturating_sub(1));
            let line = &mut self.lines[row];
            let start = clamp_to_char_boundary(line, start_col_byte);
            let end = clamp_to_char_boundary(line, end_col_byte);
            if start >= end {
                return false;
            }
            line.replace_range(start..end, "");
            self.cursor_row = row;
            self.cursor_col_byte = start;
            return true;
        }

        let start_row = start_row.min(self.lines.len().saturating_sub(1));
        let end_row = end_row.min(self.lines.len().saturating_sub(1));
        if start_row >= end_row {
            return false;
        }

        let start_line = self.lines[start_row].clone();
        let start = clamp_to_char_boundary(&start_line, start_col_byte);
        let prefix = start_line[..start].to_string();

        let end_line = self.lines[end_row].clone();
        let end = clamp_to_char_boundary(&end_line, end_col_byte);
        let suffix = end_line[end..].to_string();

        self.lines[start_row] = format!("{}{}", prefix, suffix);
        for _ in start_row + 1..=end_row {
            if start_row + 1 < self.lines.len() {
                self.lines.remove(start_row + 1);
            }
        }

        if self.lines.is_empty() {
            self.lines.push(String::new());
        }

        self.cursor_row = start_row.min(self.lines.len().saturating_sub(1));
        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[self.cursor_row], start);
        true
    }

    fn delete_line_range(&mut self, start_row: usize, end_row: usize) -> bool {
        self.desired_col_char = None;
        if self.lines.is_empty() || start_row > end_row {
            if self.lines.is_empty() {
                self.lines.push(String::new());
                self.cursor_row = 0;
                self.cursor_col_byte = 0;
            }
            return false;
        }

        let start_row = start_row.min(self.lines.len().saturating_sub(1));
        let end_row = end_row.min(self.lines.len().saturating_sub(1));
        if start_row > end_row {
            return false;
        }

        if start_row == 0 && end_row + 1 >= self.lines.len() {
            if self.lines.len() == 1 && self.lines[0].is_empty() {
                self.cursor_row = 0;
                self.cursor_col_byte = 0;
                return false;
            }
            self.lines.clear();
            self.lines.push(String::new());
            self.cursor_row = 0;
            self.cursor_col_byte = 0;
            return true;
        }

        for _ in start_row..=end_row {
            if start_row < self.lines.len() {
                self.lines.remove(start_row);
            }
        }

        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.cursor_row = start_row.min(self.lines.len().saturating_sub(1));
        self.cursor_col_byte = 0;
        true
    }

    fn delete_blockwise(&mut self, start: CursorPos, end: CursorPos) -> bool {
        self.desired_col_char = None;
        if self.lines.is_empty() {
            self.lines.push(String::new());
            self.cursor_row = 0;
            self.cursor_col_byte = 0;
            return false;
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
            return false;
        }

        let mut changed = false;
        for row in row_a..=row_b {
            let line = &mut self.lines[row];
            let start = clamp_to_char_boundary(line, col_a.min(line.len()));
            let end = clamp_to_char_boundary(line, col_b.min(line.len()));
            if start < end {
                line.replace_range(start..end, "");
                changed = true;
            }
        }

        self.cursor_row = row_a;
        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[self.cursor_row], col_a);
        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
            .chars()
            .count();
        changed
    }

    fn insert_char(&mut self, c: char) {
        self.desired_col_char = None;
        let idx = clamp_to_char_boundary(self.current_line(), self.cursor_col_byte);
        self.cursor_col_byte = idx;
        let line = self.current_line_mut();
        line.insert(idx, c);
        self.cursor_col_byte = idx + c.len_utf8();
        self.cursor_col_char = self.cursor_col_char.saturating_add(1);
    }

    fn insert_newline(&mut self) {
        self.desired_col_char = None;
        let idx = clamp_to_char_boundary(self.current_line(), self.cursor_col_byte);
        self.cursor_col_byte = idx;
        let line = self.current_line_mut();
        let right = line[idx..].to_string();
        line.truncate(idx);
        self.cursor_row += 1;
        self.lines.insert(self.cursor_row, right);
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
    }

    fn backspace(&mut self) -> bool {
        self.desired_col_char = None;
        if self.cursor_col_byte == 0 {
            if self.cursor_row == 0 {
                return false;
            }
            let cur = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            let prev_len = self.lines[self.cursor_row].len();
            self.lines[self.cursor_row].push_str(&cur);
            self.cursor_col_byte = prev_len;
            self.cursor_col_byte =
                clamp_to_char_boundary(&self.lines[self.cursor_row], self.cursor_col_byte);
            self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
                .chars()
                .count();
            return true;
        }

        let cursor_col_byte = self.cursor_col_byte;
        let start = prev_char_boundary(self.current_line(), cursor_col_byte);
        let line = self.current_line_mut();
        line.replace_range(start..cursor_col_byte, "");
        self.cursor_col_byte = start;
        self.cursor_col_char = self.cursor_col_char.saturating_sub(1);
        true
    }

    fn delete(&mut self) -> bool {
        self.desired_col_char = None;
        let line_len = self.current_line().len();
        if self.cursor_col_byte == line_len {
            if self.cursor_row + 1 >= self.lines.len() {
                return false;
            }
            let next = self.lines.remove(self.cursor_row + 1);
            self.current_line_mut().push_str(&next);
            self.cursor_col_byte =
                clamp_to_char_boundary(&self.lines[self.cursor_row], self.cursor_col_byte);
            self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
                .chars()
                .count();
            return true;
        }

        let cursor_col_byte = self.cursor_col_byte;
        let end = next_char_boundary(self.current_line(), cursor_col_byte);
        let line = self.current_line_mut();
        line.replace_range(cursor_col_byte..end, "");
        true
    }
}
