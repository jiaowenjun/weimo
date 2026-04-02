mod cursor;
mod edit;
mod text_buffer;
mod yank_paste;

pub use text_buffer::{EditInput, TextBuffer};

pub(super) fn is_word_char_small(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub(super) fn is_word_char_big(c: char) -> bool {
    !c.is_whitespace()
}

pub(super) fn normalize_charwise_range(
    start: crate::tui::ratatui_vi::selection::CursorPos,
    end: crate::tui::ratatui_vi::selection::CursorPos,
) -> ((usize, usize), (usize, usize)) {
    let a = (start.row, start.col_byte);
    let b = (end.row, end.col_byte);
    if a <= b { (a, b) } else { (b, a) }
}

#[cfg(test)]
mod tests {
    use crate::tui::ratatui_vi::util::utf8::{clamp_to_char_boundary, prev_char_boundary};

    use super::*;

    #[test]
    fn from_text_normalizes_crlf_and_sets_cursor_to_end() {
        let e = TextBuffer::from_text("a\r\nb");
        assert_eq!(e.text(), "a\nb");
        assert_eq!(e.lines(), vec!["a".to_string(), "b".to_string()].as_slice());
        assert_eq!(e.cursor(), (1, 1));
    }

    #[test]
    fn insert_newline_splits_line_at_cursor() {
        let mut e = TextBuffer::from_text("hello");
        e.cursor_row = 0;
        e.cursor_col_byte = 2;
        e.cursor_col_byte = clamp_to_char_boundary(e.current_line(), e.cursor_col_byte);
        e.sync_cursor_col_char();
        e.apply(EditInput::Enter);
        assert_eq!(e.text(), "he\nllo");
        assert_eq!(e.cursor(), (1, 0));
    }

    #[test]
    fn insert_char_clamps_cursor_to_utf8_boundary() {
        let mut e = TextBuffer::from_text("你");
        e.cursor_row = 0;
        e.cursor_col_byte = 1;
        e.sync_cursor_col_char();
        e.apply(EditInput::InsertChar('a'));
        assert_eq!(e.text(), "a你");
        assert_eq!(e.cursor(), (0, 1));
    }

    #[test]
    fn insert_newline_clamps_cursor_to_utf8_boundary() {
        let mut e = TextBuffer::from_text("a你b");
        e.cursor_row = 0;
        e.cursor_col_byte = 2;
        e.sync_cursor_col_char();
        e.apply(EditInput::Enter);
        assert_eq!(e.text(), "a\n你b");
        assert_eq!(e.cursor(), (1, 0));
    }

    #[test]
    fn e_moves_to_next_word_end_when_already_at_word_end() {
        let mut e = TextBuffer::from_text("hi there you");
        e.set_cursor(0, 7);
        e.move_word_end_small();
        assert_eq!(e.cursor(), (0, 11));
    }

    #[test]
    fn backspace_merges_with_previous_line_at_line_start() {
        let mut e = TextBuffer::from_text("a\nb");
        e.cursor_row = 1;
        e.cursor_col_byte = 0;
        e.sync_cursor_col_char();
        e.apply(EditInput::Backspace);
        assert_eq!(e.text(), "ab");
        assert_eq!(e.cursor(), (0, 1));
    }

    #[test]
    fn delete_merges_with_next_line_at_line_end() {
        let mut e = TextBuffer::from_text("a\nb");
        e.cursor_row = 0;
        e.cursor_col_byte = e.lines[0].len();
        e.sync_cursor_col_char();
        e.apply(EditInput::Delete);
        assert_eq!(e.text(), "ab");
        assert_eq!(e.cursor(), (0, 1));
    }

    #[test]
    fn backspace_deletes_single_unicode_scalar_value() {
        let mut e = TextBuffer::from_text("a你b");
        e.cursor_row = 0;
        e.cursor_col_byte = prev_char_boundary(&e.lines[0], e.lines[0].len());
        e.sync_cursor_col_char();
        e.apply(EditInput::Backspace);
        assert_eq!(e.text(), "ab");
    }

    #[test]
    fn delete_deletes_single_unicode_scalar_value() {
        let mut e = TextBuffer::from_text("a你b");
        e.cursor_row = 0;
        e.cursor_col_byte = 1;
        e.sync_cursor_col_char();
        e.apply(EditInput::Delete);
        assert_eq!(e.text(), "ab");
    }

    #[test]
    fn b_moves_to_previous_word_start_small() {
        let mut e = TextBuffer::from_text("aa bb cc");
        e.move_word_back_small();
        assert_eq!(e.cursor(), (0, 6));
        e.move_word_back_small();
        assert_eq!(e.cursor(), (0, 3));
        e.move_word_back_small();
        assert_eq!(e.cursor(), (0, 0));
    }

    #[test]
    fn b_from_word_start_moves_to_previous_word() {
        let mut e = TextBuffer::from_text("aa bb");
        e.set_cursor(0, 3);
        e.move_word_back_small();
        assert_eq!(e.cursor(), (0, 0));
    }

    #[test]
    fn b_skips_punctuation_as_non_word_for_small_word() {
        let mut e = TextBuffer::from_text("aa,bb  cc");
        e.move_word_back_small();
        assert_eq!(e.cursor(), (0, 7));
        e.move_word_back_small();
        assert_eq!(e.cursor(), (0, 3));
    }

    #[test]
    fn b_crosses_lines() {
        let mut e = TextBuffer::from_text("aa bb\ncc dd");
        e.set_cursor(1, 0);
        e.move_word_back_small();
        assert_eq!(e.cursor(), (0, 3));
    }

    #[test]
    fn capital_b_treats_non_whitespace_as_word() {
        let mut e = TextBuffer::from_text("aa,bb  cc");
        e.move_word_back_big();
        assert_eq!(e.cursor(), (0, 7));
        e.move_word_back_big();
        assert_eq!(e.cursor(), (0, 0));
    }

    #[test]
    fn paragraph_forward_skips_to_next_paragraph_start() {
        let mut e = TextBuffer::from_text("aa\nbb\n\ncc\n\n\ndd");
        e.set_cursor(0, 1);
        assert!(e.move_paragraph_forward());
        assert_eq!(e.cursor(), (3, 0));
        assert!(e.move_paragraph_forward());
        assert_eq!(e.cursor(), (6, 0));
        assert!(!e.move_paragraph_forward());
        assert_eq!(e.cursor(), (6, 0));
    }

    #[test]
    fn paragraph_backward_skips_to_previous_paragraph_start() {
        let mut e = TextBuffer::from_text("aa\nbb\n\ncc\n\n\ndd");
        e.set_cursor(6, 0);
        assert!(e.move_paragraph_backward());
        assert_eq!(e.cursor(), (3, 0));
        assert!(e.move_paragraph_backward());
        assert_eq!(e.cursor(), (0, 0));
        assert!(!e.move_paragraph_backward());
        assert_eq!(e.cursor(), (0, 0));
    }

    #[test]
    fn match_pair_moves_between_matching_parens() {
        let mut e = TextBuffer::from_text("(a)");
        e.set_cursor(0, 0);
        assert!(e.move_match_pair());
        assert_eq!(e.cursor(), (0, 2));
        assert!(e.move_match_pair());
        assert_eq!(e.cursor(), (0, 0));
    }

    #[test]
    fn match_pair_supports_nesting_and_crosses_lines() {
        let mut e = TextBuffer::from_text("((a))");
        e.set_cursor(0, 0);
        assert!(e.move_match_pair());
        assert_eq!(e.cursor(), (0, 4));

        let mut e = TextBuffer::from_text("(\n)");
        e.set_cursor(0, 0);
        assert!(e.move_match_pair());
        assert_eq!(e.cursor(), (1, 0));
    }

    #[test]
    fn match_pair_fails_when_not_on_bracket() {
        let mut e = TextBuffer::from_text("abc");
        e.set_cursor(0, 1);
        assert!(!e.move_match_pair());
        assert_eq!(e.cursor(), (0, 1));
    }
}
