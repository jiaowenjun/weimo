use crate::tui::ratatui_vi::core::TextBuffer;
use crate::tui::ratatui_vi::selection::{CursorPos, Selection};
use crate::tui::ratatui_vi::util::utf8::{
    char_at, clamp_to_char_boundary, next_char_boundary, prev_char_boundary,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextObject {
    InnerWord,
    AroundWord,
}

pub fn compute_text_object_selection(
    buffer: &TextBuffer,
    object: TextObject,
    count: u16,
) -> Option<Selection> {
    let (row, col_byte) = buffer.cursor_pos_bytes();
    let line = buffer.lines().get(row)?.as_str();
    let count = count.max(1) as usize;

    let (mut word_start, mut word_end) = word_bounds_at_byte(line, col_byte)?;
    for _ in 1..count {
        let next_from = next_word_start(line, word_end)?;
        let (s, e) = word_bounds_at_byte(line, next_from)?;
        word_start = word_start.min(s);
        word_end = e;
    }

    match object {
        TextObject::InnerWord => Some(Selection::Charwise {
            start: CursorPos {
                row,
                col_byte: word_start,
            },
            end: CursorPos {
                row,
                col_byte: word_end,
            },
        }),
        TextObject::AroundWord => {
            let (start, end) = expand_around_word(line, word_start, word_end);
            Some(Selection::Charwise {
                start: CursorPos {
                    row,
                    col_byte: start,
                },
                end: CursorPos { row, col_byte: end },
            })
        }
    }
}

fn is_word_char_small(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word_bounds_at_byte(line: &str, col_byte: usize) -> Option<(usize, usize)> {
    let col_byte = col_byte.min(line.len());
    if line.is_empty() {
        return None;
    }

    let mut probe = col_byte;
    if probe >= line.len() {
        probe = prev_char_boundary(line, line.len());
    } else if !line.is_char_boundary(probe) {
        probe = clamp_to_char_boundary(line, probe);
    }

    let ch = char_at(line, probe)?;
    if !is_word_char_small(ch) {
        return None;
    }

    let mut start = probe;
    while start > 0 {
        let prev = prev_char_boundary(line, start);
        if let Some(c) = char_at(line, prev)
            && is_word_char_small(c)
        {
            start = prev;
            continue;
        }
        break;
    }

    let mut end = next_char_boundary(line, probe);
    while end < line.len() {
        if let Some(c) = char_at(line, end)
            && is_word_char_small(c)
        {
            end = next_char_boundary(line, end);
            continue;
        }
        break;
    }
    Some((start, end))
}

fn next_word_start(line: &str, mut from: usize) -> Option<usize> {
    from = from.min(line.len());
    while from < line.len() {
        if let Some(c) = char_at(line, from)
            && is_word_char_small(c)
        {
            return Some(from);
        }
        from = next_char_boundary(line, from);
    }
    None
}

fn expand_around_word(line: &str, word_start: usize, word_end: usize) -> (usize, usize) {
    let mut end = word_end;
    while end < line.len() {
        if let Some(c) = char_at(line, end)
            && c.is_whitespace()
        {
            end = next_char_boundary(line, end);
            continue;
        }
        break;
    }
    if end > word_end {
        return (word_start, end);
    }

    let mut start = word_start;
    while start > 0 {
        let prev = prev_char_boundary(line, start);
        if let Some(c) = char_at(line, prev)
            && c.is_whitespace()
        {
            start = prev;
            continue;
        }
        break;
    }
    (start, word_end)
}
