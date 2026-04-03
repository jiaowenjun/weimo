use std::cell::RefCell;

use crate::app::MarkdownHighlighter;
use crate::tui::ratatui_vi::{StyledSpan, TextView};

pub(super) struct MarkdownHighlightedView<'a> {
    pub vim: &'a crate::tui::ratatui_vi::ViEditor,
    pub markdown_highlighter: &'a RefCell<MarkdownHighlighter>,
}

impl TextView for MarkdownHighlightedView<'_> {
    fn lines(&self) -> &[String] {
        crate::tui::ratatui_vi::TextView::lines(self.vim)
    }

    fn cursor(&self) -> (usize, usize) {
        crate::tui::ratatui_vi::TextView::cursor(self.vim)
    }

    fn selection(&self) -> Option<crate::tui::ratatui_vi::Selection> {
        crate::tui::ratatui_vi::TextView::selection(self.vim)
    }

    fn content_revision(&self) -> u64 {
        crate::tui::ratatui_vi::TextView::content_revision(self.vim)
    }

    fn search_pattern(&self) -> Option<&str> {
        crate::tui::ratatui_vi::TextView::search_pattern(self.vim)
    }

    fn highlight_query(&self) -> Option<crate::tui::ratatui_vi::HighlightQuery<'_>> {
        crate::tui::ratatui_vi::TextView::highlight_query(self.vim)
    }

    fn find_target(&self) -> Option<char> {
        crate::tui::ratatui_vi::TextView::find_target(self.vim)
    }

    fn syntax_spans(&self, out: &mut Vec<StyledSpan>, line_idx: usize) {
        let rev = self.vim.buffer().revision();
        let expected_lines = self.vim.buffer().lines().len();
        let mut highlighter = self.markdown_highlighter.borrow_mut();
        highlighter.update_with(rev, expected_lines, || self.vim.buffer().text());
        highlighter.append_line_spans(out, line_idx);
    }
}
