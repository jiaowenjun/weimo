mod completion;
mod footer;
mod markdown;

#[cfg(test)]
mod tests;

use ratatui::{
    layout::Rect,
    prelude::Frame,
    style::{Modifier, Style},
};

use crate::config::{KeymapConfig, UiConfig};
use crate::tui::ratatui_vi::{Textarea, TextareaCache, ViMode};
use crate::ui::vm::EditorVm;

use self::completion::draw_tag_completion_popup;
pub(crate) use self::footer::status_bar_left_text;
use self::markdown::MarkdownHighlightedView;

use super::chrome;

pub(crate) fn draw(
    f: &mut Frame<'_>,
    vm: EditorVm<'_>,
    overlay_active: bool,
    area: Rect,
    textarea_cache: &mut TextareaCache,
    _ui: &UiConfig,
    _keymap: &KeymapConfig,
) {
    let focused = !overlay_active;
    let cursor_style = if vm.vim.mode() == ViMode::Insert {
        Style::default()
    } else {
        Style::default().add_modifier(Modifier::REVERSED)
    };
    let view = MarkdownHighlightedView {
        vim: vm.vim,
        markdown_highlighter: vm.markdown_highlighter,
    };
    let block = chrome::rounded_block(chrome::title("笔记", focused), focused);
    let textarea = Textarea::new(&view)
        .style(Style::default())
        .line_number_style(chrome::muted_style())
        .line_numbers(true)
        .cursor_style(cursor_style)
        .cursor_visible(vm.cursor_visible)
        .block(block);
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
