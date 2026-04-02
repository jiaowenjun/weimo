use crate::tui::ratatui_vi::register::RegisterKind;
use crate::tui::ratatui_vi::selection::Selection;
use crate::tui::ratatui_vi::util::utf8::{clamp_to_char_boundary, next_char_boundary};

use super::{TextBuffer, normalize_charwise_range};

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
        }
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
