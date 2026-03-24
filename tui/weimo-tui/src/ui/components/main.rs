use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

use ratatui::widgets::ListState;
use ratatui_tree::TreeWidget;

use crate::app::Focus;
use crate::config::UiConfig;
use crate::model::Stats;
use crate::ui::vm::MainVm;

pub(crate) struct DrawCtx<'a> {
    pub area: Rect,
    pub ui: &'a UiConfig,
    pub suppress_focus_highlight: bool,
}

pub(crate) fn memo_list_visible_rows(area: Rect, ui: &UiConfig) -> u16 {
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(ui.main.sidebar_width),
            Constraint::Min(0),
        ])
        .split(area);
    let content = body[1];
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(ui.main.current_tag_panel_height),
            Constraint::Min(0),
        ])
        .split(content);
    chunks[1].height.saturating_sub(2)
}

pub(crate) fn draw(
    f: &mut Frame<'_>,
    vm: MainVm<'_>,
    tag_state: &mut TreeWidget<String, ()>,
    memos_state: &mut ListState,
    ctx: DrawCtx<'_>,
) {
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(ctx.ui.main.sidebar_width),
            Constraint::Min(0),
        ])
        .split(ctx.area);

    draw_sidebar(
        f,
        &vm,
        tag_state,
        body[0],
        ctx.ui,
        ctx.suppress_focus_highlight,
    );
    draw_content(
        f,
        &vm,
        memos_state,
        body[1],
        ctx.ui,
        ctx.suppress_focus_highlight,
    );
}

fn draw_sidebar(
    f: &mut Frame<'_>,
    vm: &MainVm<'_>,
    tag_state: &mut TreeWidget<String, ()>,
    area: Rect,
    ui: &UiConfig,
    suppress_focus_highlight: bool,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(ui.main.stats_panel_height),
            Constraint::Min(0),
        ])
        .split(area);

    let stats_block = Paragraph::new(Line::from(stats_text(vm.stats))).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 统计 "),
    );
    f.render_widget(stats_block, chunks[0]);

    let border_style = if !suppress_focus_highlight && vm.focus == Focus::Tags {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let tag_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .title(" 标签 ");
    let inner = tag_block.inner(chunks[1]);
    f.render_widget(tag_block, chunks[1]);

    let widget = tag_state.clone();
    f.render_stateful_widget(widget, inner, tag_state);
}

fn draw_content(
    f: &mut Frame<'_>,
    vm: &MainVm<'_>,
    memos_state: &mut ListState,
    area: Rect,
    ui: &UiConfig,
    suppress_focus_highlight: bool,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(ui.main.current_tag_panel_height),
            Constraint::Min(0),
        ])
        .split(area);

    let memo_items: Vec<ListItem> = vm
        .memos
        .iter()
        .map(|m| ListItem::new(format!("{}  {}", m.date, m.preview)))
        .collect();

    let memos_border_style = if !suppress_focus_highlight && vm.focus == Focus::Memos {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };

    let selected_tag = if vm.selected_tag.is_empty() {
        "(全部)"
    } else {
        vm.selected_tag
    };
    let current_tag_panel = Paragraph::new(Line::from(format!("标签: {}", selected_tag))).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default())
            .title(" 当前标签 "),
    );
    f.render_widget(current_tag_panel, chunks[0]);

    let memo_title = format!(
        " 笔记列表 ({}/{}) ",
        vm.memos_loaded.min(vm.memo_total),
        vm.memo_total
    );
    let memo_list = List::new(memo_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(memos_border_style)
                .title(memo_title),
        )
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(Color::Blue),
        );
    f.render_stateful_widget(memo_list, chunks[1], memos_state);
}

fn stats_text(stats: Option<&Stats>) -> String {
    match stats {
        Some(stats) => format!("笔记: {}  字数: {}", stats.note_count, stats.word_count),
        None => "(无统计数据)".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::stats_text;
    use crate::config::UiConfig;
    use crate::model::Stats;
    use ratatui::layout::Rect;

    #[test]
    fn stats_panel_only_shows_note_count_and_word_count_in_one_line() {
        let stats = Stats {
            note_count: 12,
            tag_count: 7,
            word_count: 3456,
            daily_note_count: Vec::new(),
        };

        let text = stats_text(Some(&stats));

        assert_eq!(text, "笔记: 12  字数: 3456");
        assert!(!text.contains("标签"));
    }

    #[test]
    fn stats_panel_empty_state_stays_single_line() {
        assert_eq!(stats_text(None), "(无统计数据)");
    }

    #[test]
    fn memo_list_rows_expand_with_single_line_panels() {
        let area = Rect::new(0, 0, 100, 20);
        let ui = UiConfig::default();

        assert_eq!(ui.main.current_tag_panel_height, 3);
        assert_eq!(ui.main.stats_panel_height, 3);
        assert_eq!(super::memo_list_visible_rows(area, &ui), 15);
    }
}
