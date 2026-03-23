use std::cell::RefCell;

use ratatui::{
    layout::Rect,
    prelude::Frame,
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Borders},
};

use crate::app::{EditorViewMode, MarkdownHighlighter};
use crate::config::{KeymapConfig, UiConfig};
use crate::domain::memo;
use crate::ui::components::markdown_preview;
use crate::ui::vm::EditorVm;
use ratatui_vi::{TextView, Textarea, ViMode};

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

fn preview_title(keymap: &KeymapConfig) -> String {
    let toggle_preview = keymap.screen.editor.toggle_preview.display();
    let preview_exit = keymap.screen.editor.preview_exit.display();
    format!(" 预览（{toggle_preview}/{preview_exit} 返回编辑） ")
}

pub(crate) fn draw(
    f: &mut Frame<'_>,
    vm: EditorVm<'_>,
    overlay_active: bool,
    area: Rect,
    ui: &UiConfig,
    keymap: &KeymapConfig,
) {
    if vm.view_mode == EditorViewMode::Preview {
        let title = preview_title(keymap);
        let text = vm.vim.buffer().text();
        let info = memo::parse_content_with_tags(&text);
        let tags = info.tags.join(" ");
        let markdown = format!("{}\n\n---\n标签: {}", info.content, tags);
        markdown_preview::draw(
            f,
            area,
            markdown_preview::DrawArgs {
                title: &title,
                footer: None,
                border_style: Style::default(),
                markdown: Some(&markdown),
                empty_hint: "暂无内容",
                scroll: vm.preview_scroll,
                padding: ui.markdown_preview.padding,
            },
        );
        return;
    }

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
                .title(" 内容（最后一行可写 #tag） "),
        );
    let cursor_pos = if !overlay_active && vm.cursor_visible && vm.vim.mode() == ViMode::Insert {
        textarea.cursor_position(area)
    } else {
        None
    };
    f.render_widget(textarea, area);
    if let Some((x, y)) = cursor_pos {
        f.set_cursor_position((x, y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_title_follows_keymap() {
        let mut keymap = KeymapConfig::default();
        keymap.screen.editor.toggle_preview = "Alt+V".parse().unwrap();
        keymap.screen.editor.preview_exit = "Ctrl+W".parse().unwrap();
        let title = preview_title(&keymap);
        assert!(title.contains(&keymap.screen.editor.toggle_preview.display()));
        assert!(title.contains(&keymap.screen.editor.preview_exit.display()));
    }
}
