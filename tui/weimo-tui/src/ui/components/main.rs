use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style},
    text::{Line, Text},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

use ratatui::widgets::ListState;
use ratatui_tree::TreeWidget;

use crate::app::Focus;
use crate::config::UiConfig;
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

    let stats = if let Some(s) = vm.stats {
        vec![
            Line::from(format!("笔记: {}", s.note_count)),
            Line::from(format!("标签: {}", s.tag_count)),
            Line::from(format!("字数: {}", s.word_count)),
        ]
    } else {
        vec![Line::from("(无统计数据)")]
    };
    let stats_block = Paragraph::new(Text::from(stats)).block(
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
