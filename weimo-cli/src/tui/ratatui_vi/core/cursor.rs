use crate::tui::ratatui_vi::util::utf8::{
    byte_index_at_char, char_at, clamp_to_char_boundary, next_char_boundary, prev_char_boundary,
};

use super::{TextBuffer, is_word_char_big, is_word_char_small};

impl TextBuffer {
    pub fn move_to_first_line_keep_col(&mut self) {
        let desired = self.cursor().1;
        self.cursor_row = 0;
        self.cursor_col_byte = byte_index_at_char(self.current_line(), desired);
        self.cursor_col_byte = clamp_to_char_boundary(self.current_line(), self.cursor_col_byte);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
        self.desired_col_char = Some(desired);
    }

    pub fn move_to_last_line_keep_col(&mut self) {
        let desired = self.cursor().1;
        self.cursor_row = self.lines.len().saturating_sub(1);
        self.cursor_col_byte = byte_index_at_char(self.current_line(), desired);
        self.cursor_col_byte = clamp_to_char_boundary(self.current_line(), self.cursor_col_byte);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
        self.desired_col_char = Some(desired);
    }

    pub fn move_to_line_keep_col(&mut self, row: usize) {
        let desired = self.cursor().1;
        self.cursor_row = row.min(self.lines.len().saturating_sub(1));
        self.cursor_col_byte = byte_index_at_char(self.current_line(), desired);
        self.cursor_col_byte = clamp_to_char_boundary(self.current_line(), self.cursor_col_byte);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
        self.desired_col_char = Some(desired);
    }

    pub fn move_word_start_small(&mut self) {
        self.move_word_start(is_word_char_small);
    }

    pub fn move_word_start_big(&mut self) {
        self.move_word_start(is_word_char_big);
    }

    pub fn move_word_end_small(&mut self) {
        self.move_word_end(is_word_char_small);
    }

    pub fn move_word_end_big(&mut self) {
        self.move_word_end(is_word_char_big);
    }

    pub fn move_word_back_small(&mut self) {
        self.move_word_back(is_word_char_small);
    }

    pub fn move_word_back_big(&mut self) {
        self.move_word_back(is_word_char_big);
    }

    pub fn find_char_forward(&mut self, target: char) -> bool {
        self.find_char_in_line(target, true, false)
    }

    pub fn till_char_forward(&mut self, target: char) -> bool {
        self.find_char_in_line(target, true, true)
    }

    pub fn find_char_backward(&mut self, target: char) -> bool {
        self.find_char_in_line(target, false, false)
    }

    pub fn till_char_backward(&mut self, target: char) -> bool {
        self.find_char_in_line(target, false, true)
    }

    pub fn char_find_once(&mut self, forward: bool, target: char, till: bool) -> bool {
        match (forward, till) {
            (true, false) => self.find_char_forward(target),
            (true, true) => self.till_char_forward(target),
            (false, false) => self.find_char_backward(target),
            (false, true) => self.till_char_backward(target),
        }
    }

    pub fn char_find_repeat(
        &mut self,
        forward: bool,
        target: char,
        till: bool,
        count: u16,
    ) -> bool {
        let reps = count.max(1);
        for _ in 0..reps {
            if !self.char_find_once(forward, target, till) {
                return false;
            }
        }
        true
    }

    pub fn move_left(&mut self) {
        self.desired_col_char = None;
        if self.cursor_col_byte == 0 {
            if self.cursor_row == 0 {
                return;
            }
            self.cursor_row -= 1;
            self.cursor_col_byte = self.lines[self.cursor_row].len();
            self.cursor_col_byte =
                clamp_to_char_boundary(&self.lines[self.cursor_row], self.cursor_col_byte);
            self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
                .chars()
                .count();
            return;
        }
        let line = self.current_line();
        self.cursor_col_byte = prev_char_boundary(line, self.cursor_col_byte);
        self.cursor_col_char = self.cursor_col_char.saturating_sub(1);
    }

    pub fn move_left_in_line(&mut self) {
        self.desired_col_char = None;
        if self.cursor_col_byte == 0 {
            return;
        }
        let line = self.current_line();
        self.cursor_col_byte = prev_char_boundary(line, self.cursor_col_byte);
        self.cursor_col_char = self.cursor_col_char.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        self.desired_col_char = None;
        let line_len = self.current_line().len();
        if self.cursor_col_byte == line_len {
            if self.cursor_row + 1 >= self.lines.len() {
                return;
            }
            self.cursor_row += 1;
            self.cursor_col_byte = 0;
            self.cursor_col_char = 0;
            return;
        }
        let line = self.current_line();
        self.cursor_col_byte = next_char_boundary(line, self.cursor_col_byte);
        self.cursor_col_char = self.cursor_col_char.saturating_add(1);
    }

    pub fn move_right_in_line(&mut self) {
        self.desired_col_char = None;
        let line_len = self.current_line().len();
        if self.cursor_col_byte == line_len {
            return;
        }
        let line = self.current_line();
        self.cursor_col_byte = next_char_boundary(line, self.cursor_col_byte);
        self.cursor_col_char = self.cursor_col_char.saturating_add(1);
    }

    pub fn move_home(&mut self) {
        self.desired_col_char = None;
        self.cursor_col_byte = 0;
        self.cursor_col_char = 0;
    }

    pub fn move_first_non_whitespace(&mut self) {
        self.desired_col_char = None;
        let mut target = 0;
        for (idx, c) in self.current_line().char_indices() {
            if !c.is_whitespace() {
                target = idx;
                break;
            }
        }
        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[self.cursor_row], target);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
    }

    pub fn move_paragraph_forward(&mut self) -> bool {
        self.desired_col_char = None;
        if self.lines.is_empty() {
            return false;
        }
        let start_row = self.cursor_row.min(self.lines.len().saturating_sub(1));
        let mut row = start_row.saturating_add(1);
        if row >= self.lines.len() {
            return false;
        }

        while row < self.lines.len() && !self.lines[row].trim().is_empty() {
            row += 1;
        }
        while row < self.lines.len() && self.lines[row].trim().is_empty() {
            row += 1;
        }
        if row >= self.lines.len() {
            return false;
        }

        self.cursor_row = row;
        self.cursor_col_byte = 0;
        self.move_first_non_whitespace();
        true
    }

    pub fn move_paragraph_backward(&mut self) -> bool {
        self.desired_col_char = None;
        if self.lines.is_empty() {
            return false;
        }
        let start_row = self.cursor_row.min(self.lines.len().saturating_sub(1));
        let current_start = self.paragraph_start_row(start_row);
        if current_start == 0 {
            return false;
        }

        let mut row = current_start.saturating_sub(1);
        while row > 0 && self.lines[row].trim().is_empty() {
            row = row.saturating_sub(1);
        }
        let target_start = self.paragraph_start_row(row);
        if target_start == current_start {
            return false;
        }

        self.cursor_row = target_start;
        self.cursor_col_byte = 0;
        self.move_first_non_whitespace();
        true
    }

    pub fn move_match_pair(&mut self) -> bool {
        self.desired_col_char = None;
        if self.lines.is_empty() {
            return false;
        }
        let (row, col_byte) = self.cursor_pos_bytes();
        let Some(ch) = self.char_at_byte(row, col_byte) else {
            return false;
        };

        let (open, close, forward) = match ch {
            '(' => ('(', ')', true),
            ')' => ('(', ')', false),
            '[' => ('[', ']', true),
            ']' => ('[', ']', false),
            '{' => ('{', '}', true),
            '}' => ('{', '}', false),
            _ => return false,
        };

        if forward {
            let mut depth: i32 = 1;
            let mut r = row;
            let mut b = next_char_boundary(&self.lines[r], col_byte);
            if b >= self.lines[r].len() {
                r = r.saturating_add(1);
                b = 0;
            }
            while r < self.lines.len() {
                let line = &self.lines[r];
                if b >= line.len() {
                    r += 1;
                    b = 0;
                    continue;
                }
                let c = line[b..].chars().next().unwrap_or('\0');
                if c == open {
                    depth += 1;
                } else if c == close {
                    depth -= 1;
                    if depth == 0 {
                        self.cursor_row = r;
                        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[r], b);
                        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
                            .chars()
                            .count();
                        return true;
                    }
                }
                b = next_char_boundary(line, b);
            }
            false
        } else {
            let mut depth: i32 = 1;
            let mut pos = self.prev_char_start(row, col_byte);
            while let Some((r, b)) = pos {
                let Some(c) = self.char_at_byte(r, b) else {
                    return false;
                };
                if c == close {
                    depth += 1;
                } else if c == open {
                    depth -= 1;
                    if depth == 0 {
                        self.cursor_row = r;
                        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[r], b);
                        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
                            .chars()
                            .count();
                        return true;
                    }
                }
                pos = self.prev_char_start(r, b);
            }
            false
        }
    }

    pub fn move_end(&mut self) {
        self.desired_col_char = None;
        self.cursor_col_byte = self.current_line().len();
        self.cursor_col_byte =
            clamp_to_char_boundary(&self.lines[self.cursor_row], self.cursor_col_byte);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
    }

    pub fn move_up(&mut self) {
        let desired = if let Some(desired) = self.desired_col_char {
            desired
        } else {
            let desired = self.cursor().1;
            self.desired_col_char = Some(desired);
            desired
        };
        if self.cursor_row == 0 {
            self.cursor_col_byte = byte_index_at_char(self.current_line(), desired);
            self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
            return;
        }
        self.cursor_row -= 1;
        self.cursor_col_byte = byte_index_at_char(self.current_line(), desired);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
    }

    pub fn move_down(&mut self) {
        let desired = if let Some(desired) = self.desired_col_char {
            desired
        } else {
            let desired = self.cursor().1;
            self.desired_col_char = Some(desired);
            desired
        };
        if self.cursor_row + 1 >= self.lines.len() {
            self.cursor_col_byte = byte_index_at_char(self.current_line(), desired);
            self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
            return;
        }
        self.cursor_row += 1;
        self.cursor_col_byte = byte_index_at_char(self.current_line(), desired);
        self.cursor_col_char = self.current_line()[..self.cursor_col_byte].chars().count();
    }

    fn find_char_in_line(&mut self, target: char, forward: bool, till: bool) -> bool {
        self.desired_col_char = None;
        let (row, col_char) = self.cursor();
        if row >= self.lines.len() {
            return false;
        }
        let chars: Vec<char> = self.lines[row].chars().collect();
        if chars.is_empty() {
            return false;
        }

        if forward {
            let start = (col_char + 1).min(chars.len());
            for (i, ch) in chars.iter().enumerate().skip(start) {
                if *ch == target {
                    let dest = if till { i.saturating_sub(1) } else { i };
                    self.set_cursor(row, dest);
                    return true;
                }
            }
            false
        } else {
            if col_char == 0 {
                return false;
            }
            for i in (0..col_char).rev() {
                if chars[i] == target {
                    let dest = if till { i + 1 } else { i };
                    self.set_cursor(row, dest);
                    return true;
                }
            }
            false
        }
    }

    fn paragraph_start_row(&self, row: usize) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let mut row = row.min(self.lines.len().saturating_sub(1));
        while row > 0 && self.lines[row].trim().is_empty() {
            row = row.saturating_sub(1);
        }
        while row > 0 && !self.lines[row.saturating_sub(1)].trim().is_empty() {
            row = row.saturating_sub(1);
        }
        row
    }

    pub(super) fn move_word_start(&mut self, is_word: fn(char) -> bool) {
        self.desired_col_char = None;
        let (mut row, mut col) = self.cursor();
        loop {
            if row >= self.lines.len() {
                self.set_cursor_end();
                return;
            }
            let chars: Vec<char> = self.lines[row].chars().collect();
            if col >= chars.len() {
                if row + 1 >= self.lines.len() {
                    self.set_cursor_end();
                    return;
                }
                row += 1;
                col = 0;
                continue;
            }

            if is_word(chars[col]) {
                while col < chars.len() && is_word(chars[col]) {
                    col += 1;
                }
            }
            while col < chars.len() && !is_word(chars[col]) {
                col += 1;
            }
            if col < chars.len() {
                self.set_cursor(row, col);
                return;
            }
            row += 1;
            col = 0;
        }
    }

    pub(super) fn move_word_end(&mut self, is_word: fn(char) -> bool) {
        self.desired_col_char = None;
        let (mut row, mut col) = self.cursor();
        loop {
            if row >= self.lines.len() {
                self.set_cursor_end();
                return;
            }
            let chars: Vec<char> = self.lines[row].chars().collect();
            if col >= chars.len() {
                if row + 1 >= self.lines.len() {
                    self.set_cursor_end();
                    return;
                }
                row += 1;
                col = 0;
                continue;
            }

            if is_word(chars[col]) {
                let at_end = col + 1 >= chars.len() || !is_word(chars[col + 1]);
                if at_end {
                    if col + 1 < chars.len() {
                        col += 1;
                    } else if row + 1 < self.lines.len() {
                        row += 1;
                        col = 0;
                        continue;
                    } else {
                        self.set_cursor(row, col);
                        return;
                    }
                }
            }

            if !is_word(chars[col]) {
                while col < chars.len() && !is_word(chars[col]) {
                    col += 1;
                }
                if col >= chars.len() {
                    row += 1;
                    col = 0;
                    continue;
                }
            }

            while col < chars.len() && is_word(chars[col]) {
                col += 1;
            }
            let end = col.saturating_sub(1);
            self.set_cursor(row, end);
            return;
        }
    }

    fn move_word_back(&mut self, is_word: fn(char) -> bool) {
        self.desired_col_char = None;

        let Some((mut row, mut col_byte)) =
            self.prev_char_start(self.cursor_row, self.cursor_col_byte)
        else {
            return;
        };

        loop {
            let Some(c) = self.char_at_byte(row, col_byte) else {
                self.cursor_row = 0;
                self.cursor_col_byte = 0;
                return;
            };
            if is_word(c) {
                break;
            }
            let Some((r, b)) = self.prev_char_start(row, col_byte) else {
                self.cursor_row = 0;
                self.cursor_col_byte = 0;
                return;
            };
            row = r;
            col_byte = b;
        }

        loop {
            let Some((prev_row, prev_col_byte)) = self.prev_char_start(row, col_byte) else {
                break;
            };
            let Some(c) = self.char_at_byte(prev_row, prev_col_byte) else {
                break;
            };
            if !is_word(c) {
                break;
            }
            row = prev_row;
            col_byte = prev_col_byte;
        }

        self.cursor_row = row;
        self.cursor_col_byte = clamp_to_char_boundary(&self.lines[self.cursor_row], col_byte);
        self.cursor_col_char = self.lines[self.cursor_row][..self.cursor_col_byte]
            .chars()
            .count();
    }

    fn prev_char_start(&self, mut row: usize, mut col_byte: usize) -> Option<(usize, usize)> {
        loop {
            if row >= self.lines.len() {
                return None;
            }

            let line = &self.lines[row];
            if col_byte > 0 {
                return Some((row, prev_char_boundary(line, col_byte)));
            }

            if row == 0 {
                return None;
            }

            row = row.saturating_sub(1);
            col_byte = clamp_to_char_boundary(&self.lines[row], self.lines[row].len());
            if col_byte == 0 {
                continue;
            }
            return Some((row, prev_char_boundary(&self.lines[row], col_byte)));
        }
    }

    fn char_at_byte(&self, row: usize, col_byte: usize) -> Option<char> {
        let line = self.lines.get(row)?;
        char_at(line, col_byte)
    }
}
