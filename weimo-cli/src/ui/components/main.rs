use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

use ratatui::widgets::ListState;
use ratatui_tree::{TreeState, TreeWidget};

use crate::app::{Focus, MemoListEntry};
use crate::config::UiConfig;
use crate::model::Stats;
use crate::ui::vm::MainVm;

use super::tag_view;

pub(crate) struct DrawCtx<'a> {
    pub area: Rect,
    pub ui: &'a UiConfig,
    pub suppress_focus_highlight: bool,
}

pub(crate) const MIN_SCREEN_WIDTH_FOR_SIDEBAR: u16 = 90;
pub(crate) const MIN_SCREEN_WIDTH_FOR_EDITOR_OVERLAY: u16 = 90;

pub(crate) fn sidebar_allowed_by_width(width: u16) -> bool {
    width >= MIN_SCREEN_WIDTH_FOR_SIDEBAR
}

pub(crate) fn preview_dock_allowed_by_width(width: u16, ui: &UiConfig) -> bool {
    width >= ui.workspace.preview_dock_min_width
}

pub(crate) fn editor_overlay_allowed_by_width(width: u16) -> bool {
    width >= MIN_SCREEN_WIDTH_FOR_EDITOR_OVERLAY
}

fn sidebar_width(vm: &MainVm<'_>, ui: &UiConfig, area_width: u16) -> u16 {
    if vm.sidebar_visible && sidebar_allowed_by_width(area_width) {
        ui.main.sidebar_width
    } else {
        0
    }
}

#[cfg(test)]
pub(crate) fn memo_list_visible_rows(area: Rect, ui: &UiConfig) -> u16 {
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(ui.main.sidebar_width),
            Constraint::Min(0),
        ])
        .split(area);
    memo_list_visible_rows_in_panel(body[1], false)
}

pub(crate) fn memo_list_visible_rows_in_panel(area: Rect, search_bar_visible: bool) -> u16 {
    area.height
        .saturating_sub(2)
        .saturating_sub(u16::from(search_bar_visible))
}

pub(crate) fn draw(
    f: &mut Frame<'_>,
    vm: MainVm<'_>,
    tag_state: &mut TreeState<String, ()>,
    memos_state: &mut ListState,
    ctx: DrawCtx<'_>,
) {
    let sidebar_width = sidebar_width(&vm, ctx.ui, ctx.area.width);
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(sidebar_width), Constraint::Min(0)])
        .split(ctx.area);

    if sidebar_width > 0 {
        draw_sidebar(
            f,
            &vm,
            tag_state,
            body[0],
            ctx.ui,
            ctx.suppress_focus_highlight,
        );
    }
    draw_content(f, &vm, memos_state, body[1], ctx.suppress_focus_highlight);
}

fn draw_sidebar(
    f: &mut Frame<'_>,
    vm: &MainVm<'_>,
    tag_state: &mut TreeState<String, ()>,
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

    let stats_block = Paragraph::new(stats_text(vm.stats)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 统计 "),
    );
    f.render_widget(stats_block, chunks[0]);

    let border_style = if !suppress_focus_highlight && vm.focus == Focus::Sidebar {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let tag_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .title(tag_view::block_title(tag_state.is_search_active()));
    let inner = tag_block.inner(chunks[1]);
    f.render_widget(tag_block, chunks[1]);

    f.render_stateful_widget(TreeWidget::default(), inner, tag_state);
}

fn draw_content(
    f: &mut Frame<'_>,
    vm: &MainVm<'_>,
    memos_state: &mut ListState,
    area: Rect,
    suppress_focus_highlight: bool,
) {
    let memo_items: Vec<ListItem> = vm.memos.iter().map(memo_list_item).collect();
    let search_bar_visible = vm.memo_search_editing || vm.memo_search_text.is_some();

    let memos_border_style = if !suppress_focus_highlight && vm.focus == Focus::MemoList {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };

    let memo_title = memo_list_title(vm.selected_tag, memos_state.selected(), vm.memo_total);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(memos_border_style)
        .title(memo_title);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let content_rows = if search_bar_visible {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Min(0)])
            .split(inner)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0)])
            .split(inner)
    };

    if search_bar_visible {
        f.render_widget(memo_search_bar(vm), content_rows[0]);
    }

    let list_area = if search_bar_visible {
        content_rows[1]
    } else {
        content_rows[0]
    };
    let memo_list = List::new(memo_items).highlight_style(
        Style::default()
            .add_modifier(Modifier::BOLD)
            .bg(Color::Blue),
    );
    f.render_stateful_widget(memo_list, list_area, memos_state);
}

fn memo_list_item(entry: &MemoListEntry) -> ListItem<'static> {
    ListItem::new(memo_list_line(entry))
}

fn memo_list_line(entry: &MemoListEntry) -> Line<'static> {
    let date_style = Style::default().fg(Color::DarkGray);
    Line::from(vec![
        Span::styled(entry.date.clone(), date_style),
        Span::styled("  ", date_style),
        Span::raw(entry.preview.clone()),
    ])
}

fn memo_list_title(selected_tag: &str, selected_row: Option<usize>, total: usize) -> String {
    let tag_text = if selected_tag.trim().is_empty() {
        "全部".to_string()
    } else {
        format!("#{}", selected_tag.trim())
    };
    let current = selected_row.map_or(0, |row| row.saturating_add(1).min(total));
    format!(" 笔记列表 · {} ({}/{}) ", tag_text, current, total)
}

fn memo_search_bar(vm: &MainVm<'_>) -> Paragraph<'static> {
    let text = vm.memo_search_text.unwrap_or("");
    let style = if vm.memo_search_editing {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    Paragraph::new(Line::from(vec![
        Span::styled("搜索: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::styled(text.to_string(), style),
    ]))
}

fn stats_text(stats: Option<&Stats>) -> Text<'static> {
    match stats {
        Some(stats) => Text::from(vec![
            Line::from(format!("笔记: {}", stats.note_count)),
            Line::from(format!("标签: {}", stats.tag_count)),
            Line::from(format!("字数: {}", stats.word_count)),
        ]),
        None => Text::from(vec![Line::from("(无统计数据)")]),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        memo_list_line, memo_list_title, memo_list_visible_rows_in_panel, sidebar_allowed_by_width,
        sidebar_width, stats_text,
    };
    use crate::app::{Focus, MemoListEntry};
    use crate::config::UiConfig;
    use crate::model::Stats;
    use crate::ui::vm::MainVm;
    use ratatui::{
        layout::Rect,
        style::{Color, Style},
        text::{Line, Span},
    };

    #[test]
    fn stats_panel_shows_note_tag_and_word_count_on_separate_lines() {
        let stats = Stats {
            note_count: 12,
            tag_count: 7,
            word_count: 3456,
            daily_note_count: Vec::new(),
        };

        let text = stats_text(Some(&stats));

        assert_eq!(text.lines.len(), 3);
        assert_eq!(text.lines[0], Line::from("笔记: 12"));
        assert_eq!(text.lines[1], Line::from("标签: 7"));
        assert_eq!(text.lines[2], Line::from("字数: 3456"));
    }

    #[test]
    fn stats_panel_empty_state_stays_single_line() {
        let text = stats_text(None);

        assert_eq!(text.lines.len(), 1);
        assert_eq!(text.lines[0], Line::from("(无统计数据)"));
    }

    #[test]
    fn memo_list_rows_use_full_right_panel_height() {
        let area = Rect::new(0, 0, 100, 20);
        let ui = UiConfig::default();

        assert_eq!(ui.main.stats_panel_height, 5);
        assert_eq!(super::memo_list_visible_rows(area, &ui), 18);
    }

    #[test]
    fn memo_list_rows_leave_room_for_search_bar() {
        let area = Rect::new(0, 0, 66, 20);

        assert_eq!(memo_list_visible_rows_in_panel(area, false), 18);
        assert_eq!(memo_list_visible_rows_in_panel(area, true), 17);
    }

    #[test]
    fn sidebar_width_is_zero_when_hidden() {
        let ui = UiConfig::default();
        let vm = MainVm {
            stats: None,
            focus: Focus::MemoList,
            sidebar_visible: false,
            selected_tag: "",
            memo_search_text: None,
            memo_search_editing: false,
            memos: &[],
            memo_total: 0,
        };

        assert_eq!(sidebar_width(&vm, &ui, 100), 0);
    }

    #[test]
    fn sidebar_width_is_zero_when_screen_is_too_narrow() {
        let ui = UiConfig::default();
        let vm = MainVm {
            stats: None,
            focus: Focus::MemoList,
            sidebar_visible: true,
            selected_tag: "",
            memo_search_text: None,
            memo_search_editing: false,
            memos: &[],
            memo_total: 0,
        };

        assert!(!sidebar_allowed_by_width(79));
        assert_eq!(sidebar_width(&vm, &ui, 79), 0);
    }

    #[test]
    fn memo_list_title_shows_current_selected_tag_and_selection() {
        assert_eq!(memo_list_title("", Some(2), 10), " 笔记列表 · 全部 (3/10) ");
        assert_eq!(
            memo_list_title("work/rust", Some(1), 5),
            " 笔记列表 · #work/rust (2/5) "
        );
        assert_eq!(memo_list_title("", None, 0), " 笔记列表 · 全部 (0/0) ");
    }

    #[test]
    fn memo_list_line_dims_date_prefix() {
        let entry = MemoListEntry {
            id: 7,
            date: "2026-01-20".to_string(),
            preview: "整理测试结果".to_string(),
        };

        assert_eq!(
            memo_list_line(&entry),
            Line::from(vec![
                Span::styled("2026-01-20", Style::default().fg(Color::DarkGray)),
                Span::styled("  ", Style::default().fg(Color::DarkGray)),
                Span::raw("整理测试结果"),
            ])
        );
    }
}
