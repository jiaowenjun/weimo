use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    text::{Line, Span, Text},
    widgets::{List, ListItem, Paragraph},
};

use ratatui::widgets::ListState;
use ratatui_tree::{TreeState, TreeWidget};

use crate::app::{Focus, MemoListEntry};
use crate::config::UiConfig;
use crate::model::Stats;
use crate::ui::vm::MainVm;

use super::{chrome, tag_view};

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
    let focused = !suppress_focus_highlight && vm.focus == Focus::Sidebar;
    let block = chrome::rounded_block(
        tag_view::block_title(tag_state.is_search_active(), focused),
        focused,
    );
    let inner = block.inner(area);
    f.render_widget(block, area);

    let meta_height = ui.main.stats_panel_height.min(inner.height.max(1));
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(meta_height), Constraint::Min(0)])
        .split(inner);

    f.render_widget(Paragraph::new(stats_text(vm.stats)), rows[0]);
    f.render_stateful_widget(
        TreeWidget::default().highlight_style(chrome::selected_style()),
        rows[1],
        tag_state,
    );
}

fn draw_content(
    f: &mut Frame<'_>,
    vm: &MainVm<'_>,
    memos_state: &mut ListState,
    area: Rect,
    suppress_focus_highlight: bool,
) {
    let memo_items: Vec<ListItem> = vm.memos.iter().map(memo_list_item).collect();
    let focused = !suppress_focus_highlight && vm.focus == Focus::MemoList;
    let memo_title = memo_list_title(
        vm.selected_tag,
        memos_state.selected(),
        vm.memo_total,
        vm.memo_search_text,
    );
    let block = chrome::rounded_block(chrome::title(memo_title, focused), focused);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let content_rows = if vm.memo_search_editing {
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

    if vm.memo_search_editing {
        f.render_widget(memo_search_bar(vm), content_rows[0]);
    }

    let list_area = if vm.memo_search_editing {
        content_rows[1]
    } else {
        content_rows[0]
    };
    let memo_list = List::new(memo_items)
        .highlight_style(chrome::selected_style())
        .highlight_symbol("> ");
    f.render_stateful_widget(memo_list, list_area, memos_state);
}

fn memo_list_item(entry: &MemoListEntry) -> ListItem<'static> {
    ListItem::new(memo_list_line(entry))
}

fn memo_list_line(entry: &MemoListEntry) -> Line<'static> {
    let date_style = chrome::muted_style();
    Line::from(vec![
        Span::styled(entry.date.clone(), date_style),
        Span::styled("  ", date_style),
        Span::raw(entry.preview.clone()),
    ])
}

fn memo_list_title(
    selected_tag: &str,
    selected_row: Option<usize>,
    total: usize,
    search_text: Option<&str>,
) -> String {
    let scope = if selected_tag.trim().is_empty() {
        "全部".to_string()
    } else {
        format!("#{}", selected_tag.trim())
    };
    let current = selected_row.map_or(0, |row| row.saturating_add(1).min(total));
    let mut parts = vec![scope];
    if let Some(query) = search_text.map(str::trim).filter(|query| !query.is_empty()) {
        parts.push(format!("/{}", query));
    }
    parts.push(format!("{}/{}", current, total));
    format!(" {} ", parts.join(" · "))
}

fn memo_search_bar(vm: &MainVm<'_>) -> Paragraph<'static> {
    let text = vm.memo_search_text.unwrap_or("");
    let style = if vm.memo_search_editing {
        chrome::selected_style()
    } else {
        chrome::muted_style()
    };
    Paragraph::new(Line::from(vec![
        Span::styled("/ ", chrome::muted_style()),
        Span::styled(text.to_string(), style),
    ]))
}

fn stats_text(stats: Option<&Stats>) -> Text<'static> {
    match stats {
        Some(stats) => Text::from(vec![Line::from(vec![
            Span::styled(format!("{}", stats.note_count), chrome::selected_style()),
            Span::styled(" 笔记  ", chrome::muted_style()),
            Span::styled(format!("{}", stats.tag_count), chrome::selected_style()),
            Span::styled(" 标签  ", chrome::muted_style()),
            Span::styled(format!("{}", stats.word_count), chrome::selected_style()),
            Span::styled(" 字", chrome::muted_style()),
        ])]),
        None => Text::from(vec![Line::from(Span::styled(
            "暂无统计",
            chrome::muted_style(),
        ))]),
    }
}

#[cfg(test)]
mod tests {
    use super::chrome;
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

        assert_eq!(text.lines.len(), 1);
        assert_eq!(
            text.lines[0],
            Line::from(vec![
                Span::styled("12", chrome::selected_style()),
                Span::styled(" 笔记  ", chrome::muted_style()),
                Span::styled("7", chrome::selected_style()),
                Span::styled(" 标签  ", chrome::muted_style()),
                Span::styled("3456", chrome::selected_style()),
                Span::styled(" 字", chrome::muted_style()),
            ])
        );
    }

    #[test]
    fn stats_panel_empty_state_stays_single_line() {
        let text = stats_text(None);

        assert_eq!(text.lines.len(), 1);
        assert_eq!(
            text.lines[0],
            Line::from(Span::styled("暂无统计", chrome::muted_style()))
        );
    }

    #[test]
    fn memo_list_rows_use_full_right_panel_height() {
        let area = Rect::new(0, 0, 100, 20);
        let ui = UiConfig::default();

        assert_eq!(ui.main.stats_panel_height, 3);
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
        assert_eq!(memo_list_title("", Some(2), 10, None), " 全部 · 3/10 ");
        assert_eq!(
            memo_list_title("work/rust", Some(1), 5, None),
            " #work/rust · 2/5 "
        );
        assert_eq!(memo_list_title("", None, 0, None), " 全部 · 0/0 ");
        assert_eq!(
            memo_list_title("", Some(0), 3, Some("rust")),
            " 全部 · /rust · 1/3 "
        );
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
                Span::styled("2026-01-20", chrome::muted_style()),
                Span::styled("  ", chrome::muted_style()),
                Span::raw("整理测试结果"),
            ])
        );
    }
}
