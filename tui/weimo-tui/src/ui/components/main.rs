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
use crate::model::Stats;
use crate::ui::vm::MainVm;

pub(crate) struct DrawCtx<'a> {
    pub area: Rect,
    pub ui: &'a UiConfig,
    pub suppress_focus_highlight: bool,
}

pub(crate) const MIN_SCREEN_WIDTH_FOR_SIDEBAR: u16 = 80;

pub(crate) fn sidebar_allowed_by_width(width: u16) -> bool {
    width >= MIN_SCREEN_WIDTH_FOR_SIDEBAR
}

fn sidebar_width(vm: &MainVm<'_>, ui: &UiConfig, area_width: u16) -> u16 {
    if vm.sidebar_visible && sidebar_allowed_by_width(area_width) {
        ui.main.sidebar_width
    } else {
        0
    }
}

pub(crate) fn memo_list_visible_rows(area: Rect, ui: &UiConfig) -> u16 {
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(ui.main.sidebar_width),
            Constraint::Min(0),
        ])
        .split(area);
    body[1].height.saturating_sub(2)
}

pub(crate) fn draw(
    f: &mut Frame<'_>,
    vm: MainVm<'_>,
    tag_state: &mut TreeWidget<String, ()>,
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

    let stats_block = Paragraph::new(stats_text(vm.stats)).block(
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
    suppress_focus_highlight: bool,
) {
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

    let memo_title = memo_list_title(
        vm.selected_tag,
        vm.memos_loaded.min(vm.memo_total),
        vm.memo_total,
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
    f.render_stateful_widget(memo_list, area, memos_state);
}

fn memo_list_title(selected_tag: &str, loaded: usize, total: usize) -> String {
    let tag_text = if selected_tag.trim().is_empty() {
        "全部".to_string()
    } else {
        format!("#{}", selected_tag.trim())
    };
    format!(" 笔记列表 · {} ({}/{}) ", tag_text, loaded, total)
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
    use super::{memo_list_title, sidebar_allowed_by_width, sidebar_width, stats_text};
    use crate::app::Focus;
    use crate::config::UiConfig;
    use crate::model::Stats;
    use crate::ui::vm::MainVm;
    use ratatui::{layout::Rect, text::Line};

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
    fn sidebar_width_is_zero_when_hidden() {
        let ui = UiConfig::default();
        let vm = MainVm {
            stats: None,
            focus: Focus::Memos,
            sidebar_visible: false,
            selected_tag: "",
            memos: &[],
            memos_loaded: 0,
            memo_total: 0,
        };

        assert_eq!(sidebar_width(&vm, &ui, 100), 0);
    }

    #[test]
    fn sidebar_width_is_zero_when_screen_is_too_narrow() {
        let ui = UiConfig::default();
        let vm = MainVm {
            stats: None,
            focus: Focus::Memos,
            sidebar_visible: true,
            selected_tag: "",
            memos: &[],
            memos_loaded: 0,
            memo_total: 0,
        };

        assert!(!sidebar_allowed_by_width(79));
        assert_eq!(sidebar_width(&vm, &ui, 79), 0);
    }

    #[test]
    fn memo_list_title_shows_current_selected_tag() {
        assert_eq!(memo_list_title("", 3, 10), " 笔记列表 · 全部 (3/10) ");
        assert_eq!(
            memo_list_title("work/rust", 2, 5),
            " 笔记列表 · #work/rust (2/5) "
        );
    }
}
