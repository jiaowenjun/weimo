use crate::tui::ratatui_vi::core::TextBuffer;
use crate::tui::ratatui_vi::motion::{FindDir, Motion, WordKind};
use crate::tui::ratatui_vi::util::utf8::{
    byte_index_at_char, char_at, clamp_to_char_boundary, next_char_boundary, prev_char_boundary,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorPos {
    pub row: usize,
    pub col_byte: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    Charwise { start: CursorPos, end: CursorPos },
    Linewise { start_row: usize, end_row: usize },
    Blockwise { start: CursorPos, end: CursorPos },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Count {
    pub op: u16,
    pub motion: u16,
}

impl Count {
    pub fn op_or_1(self) -> u16 {
        self.op.max(1)
    }

    pub fn motion_or_1(self) -> u16 {
        self.motion.max(1)
    }
}

#[derive(Debug, Clone, Copy)]
struct SimCursor {
    row: usize,
    col_byte: usize,
    desired_col_char: Option<usize>,
}

impl SimCursor {
    fn from_buffer(buffer: &TextBuffer) -> Self {
        let (row, col_byte) = buffer.cursor_pos_bytes();
        Self {
            row,
            col_byte,
            desired_col_char: buffer.desired_col_char,
        }
    }

    fn cursor_pos_bytes(self, buffer: &TextBuffer) -> (usize, usize) {
        if buffer.lines.is_empty() {
            return (0, 0);
        }
        let row = self.row.min(buffer.lines.len().saturating_sub(1));
        let line = &buffer.lines[row];
        let col_byte = clamp_to_char_boundary(line, self.col_byte);
        (row, col_byte)
    }

    fn cursor_pos_chars(self, buffer: &TextBuffer) -> (usize, usize) {
        let (row, col_byte) = self.cursor_pos_bytes(buffer);
        if buffer.lines.is_empty() {
            return (0, 0);
        }
        let line = &buffer.lines[row];
        let col_char = line[..col_byte].chars().count();
        (row, col_char)
    }

    fn set_cursor_end(&mut self, buffer: &TextBuffer) {
        if buffer.lines.is_empty() {
            self.row = 0;
            self.col_byte = 0;
            self.desired_col_char = None;
            return;
        }
        self.row = buffer.lines.len().saturating_sub(1);
        let line = &buffer.lines[self.row];
        self.col_byte = clamp_to_char_boundary(line, line.len());
        self.desired_col_char = None;
    }

    fn set_cursor(&mut self, buffer: &TextBuffer, row: usize, col_char: usize) {
        if buffer.lines.is_empty() {
            self.row = 0;
            self.col_byte = 0;
            self.desired_col_char = None;
            return;
        }
        self.row = row.min(buffer.lines.len().saturating_sub(1));
        let line = &buffer.lines[self.row];
        self.col_byte = clamp_to_char_boundary(line, byte_index_at_char(line, col_char));
        self.desired_col_char = None;
    }
}

pub fn compute_selection(
    buffer: &TextBuffer,
    motion: Motion,
    motion_count: u16,
) -> Option<Selection> {
    let motion_count = motion_count.max(1);
    let (start_row, start_col_byte) = buffer.cursor_pos_bytes();

    let flags = motion.flags();
    if flags.linewise {
        let mut cur = SimCursor::from_buffer(buffer);
        for _ in 0..motion_count {
            apply_motion_once(buffer, &mut cur, motion)?;
        }
        let (end_row, _) = cur.cursor_pos_bytes(buffer);
        let (a, b) = if start_row <= end_row {
            (start_row, end_row)
        } else {
            (end_row, start_row)
        };
        return Some(Selection::Linewise {
            start_row: a,
            end_row: b,
        });
    }

    let mut cur = SimCursor::from_buffer(buffer);
    for _ in 0..motion_count {
        apply_motion_once(buffer, &mut cur, motion)?;
    }
    let (end_row, mut end_col_byte) = cur.cursor_pos_bytes(buffer);
    if flags.inclusive && (end_row, end_col_byte) >= (start_row, start_col_byte) {
        if buffer.lines.is_empty() {
            end_col_byte = 0;
        } else {
            let row = end_row.min(buffer.lines.len().saturating_sub(1));
            let line = &buffer.lines[row];
            end_col_byte = if end_col_byte >= line.len() {
                line.len()
            } else {
                next_char_boundary(line, end_col_byte)
            };
        }
    }

    Some(Selection::Charwise {
        start: CursorPos {
            row: start_row,
            col_byte: start_col_byte,
        },
        end: CursorPos {
            row: end_row,
            col_byte: end_col_byte,
        },
    })
}

fn apply_motion_once(buffer: &TextBuffer, cursor: &mut SimCursor, motion: Motion) -> Option<()> {
    match motion {
        Motion::WordStart(WordKind::Small) => {
            move_word_start(buffer, cursor, |c| c.is_alphanumeric() || c == '_')
        }
        Motion::WordStart(WordKind::Big) => move_word_start(buffer, cursor, |c| !c.is_whitespace()),
        Motion::WordEnd(WordKind::Small) => {
            move_word_end(buffer, cursor, |c| c.is_alphanumeric() || c == '_')
        }
        Motion::WordEnd(WordKind::Big) => move_word_end(buffer, cursor, |c| !c.is_whitespace()),
        Motion::WordBack(WordKind::Small) => {
            move_word_back(buffer, cursor, |c| c.is_alphanumeric() || c == '_')
        }
        Motion::WordBack(WordKind::Big) => move_word_back(buffer, cursor, |c| !c.is_whitespace()),
        Motion::CharLeft => move_left_in_line(buffer, cursor),
        Motion::CharRight => move_right_in_line(buffer, cursor),
        Motion::LineUp => move_up(buffer, cursor),
        Motion::LineDown => move_down(buffer, cursor),
        Motion::LineStart => move_home(cursor),
        Motion::LineEnd => move_end(buffer, cursor),
        Motion::FirstNonWhitespace => move_first_non_whitespace(buffer, cursor),
        Motion::ParagraphBackward => {
            if !move_paragraph_backward(buffer, cursor) {
                return None;
            }
        }
        Motion::ParagraphForward => {
            if !move_paragraph_forward(buffer, cursor) {
                return None;
            }
        }
        Motion::FirstLine => move_to_first_line_keep_col(buffer, cursor),
        Motion::LastLine => move_to_last_line_keep_col(buffer, cursor),
        Motion::GotoLine(line) => move_to_line_keep_col(buffer, cursor, line),
        Motion::CharFind { dir, target, till } => {
            let forward = matches!(dir, FindDir::Forward);
            if !char_find_once(buffer, cursor, forward, target, till) {
                return None;
            }
        }
        Motion::MatchPair => {
            if !move_match_pair(buffer, cursor) {
                return None;
            }
        }
    }
    Some(())
}

fn move_left_in_line(buffer: &TextBuffer, cursor: &mut SimCursor) {
    cursor.desired_col_char = None;
    let (row, col_byte) = cursor.cursor_pos_bytes(buffer);
    if buffer.lines.is_empty() || col_byte == 0 {
        return;
    }
    let line = &buffer.lines[row];
    cursor.row = row;
    cursor.col_byte = prev_char_boundary(line, col_byte);
}

fn move_right_in_line(buffer: &TextBuffer, cursor: &mut SimCursor) {
    cursor.desired_col_char = None;
    if buffer.lines.is_empty() {
        return;
    }
    let (row, col_byte) = cursor.cursor_pos_bytes(buffer);
    let line = &buffer.lines[row];
    if col_byte >= line.len() {
        cursor.row = row;
        cursor.col_byte = line.len();
        return;
    }
    cursor.row = row;
    cursor.col_byte = next_char_boundary(line, col_byte);
}

fn move_home(cursor: &mut SimCursor) {
    cursor.desired_col_char = None;
    cursor.col_byte = 0;
}

fn move_end(buffer: &TextBuffer, cursor: &mut SimCursor) {
    cursor.desired_col_char = None;
    if buffer.lines.is_empty() {
        cursor.row = 0;
        cursor.col_byte = 0;
        return;
    }
    let row = cursor.row.min(buffer.lines.len().saturating_sub(1));
    let line = &buffer.lines[row];
    cursor.row = row;
    cursor.col_byte = clamp_to_char_boundary(line, line.len());
}

fn move_first_non_whitespace(buffer: &TextBuffer, cursor: &mut SimCursor) {
    cursor.desired_col_char = None;
    if buffer.lines.is_empty() {
        cursor.row = 0;
        cursor.col_byte = 0;
        return;
    }
    let row = cursor.row.min(buffer.lines.len().saturating_sub(1));
    let line = &buffer.lines[row];
    let mut target = 0usize;
    for (idx, c) in line.char_indices() {
        if !c.is_whitespace() {
            target = idx;
            break;
        }
    }
    cursor.row = row;
    cursor.col_byte = clamp_to_char_boundary(line, target);
}

fn move_up(buffer: &TextBuffer, cursor: &mut SimCursor) {
    if buffer.lines.is_empty() {
        cursor.row = 0;
        cursor.col_byte = 0;
        return;
    }
    let desired = if let Some(desired) = cursor.desired_col_char {
        desired
    } else {
        let (_, col_char) = cursor.cursor_pos_chars(buffer);
        cursor.desired_col_char = Some(col_char);
        col_char
    };
    let row = cursor.row.min(buffer.lines.len().saturating_sub(1));
    if row == 0 {
        cursor.row = 0;
        cursor.col_byte = byte_index_at_char(&buffer.lines[0], desired);
        return;
    }
    cursor.row = row - 1;
    cursor.col_byte = byte_index_at_char(&buffer.lines[cursor.row], desired);
}

fn move_down(buffer: &TextBuffer, cursor: &mut SimCursor) {
    if buffer.lines.is_empty() {
        cursor.row = 0;
        cursor.col_byte = 0;
        return;
    }
    let desired = if let Some(desired) = cursor.desired_col_char {
        desired
    } else {
        let (_, col_char) = cursor.cursor_pos_chars(buffer);
        cursor.desired_col_char = Some(col_char);
        col_char
    };
    let row = cursor.row.min(buffer.lines.len().saturating_sub(1));
    if row + 1 >= buffer.lines.len() {
        cursor.row = row;
        cursor.col_byte = byte_index_at_char(&buffer.lines[row], desired);
        return;
    }
    cursor.row = row + 1;
    cursor.col_byte = byte_index_at_char(&buffer.lines[cursor.row], desired);
}

fn move_to_first_line_keep_col(buffer: &TextBuffer, cursor: &mut SimCursor) {
    if buffer.lines.is_empty() {
        cursor.row = 0;
        cursor.col_byte = 0;
        cursor.desired_col_char = None;
        return;
    }
    let desired = cursor.cursor_pos_chars(buffer).1;
    cursor.row = 0;
    cursor.col_byte = clamp_to_char_boundary(
        &buffer.lines[0],
        byte_index_at_char(&buffer.lines[0], desired),
    );
    cursor.desired_col_char = Some(desired);
}

fn move_to_last_line_keep_col(buffer: &TextBuffer, cursor: &mut SimCursor) {
    if buffer.lines.is_empty() {
        cursor.row = 0;
        cursor.col_byte = 0;
        cursor.desired_col_char = None;
        return;
    }
    let desired = cursor.cursor_pos_chars(buffer).1;
    cursor.row = buffer.lines.len().saturating_sub(1);
    let line = &buffer.lines[cursor.row];
    cursor.col_byte = clamp_to_char_boundary(line, byte_index_at_char(line, desired));
    cursor.desired_col_char = Some(desired);
}

fn move_to_line_keep_col(buffer: &TextBuffer, cursor: &mut SimCursor, row: usize) {
    if buffer.lines.is_empty() {
        cursor.row = 0;
        cursor.col_byte = 0;
        cursor.desired_col_char = None;
        return;
    }
    let desired = cursor.cursor_pos_chars(buffer).1;
    cursor.row = row.min(buffer.lines.len().saturating_sub(1));
    let line = &buffer.lines[cursor.row];
    cursor.col_byte = clamp_to_char_boundary(line, byte_index_at_char(line, desired));
    cursor.desired_col_char = Some(desired);
}

fn char_find_once(
    buffer: &TextBuffer,
    cursor: &mut SimCursor,
    forward: bool,
    target: char,
    till: bool,
) -> bool {
    cursor.desired_col_char = None;
    if buffer.lines.is_empty() {
        return false;
    }
    let (row, col_char) = cursor.cursor_pos_chars(buffer);
    if row >= buffer.lines.len() {
        return false;
    }
    let chars: Vec<char> = buffer.lines[row].chars().collect();
    if chars.is_empty() {
        return false;
    }

    if forward {
        let start = (col_char + 1).min(chars.len());
        for (i, ch) in chars.iter().enumerate().skip(start) {
            if *ch == target {
                let dest = if till { i.saturating_sub(1) } else { i };
                cursor.set_cursor(buffer, row, dest);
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
                cursor.set_cursor(buffer, row, dest);
                return true;
            }
        }
        false
    }
}

fn paragraph_start_row(buffer: &TextBuffer, row: usize) -> usize {
    if buffer.lines.is_empty() {
        return 0;
    }
    let mut row = row.min(buffer.lines.len().saturating_sub(1));
    while row > 0 && buffer.lines[row].trim().is_empty() {
        row = row.saturating_sub(1);
    }
    while row > 0 && !buffer.lines[row.saturating_sub(1)].trim().is_empty() {
        row = row.saturating_sub(1);
    }
    row
}

fn move_paragraph_forward(buffer: &TextBuffer, cursor: &mut SimCursor) -> bool {
    cursor.desired_col_char = None;
    if buffer.lines.is_empty() {
        return false;
    }
    let start_row = cursor.row.min(buffer.lines.len().saturating_sub(1));
    let mut row = start_row.saturating_add(1);
    if row >= buffer.lines.len() {
        return false;
    }

    while row < buffer.lines.len() && !buffer.lines[row].trim().is_empty() {
        row += 1;
    }
    while row < buffer.lines.len() && buffer.lines[row].trim().is_empty() {
        row += 1;
    }
    if row >= buffer.lines.len() {
        return false;
    }

    cursor.row = row;
    cursor.col_byte = 0;
    move_first_non_whitespace(buffer, cursor);
    true
}

fn move_paragraph_backward(buffer: &TextBuffer, cursor: &mut SimCursor) -> bool {
    cursor.desired_col_char = None;
    if buffer.lines.is_empty() {
        return false;
    }
    let start_row = cursor.row.min(buffer.lines.len().saturating_sub(1));
    let current_start = paragraph_start_row(buffer, start_row);
    if current_start == 0 {
        return false;
    }

    let mut row = current_start.saturating_sub(1);
    while row > 0 && buffer.lines[row].trim().is_empty() {
        row = row.saturating_sub(1);
    }
    let target_start = paragraph_start_row(buffer, row);
    if target_start == current_start {
        return false;
    }

    cursor.row = target_start;
    cursor.col_byte = 0;
    move_first_non_whitespace(buffer, cursor);
    true
}

fn move_word_start(buffer: &TextBuffer, cursor: &mut SimCursor, is_word: fn(char) -> bool) {
    cursor.desired_col_char = None;
    let (mut row, mut col) = cursor.cursor_pos_chars(buffer);
    loop {
        if row >= buffer.lines.len() {
            cursor.set_cursor_end(buffer);
            return;
        }
        let chars: Vec<char> = buffer.lines[row].chars().collect();
        if col >= chars.len() {
            if row + 1 >= buffer.lines.len() {
                cursor.set_cursor_end(buffer);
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
            cursor.set_cursor(buffer, row, col);
            return;
        }
        row += 1;
        col = 0;
    }
}

fn move_word_end(buffer: &TextBuffer, cursor: &mut SimCursor, is_word: fn(char) -> bool) {
    cursor.desired_col_char = None;
    let (mut row, mut col) = cursor.cursor_pos_chars(buffer);
    loop {
        if row >= buffer.lines.len() {
            cursor.set_cursor_end(buffer);
            return;
        }
        let chars: Vec<char> = buffer.lines[row].chars().collect();
        if col >= chars.len() {
            if row + 1 >= buffer.lines.len() {
                cursor.set_cursor_end(buffer);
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
                } else if row + 1 < buffer.lines.len() {
                    row += 1;
                    col = 0;
                    continue;
                } else {
                    cursor.set_cursor(buffer, row, col);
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
        cursor.set_cursor(buffer, row, end);
        return;
    }
}

fn prev_char_start(
    buffer: &TextBuffer,
    mut row: usize,
    mut col_byte: usize,
) -> Option<(usize, usize)> {
    loop {
        if row >= buffer.lines.len() {
            return None;
        }

        let line = &buffer.lines[row];
        if col_byte > 0 {
            return Some((row, prev_char_boundary(line, col_byte)));
        }
        if row == 0 {
            return None;
        }

        row = row.saturating_sub(1);
        let prev_line = &buffer.lines[row];
        col_byte = clamp_to_char_boundary(prev_line, prev_line.len());
        if col_byte == 0 {
            continue;
        }
        return Some((row, prev_char_boundary(prev_line, col_byte)));
    }
}

fn char_at_byte(buffer: &TextBuffer, row: usize, col_byte: usize) -> Option<char> {
    let line = buffer.lines.get(row)?;
    char_at(line, col_byte)
}

fn move_word_back(buffer: &TextBuffer, cursor: &mut SimCursor, is_word: fn(char) -> bool) {
    cursor.desired_col_char = None;
    let Some((mut row, mut col_byte)) = prev_char_start(buffer, cursor.row, cursor.col_byte) else {
        return;
    };

    loop {
        let Some(c) = char_at_byte(buffer, row, col_byte) else {
            cursor.row = 0;
            cursor.col_byte = 0;
            return;
        };
        if is_word(c) {
            break;
        }
        let Some((r, b)) = prev_char_start(buffer, row, col_byte) else {
            cursor.row = 0;
            cursor.col_byte = 0;
            return;
        };
        row = r;
        col_byte = b;
    }

    loop {
        let Some((prev_row, prev_col_byte)) = prev_char_start(buffer, row, col_byte) else {
            break;
        };
        let Some(c) = char_at_byte(buffer, prev_row, prev_col_byte) else {
            break;
        };
        if !is_word(c) {
            break;
        }
        row = prev_row;
        col_byte = prev_col_byte;
    }

    cursor.row = row;
    cursor.col_byte = clamp_to_char_boundary(&buffer.lines[cursor.row], col_byte);
}

fn move_match_pair(buffer: &TextBuffer, cursor: &mut SimCursor) -> bool {
    cursor.desired_col_char = None;
    if buffer.lines.is_empty() {
        return false;
    }
    let (row, col_byte) = cursor.cursor_pos_bytes(buffer);
    let Some(ch) = char_at_byte(buffer, row, col_byte) else {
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
        let mut b = next_char_boundary(&buffer.lines[r], col_byte);
        if b >= buffer.lines[r].len() {
            r = r.saturating_add(1);
            b = 0;
        }
        while r < buffer.lines.len() {
            let line = &buffer.lines[r];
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
                    cursor.row = r;
                    cursor.col_byte = clamp_to_char_boundary(&buffer.lines[r], b);
                    return true;
                }
            }
            b = next_char_boundary(line, b);
        }
        false
    } else {
        let mut depth: i32 = 1;
        let mut pos = prev_char_start(buffer, row, col_byte);
        while let Some((r, b)) = pos {
            let Some(c) = char_at_byte(buffer, r, b) else {
                return false;
            };
            if c == close {
                depth += 1;
            } else if c == open {
                depth -= 1;
                if depth == 0 {
                    cursor.row = r;
                    cursor.col_byte = clamp_to_char_boundary(&buffer.lines[r], b);
                    return true;
                }
            }
            pos = prev_char_start(buffer, r, b);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_find_forward_is_inclusive_in_selection() {
        let mut b = TextBuffer::from_text("axc");
        b.set_cursor(0, 0);
        let sel = compute_selection(
            &b,
            Motion::CharFind {
                dir: FindDir::Forward,
                target: 'c',
                till: false,
            },
            1,
        )
        .unwrap();
        assert_eq!(
            sel,
            Selection::Charwise {
                start: CursorPos {
                    row: 0,
                    col_byte: 0
                },
                end: CursorPos {
                    row: 0,
                    col_byte: 3
                },
            }
        );
    }

    #[test]
    fn char_find_backward_is_not_forward_inclusive_in_selection() {
        let mut b = TextBuffer::from_text("axc");
        b.set_cursor(0, 2);
        let sel = compute_selection(
            &b,
            Motion::CharFind {
                dir: FindDir::Backward,
                target: 'a',
                till: false,
            },
            1,
        )
        .unwrap();
        assert_eq!(
            sel,
            Selection::Charwise {
                start: CursorPos {
                    row: 0,
                    col_byte: 2
                },
                end: CursorPos {
                    row: 0,
                    col_byte: 0
                },
            }
        );
    }

    #[test]
    fn char_find_returns_none_when_target_missing() {
        let mut b = TextBuffer::from_text("abc");
        b.set_cursor(0, 0);
        let sel = compute_selection(
            &b,
            Motion::CharFind {
                dir: FindDir::Forward,
                target: 'x',
                till: false,
            },
            1,
        );
        assert_eq!(sel, None);
    }

    #[test]
    fn paragraph_forward_returns_none_when_no_next_paragraph() {
        let mut b = TextBuffer::from_text("a");
        b.set_cursor(0, 0);
        let sel = compute_selection(&b, Motion::ParagraphForward, 1);
        assert_eq!(sel, None);
    }

    #[test]
    fn match_pair_returns_none_when_not_on_pair_character() {
        let mut b = TextBuffer::from_text("abc");
        b.set_cursor(0, 0);
        let sel = compute_selection(&b, Motion::MatchPair, 1);
        assert_eq!(sel, None);
    }
}
