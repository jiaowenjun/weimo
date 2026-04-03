use crate::tui::ratatui_vi::core::TextBuffer;
use crate::tui::ratatui_vi::util::utf8::{clamp_to_char_boundary, next_char_boundary};

use super::state::{SearchDir, SearchState};

pub fn search_next(
    buffer: &mut TextBuffer,
    state: &SearchState,
    reverse: bool,
    count: u16,
) -> bool {
    let dir = match (state.dir, reverse) {
        (SearchDir::Forward, false) => SearchDir::Forward,
        (SearchDir::Forward, true) => SearchDir::Backward,
        (SearchDir::Backward, false) => SearchDir::Backward,
        (SearchDir::Backward, true) => SearchDir::Forward,
    };
    search(buffer, &state.pattern, dir, count)
}

pub fn search(buffer: &mut TextBuffer, pattern: &str, dir: SearchDir, count: u16) -> bool {
    if pattern.is_empty() {
        return false;
    }
    let reps = count.max(1);
    for _ in 0..reps {
        let saved = buffer.cursor_pos_bytes();
        if !search_once(buffer, pattern, dir) {
            buffer.set_cursor_pos_bytes(saved);
            return false;
        }
    }
    true
}

fn search_once(buffer: &mut TextBuffer, pattern: &str, dir: SearchDir) -> bool {
    let (row, col_byte) = buffer.cursor_pos_bytes();
    let lines = buffer.lines();
    if lines.is_empty() {
        return false;
    }

    match dir {
        SearchDir::Forward => {
            let found = search_forward(lines, row, col_byte, pattern)
                .or_else(|| search_forward_wrap(lines, pattern));
            if let Some((r, b)) = found {
                buffer.set_cursor_bytes(r, b);
                return true;
            }
        }
        SearchDir::Backward => {
            let found = search_backward(lines, row, col_byte, pattern)
                .or_else(|| search_backward_wrap(lines, pattern));
            if let Some((r, b)) = found {
                buffer.set_cursor_bytes(r, b);
                return true;
            }
        }
    }
    false
}

fn search_forward_wrap(lines: &[String], pat: &str) -> Option<(usize, usize)> {
    for (r, line) in lines.iter().enumerate() {
        if let Some(b) = line.find(pat) {
            return Some((r, b));
        }
    }
    None
}

fn search_backward_wrap(lines: &[String], pat: &str) -> Option<(usize, usize)> {
    for r in (0..lines.len()).rev() {
        if let Some(b) = lines[r].rfind(pat) {
            return Some((r, b));
        }
    }
    None
}

fn search_forward(
    lines: &[String],
    row: usize,
    col_byte: usize,
    pat: &str,
) -> Option<(usize, usize)> {
    let row = row.min(lines.len().saturating_sub(1));
    let line = &lines[row];
    let start = next_char_boundary(line, col_byte).min(line.len());
    if let Some(b) = line[start..].find(pat).map(|i| start + i) {
        return Some((row, b));
    }
    for (r, line) in lines.iter().enumerate().skip(row + 1) {
        if let Some(b) = line.find(pat) {
            return Some((r, b));
        }
    }
    None
}

fn search_backward(
    lines: &[String],
    row: usize,
    col_byte: usize,
    pat: &str,
) -> Option<(usize, usize)> {
    let row = row.min(lines.len().saturating_sub(1));
    let line = &lines[row];
    let end = clamp_to_char_boundary(line, col_byte);
    if let Some(b) = line[..end].rfind(pat) {
        return Some((row, b));
    }
    for r in (0..row).rev() {
        if let Some(b) = lines[r].rfind(pat) {
            return Some((r, b));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_wraps_to_start() {
        let mut b = TextBuffer::from_text("foo\nbar\nfoo");
        b.set_cursor(2, 3);
        assert!(search(&mut b, "foo", SearchDir::Forward, 1));
        assert_eq!(b.cursor(), (0, 0));
    }

    #[test]
    fn backward_wraps_to_end() {
        let mut b = TextBuffer::from_text("foo\nbar\nfoo");
        b.set_cursor(0, 0);
        assert!(search(&mut b, "foo", SearchDir::Backward, 1));
        assert_eq!(b.cursor(), (2, 0));
    }

    #[test]
    fn no_match_restores_cursor() {
        let mut b = TextBuffer::from_text("abc\ndef");
        b.set_cursor(0, 1);
        let saved = b.cursor();
        assert!(!search(&mut b, "zzz", SearchDir::Forward, 1));
        assert_eq!(b.cursor(), saved);
    }

    #[test]
    fn forward_wrap_can_match_at_first_byte() {
        let mut b = TextBuffer::from_text("foo");
        b.set_cursor(0, 3);
        assert!(search(&mut b, "foo", SearchDir::Forward, 1));
        assert_eq!(b.cursor(), (0, 0));
    }
}
