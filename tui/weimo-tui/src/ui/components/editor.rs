use std::cell::RefCell;

use ratatui::{
    layout::Rect,
    prelude::Frame,
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState},
};
use unicode_width::UnicodeWidthStr;

use crate::app::MarkdownHighlighter;
use crate::config::{KeymapConfig, UiConfig};
use crate::ui::vm::{EditorTagCompletionVm, EditorVm};
use ratatui_vi::{TextView, Textarea, TextareaCache, ViMode};

struct MarkdownHighlightedView<'a> {
    vim: &'a ratatui_vi::ViEditor,
    markdown_highlighter: &'a RefCell<MarkdownHighlighter>,
}

impl TextView for MarkdownHighlightedView<'_> {
    fn lines(&self) -> &[String] {
        ratatui_vi::TextView::lines(self.vim)
    }

    fn cursor(&self) -> (usize, usize) {
        ratatui_vi::TextView::cursor(self.vim)
    }

    fn selection(&self) -> Option<ratatui_vi::Selection> {
        ratatui_vi::TextView::selection(self.vim)
    }

    fn content_revision(&self) -> u64 {
        ratatui_vi::TextView::content_revision(self.vim)
    }

    fn search_pattern(&self) -> Option<&str> {
        ratatui_vi::TextView::search_pattern(self.vim)
    }

    fn highlight_query(&self) -> Option<ratatui_vi::HighlightQuery<'_>> {
        ratatui_vi::TextView::highlight_query(self.vim)
    }

    fn find_target(&self) -> Option<char> {
        ratatui_vi::TextView::find_target(self.vim)
    }

    fn syntax_spans(&self, out: &mut Vec<ratatui_vi::StyledSpan>, line_idx: usize) {
        let rev = self.vim.buffer().revision();
        let expected_lines = self.vim.buffer().lines().len();
        let mut highlighter = self.markdown_highlighter.borrow_mut();
        highlighter.update_with(rev, expected_lines, || self.vim.buffer().text());
        highlighter.append_line_spans(out, line_idx);
    }
}

pub(crate) fn draw(
    f: &mut Frame<'_>,
    vm: EditorVm<'_>,
    overlay_active: bool,
    area: Rect,
    textarea_cache: &mut TextareaCache,
    _ui: &UiConfig,
    _keymap: &KeymapConfig,
) {
    let cursor_style = if vm.vim.mode() == ViMode::Insert {
        Style::default()
    } else {
        Style::default().add_modifier(Modifier::REVERSED)
    };
    let view = MarkdownHighlightedView {
        vim: vm.vim,
        markdown_highlighter: vm.markdown_highlighter,
    };
    let textarea = Textarea::new(&view)
        .style(Style::default())
        .line_number_style(Style::default().fg(Color::DarkGray))
        .line_numbers(true)
        .cursor_style(cursor_style)
        .cursor_visible(vm.cursor_visible)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" 内容（最后一行可写 #tag，自动补全） "),
        );
    let cursor_pos = if !overlay_active && vm.vim.mode() == ViMode::Insert {
        textarea.cursor_position_with_cache(area, textarea_cache)
    } else {
        None
    };
    f.render_stateful_widget(textarea, area, textarea_cache);
    if let (Some(completion), Some((x, y))) = (vm.tag_completion.as_ref(), cursor_pos) {
        draw_tag_completion_popup(f, area, completion, (x, y));
    }
    if vm.cursor_visible
        && let Some((x, y)) = cursor_pos
    {
        f.set_cursor_position((x, y));
    }
}

fn draw_tag_completion_popup(
    f: &mut Frame<'_>,
    bounds: Rect,
    completion: &EditorTagCompletionVm,
    cursor_pos: (u16, u16),
) {
    let title = " 标签补全 Enter/Tab/Shift-Tab ";
    let max_visible = 6usize;
    let total = completion.session.suggestions.len();
    if total == 0 {
        return;
    }

    let selected = completion.selected.min(total.saturating_sub(1));
    let (start, end) = visible_window(total, selected, max_visible);
    let visible = &completion.session.suggestions[start..end];
    let visible_selected = selected.saturating_sub(start);
    let item_labels: Vec<String> = visible.iter().map(completion_item_label).collect();
    let content_width = item_labels
        .iter()
        .map(|label| UnicodeWidthStr::width(label.as_str()))
        .max()
        .unwrap_or(0)
        .max(UnicodeWidthStr::width(title));
    let width = (content_width as u16)
        .saturating_add(2)
        .min(bounds.width.max(1));
    let height = (visible.len() as u16)
        .saturating_add(2)
        .min(bounds.height.max(1));
    let popup = popup_area(bounds, cursor_pos, width.max(1), height.max(1));

    let items: Vec<ListItem> = item_labels.into_iter().map(ListItem::new).collect();
    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(title),
        )
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(Color::Blue),
        )
        .highlight_symbol(">");
    let mut state = ListState::default().with_selected(Some(visible_selected));
    f.render_widget(Clear, popup);
    f.render_stateful_widget(list, popup, &mut state);
}

fn visible_window(total: usize, selected: usize, max_visible: usize) -> (usize, usize) {
    if total <= max_visible {
        return (0, total);
    }

    let half = max_visible / 2;
    let mut start = selected.saturating_sub(half);
    if start.saturating_add(max_visible) > total {
        start = total.saturating_sub(max_visible);
    }
    (start, start.saturating_add(max_visible))
}

fn completion_item_label(item: &crate::domain::tag_completion::TagCompletionSuggestion) -> String {
    let suffix = if item.has_children { "/" } else { "" };
    format!("{}{}", item.label, suffix)
}

fn popup_area(bounds: Rect, cursor_pos: (u16, u16), width: u16, height: u16) -> Rect {
    let width = width.min(bounds.width.max(1));
    let height = height.min(bounds.height.max(1));
    let right = bounds.x.saturating_add(bounds.width);
    let bottom = bounds.y.saturating_add(bounds.height);

    let x = if cursor_pos.0.saturating_add(1).saturating_add(width) <= right {
        cursor_pos.0.saturating_add(1)
    } else {
        right.saturating_sub(width)
    }
    .max(bounds.x);

    let below_y = cursor_pos.1.saturating_add(1);
    let y = if below_y.saturating_add(height) <= bottom {
        below_y
    } else {
        cursor_pos
            .1
            .saturating_add(1)
            .saturating_sub(height)
            .max(bounds.y)
    };

    Rect::new(x, y, width, height)
}

#[cfg(test)]
mod tests {
    use ratatui::layout::Rect;

    use super::{popup_area, visible_window};

    #[test]
    fn popup_prefers_below_cursor_when_space_is_available() {
        let area = popup_area(Rect::new(0, 0, 40, 20), (10, 5), 12, 5);
        assert_eq!(area, Rect::new(11, 6, 12, 5));
    }

    #[test]
    fn popup_flips_above_when_near_bottom() {
        let area = popup_area(Rect::new(0, 0, 40, 10), (10, 8), 12, 5);
        assert_eq!(area, Rect::new(11, 4, 12, 5));
    }

    #[test]
    fn visible_window_keeps_selected_item_in_view() {
        assert_eq!(visible_window(3, 1, 6), (0, 3));
        assert_eq!(visible_window(10, 0, 6), (0, 6));
        assert_eq!(visible_window(10, 5, 6), (2, 8));
        assert_eq!(visible_window(10, 9, 6), (4, 10));
    }
}
