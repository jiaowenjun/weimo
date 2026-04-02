use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    widgets::Clear,
};
use crate::tui::ratatui_expanded_clear::ExpandedClear;

use crate::app::{App, EditorPresentation, Overlay, PreviewPresentation};

use super::components;
use super::layout::{UiMeasurements, editor_overlay_area, memo_preview_area, preview_dock_width};
use super::vm;

pub(super) fn draw_workspace(
    f: &mut Frame<'_>,
    app: &mut App,
    content_area: Rect,
    measurements: &mut UiMeasurements,
) {
    app.ui
        .main
        .memos_state
        .select(app.state.main.selected_memo_row);

    let preview_docked = app.state.main.preview.presentation == PreviewPresentation::Docked
        && app.layout.main.preview_dock_allowed_by_width;
    let workspace_split = if preview_docked {
        let preview_width = preview_dock_width(content_area, &app.config.ui);
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(preview_width)])
            .split(content_area)
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(0)])
            .split(content_area)
    };
    let workspace_area = workspace_split[0];

    let main_vm = vm::MainVm {
        focus: app.state.main.focus,
        sidebar_visible: app.state.main.sidebar_visible,
        selected_tag: &app.state.main.selected_tag,
        memo_search_text: if app.state.main.memo_search.editing {
            Some(app.state.main.memo_search.draft.as_str())
        } else {
            app.state.main.memo_search.applied.as_deref()
        },
        memo_search_editing: app.state.main.memo_search.editing,
        memos: &app.state.main.memos,
        memo_total: app.state.main.memo_total_count,
    };
    let tag_picker_focused = matches!(app.state.global.overlays.top(), Some(Overlay::TagPicker(_)));
    let suppress_focus_highlight = app.editor_visible()
        || tag_picker_focused
        || matches!(
            app.state.main.preview.presentation,
            PreviewPresentation::Overlay | PreviewPresentation::Fullscreen
        );
    components::main::draw(
        f,
        main_vm,
        &mut app.ui.main.tag_state,
        &mut app.ui.main.memos_state,
        components::main::DrawCtx {
            area: workspace_area,
            ui: &app.config.ui,
            suppress_focus_highlight,
        },
    );

    if preview_docked {
        let area = workspace_split[1];
        measurements.memo_preview_max_scroll = Some(draw_preview_panel(
            f,
            app,
            area,
            false,
            app.state.main.focus == crate::app::Focus::Preview,
        ));
    }

    match app.state.main.preview.presentation {
        PreviewPresentation::Overlay => {
            let area = memo_preview_area(false, content_area, &app.config.ui.memo_preview.centered);
            draw_overlay_clear(f, content_area, area, &app.config.ui);
            measurements.memo_preview_max_scroll =
                Some(draw_preview_panel(f, app, area, false, true));
        }
        PreviewPresentation::Fullscreen => {
            let area = memo_preview_area(true, content_area, &app.config.ui.memo_preview.centered);
            draw_overlay_clear(f, content_area, area, &app.config.ui);
            measurements.memo_preview_max_scroll =
                Some(draw_preview_panel(f, app, area, true, true));
        }
        PreviewPresentation::Hidden | PreviewPresentation::Docked => {}
    }

    match app.state.editor.presentation {
        EditorPresentation::Hidden => {}
        EditorPresentation::Overlay => {
            let area = editor_overlay_area(content_area, &app.config.ui);
            draw_overlay_clear(f, content_area, area, &app.config.ui);
            components::editor::draw(
                f,
                vm::EditorVm::new(&app.state),
                app.state.global.overlays.is_active() || app.command_dock_expanded(),
                area,
                &mut app.ui.editor.textarea_cache,
                &app.config.ui,
                &app.config.keymap,
            );
        }
        EditorPresentation::Fullscreen => {
            components::editor::draw(
                f,
                vm::EditorVm::new(&app.state),
                app.state.global.overlays.is_active() || app.command_dock_expanded(),
                content_area,
                &mut app.ui.editor.textarea_cache,
                &app.config.ui,
                &app.config.keymap,
            );
        }
    }
}

fn draw_overlay_clear(f: &mut Frame<'_>, bounds: Rect, area: Rect, ui: &crate::config::UiConfig) {
    let ec = &ui.overlay.expanded_clear;
    f.render_widget(
        ExpandedClear::new(Clear)
            .bounds(bounds)
            .expand(ec.top, ec.right, ec.bottom, ec.left),
        area,
    );
}

fn draw_preview_panel(
    f: &mut Frame<'_>,
    app: &App,
    area: Rect,
    fullscreen: bool,
    focused: bool,
) -> u16 {
    let markdown = app
        .state
        .main
        .memo
        .as_ref()
        .map(crate::app::App::preview_markdown_source);
    let empty_hint = if app.state.main.preview.pending_load.is_some() {
        "加载中..."
    } else {
        "暂无内容"
    };
    let padding = app.config.ui.markdown_preview.padding;
    let metrics =
        components::markdown_preview::measure(area, padding, markdown.as_deref(), empty_hint);
    let visible = components::markdown_preview::visible_rows(area, padding);
    let max_scroll = metrics.total_rows.saturating_sub(visible);
    let title = memo_preview_title(
        preview_position_text(app).as_deref(),
        app.state.main.memo.as_ref().map(|memo| memo.ct.as_str()),
        fullscreen,
    );
    components::markdown_preview::draw(
        f,
        area,
        components::markdown_preview::DrawArgs {
            title: &title,
            footer: None,
            focused,
            markdown: markdown.as_deref(),
            empty_hint,
            scroll: app.state.main.preview.scroll.min(max_scroll),
            padding,
        },
    );
    max_scroll
}

fn preview_position_text(app: &App) -> Option<String> {
    let total = app.state.main.memo_total_count;
    if total == 0 {
        return None;
    }
    let selected_id = app.selected_memo_id()?;
    let idx = app
        .state
        .main
        .memo_ids_all
        .iter()
        .position(|id| *id == selected_id)?;
    Some(format!("{}/{}", idx + 1, total))
}

pub(super) fn memo_preview_title(
    position_text: Option<&str>,
    created_at: Option<&str>,
    fullscreen: bool,
) -> String {
    let mut parts = Vec::new();
    if let Some(position_text) = position_text {
        parts.push(position_text.to_string());
    }
    if let Some(created_at) = created_at.filter(|created_at| !created_at.trim().is_empty()) {
        parts.push(created_at.to_string());
    }
    if fullscreen {
        parts.push("全屏".to_string());
    }

    if parts.is_empty() {
        " 正文 ".to_string()
    } else {
        format!(" {} ", parts.join(" · "))
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect, style::Color};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::MemoListEntry;
    use crate::app::{App, AppState, Focus, Screen};
    use crate::config;
    use crate::model::Memo;

    use super::memo_preview_title;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(api, config::AppConfig::default(), AppState::default())
    }

    #[test]
    fn memo_preview_title_uses_created_time_in_top_border() {
        assert_eq!(
            memo_preview_title(Some("2/10"), Some("2026-01-20"), false),
            " 2/10 · 2026-01-20 "
        );
        assert_eq!(
            memo_preview_title(Some("2/10"), Some("2026-01-20"), true),
            " 2/10 · 2026-01-20 · 全屏 "
        );
        assert_eq!(memo_preview_title(None, Some(""), false), " 正文 ");
        assert_eq!(memo_preview_title(None, None, false), " 正文 ");
    }

    #[test]
    fn focused_tag_picker_suppresses_background_memo_panel_highlight() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::MemoList;
        app.state.main.memos = vec![MemoListEntry {
            id: 1,
            date: "2026-01-20".to_string(),
            preview: "整理测试结果".to_string(),
        }];
        app.state.main.memo_ids_all = vec![1];
        app.state.main.selected_memo_row = Some(0);
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "2026-01-20".to_string(),
                mt: "2026-01-20".to_string(),
                tags: vec![],
                content: "hello".to_string(),
            },
        );
        app.state.global.overlays.open_tag_picker();

        let buffer = render_ui(&mut app, Rect::new(0, 0, 100, 20));

        assert_eq!(buffer[(0, 0)].style().fg, Some(Color::Gray));
        assert_eq!(
            cell_style_for_symbol_in_row(&buffer, "全", 0).fg,
            Some(Color::Gray)
        );
        assert_eq!(cell_style_for_symbol(&buffer, "标").fg, Some(Color::Yellow));
        assert!(has_symbol_with_fg(&buffer, "╭", Some(Color::Yellow)));
    }

    fn render_ui(app: &mut App, area: Rect) -> Buffer {
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|f| {
                let _ = crate::ui::draw(f, app);
            })
            .unwrap();

        terminal.backend().buffer().clone()
    }

    fn cell_style_for_symbol(buffer: &Buffer, symbol: &str) -> ratatui::style::Style {
        buffer
            .content()
            .iter()
            .find(|cell| cell.symbol() == symbol)
            .unwrap_or_else(|| panic!("symbol {symbol} not found in buffer"))
            .style()
    }

    fn cell_style_for_symbol_in_row(
        buffer: &Buffer,
        symbol: &str,
        row: u16,
    ) -> ratatui::style::Style {
        let width = buffer.area.width as usize;
        let start = row as usize * width;
        let end = start + width;

        buffer.content()[start..end]
            .iter()
            .find(|cell| cell.symbol() == symbol)
            .unwrap_or_else(|| panic!("symbol {symbol} not found in row {row}"))
            .style()
    }

    fn has_symbol_with_fg(buffer: &Buffer, symbol: &str, fg: Option<Color>) -> bool {
        buffer
            .content()
            .iter()
            .any(|cell| cell.symbol() == symbol && cell.style().fg == fg)
    }
}
