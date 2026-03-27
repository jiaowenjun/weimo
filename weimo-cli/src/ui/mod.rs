use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    widgets::Clear,
};

use ratatui_expanded_clear::ExpandedClear;

use crate::app::{App, EditorPresentation, Overlay, PreviewPresentation, Screen};
use crate::application::RenderFeedback;
use crate::config::UiCenteredRectMaxWidthConfig;

pub(crate) mod adapter;
mod components;
pub(crate) mod controller;
pub(crate) mod state;
mod vm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MainLayoutMeasurements {
    pub memo_list_visible_rows: u16,
    pub sidebar_allowed_by_width: bool,
    pub preview_dock_allowed_by_width: bool,
    pub editor_overlay_allowed_by_width: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct UiMeasurements {
    pub main: Option<MainLayoutMeasurements>,
    pub help_max_scroll: Option<u16>,
    pub memo_preview_max_scroll: Option<u16>,
}

impl From<UiMeasurements> for RenderFeedback {
    fn from(value: UiMeasurements) -> Self {
        Self {
            memo_list_visible_rows: value.main.map(|m| m.memo_list_visible_rows),
            sidebar_allowed_by_width: value.main.map(|m| m.sidebar_allowed_by_width),
            preview_dock_allowed_by_width: value.main.map(|m| m.preview_dock_allowed_by_width),
            editor_overlay_allowed_by_width: value.main.map(|m| m.editor_overlay_allowed_by_width),
            help_max_scroll: value.help_max_scroll,
            memo_preview_max_scroll: value.memo_preview_max_scroll,
        }
    }
}

pub(crate) fn measure_main_layout(
    content_area: Rect,
    ui: &crate::config::UiConfig,
) -> MainLayoutMeasurements {
    let sidebar_width = if components::main::sidebar_allowed_by_width(content_area.width) {
        ui.main.sidebar_width
    } else {
        0
    };
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(sidebar_width), Constraint::Min(0)])
        .split(content_area);
    let memo_list_visible_rows = components::main::memo_list_visible_rows_in_panel(body[1]);
    let sidebar_allowed_by_width = components::main::sidebar_allowed_by_width(content_area.width);
    let preview_dock_allowed_by_width =
        components::main::preview_dock_allowed_by_width(content_area.width, ui);
    let editor_overlay_allowed_by_width =
        components::main::editor_overlay_allowed_by_width(content_area.width);
    MainLayoutMeasurements {
        memo_list_visible_rows,
        sidebar_allowed_by_width,
        preview_dock_allowed_by_width,
        editor_overlay_allowed_by_width,
    }
}

pub fn draw(f: &mut Frame<'_>, app: &mut App) -> UiMeasurements {
    let overlay_active = app.state.global.overlays.is_active();
    let size = f.area();
    let dock_height = command_dock_height(size.width, app);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(dock_height)])
        .split(size);
    let content_area = chunks[0];
    let dock_area = chunks[1];
    let mut measurements = UiMeasurements::default();

    match app.state.global.screen {
        Screen::Login => components::login::draw(
            f,
            vm::LoginVm::new(&app.state),
            overlay_active,
            content_area,
            &app.config.ui,
        ),
        Screen::Register => components::register::draw(
            f,
            vm::RegisterVm::new(&app.state),
            overlay_active,
            content_area,
            &app.config.ui,
        ),
        Screen::Workspace => {
            measurements.main = Some(measure_main_layout(content_area, &app.config.ui));
            draw_workspace(f, app, content_area, &mut measurements);
        }
    }

    let (dock_left, dock_right) = command_dock_collapsed_text(app);
    components::command_dock::draw_collapsed(f, dock_area, &dock_left, &dock_right);
    if app.command_dock_expanded() {
        components::command_dock::draw_expanded(
            f,
            dock_area,
            &app.state.global.command_dock.palette,
            &command_dock_expanded_hint(app),
        );
    }

    let top_is_tag_picker = matches!(
        app.state.global.overlays.top(),
        Some(crate::app::Overlay::TagPicker(_))
    );
    for overlay in app.state.global.overlays.iter() {
        match overlay {
            crate::app::Overlay::Help(h) => {
                let max_scroll = components::overlay::draw_help(
                    f,
                    vm::HelpVm::new(app),
                    h.scroll,
                    &app.config.keymap,
                    &app.config.ui,
                );
                measurements.help_max_scroll = Some(max_scroll);
            }
            crate::app::Overlay::TagPicker(_) => {
                components::overlay::draw_tag_picker(
                    f,
                    &mut app.ui.main.tag_state,
                    &app.config.ui,
                    top_is_tag_picker,
                );
            }
            crate::app::Overlay::Confirm(confirm) => {
                components::overlay::draw_confirm(
                    f,
                    vm::ConfirmVm::new(*confirm),
                    &app.config.keymap,
                    &app.config.ui,
                );
            }
        }
    }
    measurements
}

fn draw_workspace(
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

fn preview_dock_width(content_area: Rect, ui: &crate::config::UiConfig) -> u16 {
    let ratio = ui.workspace.preview_dock_width_ratio;
    let den = ratio.den.max(1) as u32;
    let num = ratio.num as u32;
    (((content_area.width as u32) * num) / den).max(28) as u16
}

fn editor_overlay_area(content_area: Rect, ui: &crate::config::UiConfig) -> Rect {
    let width_ratio = ui.editor.overlay_width_ratio;
    let height_ratio = ui.editor.overlay_height_ratio;
    let width = (((content_area.width as u32) * width_ratio.num as u32)
        / width_ratio.den.max(1) as u32) as u16;
    let height = (((content_area.height as u32) * height_ratio.num as u32)
        / height_ratio.den.max(1) as u32) as u16;
    let width = width.max(1).min(content_area.width);
    let height = height.max(1).min(content_area.height);
    let x = content_area.x + (content_area.width.saturating_sub(width) / 2);
    let y = content_area.y + (content_area.height.saturating_sub(height) / 2);
    Rect::new(x, y, width, height)
}

fn command_dock_height(width: u16, app: &App) -> u16 {
    if app.command_dock_expanded() {
        if width <= app.config.ui.command_dock.compact_max_width {
            app.config.ui.command_dock.compact_expanded_height
        } else {
            app.config.ui.command_dock.expanded_height
        }
    } else {
        app.config.ui.command_dock.collapsed_height
    }
}

fn command_dock_collapsed_text(app: &App) -> (String, String) {
    let current = current_interface_label(app);
    let mut parts = vec![format!(
        "{} 帮助",
        app.config.keymap.global.toggle_help.display()
    )];
    if let Some(exit) = exit_hint(app) {
        parts.push(exit);
    }
    if let Some(nav) = nav_hint(app) {
        parts.push(nav);
    }
    let right = parts.join("  ");
    (current, right)
}

fn command_dock_expanded_hint(app: &App) -> String {
    let km = &app.config.keymap.overlay.palette;
    let nav = combine_keys([Some(km.down.display()), Some(km.up.display())]);
    format!(
        "{} 执行 · {} 返回 · {} 切换命令",
        km.accept.display(),
        km.close.display(),
        nav
    )
}

fn current_interface_label(app: &App) -> String {
    match app.state.global.overlays.top() {
        Some(Overlay::Help(_)) => "帮助".to_string(),
        Some(Overlay::Confirm(_)) => "确认".to_string(),
        Some(Overlay::TagPicker(_)) => {
            if app.ui.main.tag_state.is_search_active() {
                "标签搜索".to_string()
            } else {
                "标签选择".to_string()
            }
        }
        None => match app.state.global.screen {
            Screen::Login => "登录".to_string(),
            Screen::Register => "注册".to_string(),
            Screen::Workspace => {
                if app.editor_visible() {
                    editor_dock_label(app)
                } else if app.preview_focus_active() {
                    "预览".to_string()
                } else if app.state.main.focus == crate::app::Focus::Sidebar {
                    if app.ui.main.tag_state.is_search_active() {
                        "标签搜索".to_string()
                    } else {
                        "标签".to_string()
                    }
                } else if app.state.main.memo_search.editing {
                    memo_search_label(app.state.main.memo_search.draft.as_str())
                } else {
                    "笔记".to_string()
                }
            }
        },
    }
}

fn memo_search_label(query: &str) -> String {
    if query.is_empty() {
        "笔记搜索 /".to_string()
    } else {
        format!("笔记搜索 / {}", query)
    }
}

fn editor_dock_label(app: &App) -> String {
    format!(
        "编辑器 · {}",
        components::editor::status_bar_left_text(&app.state.editor.vim)
    )
}

fn exit_hint(app: &App) -> Option<String> {
    match app.state.global.overlays.top() {
        Some(Overlay::Help(_)) => Some(format!(
            "{} 关闭",
            app.config.keymap.overlay.help.close.display()
        )),
        Some(Overlay::Confirm(_)) => Some(format!(
            "{} 取消",
            app.config.keymap.overlay.confirm.no.display()
        )),
        Some(Overlay::TagPicker(_)) => Some("Esc 关闭".to_string()),
        None => match app.state.global.screen {
            Screen::Login => Some(format!(
                "{} 退出",
                app.config.keymap.screen.login.quit.display()
            )),
            Screen::Register => Some(format!(
                "{} 返回",
                app.config.keymap.screen.register.back_to_login.display()
            )),
            Screen::Workspace => {
                if app.editor_visible() {
                    Some(editor_exit_hint(app))
                } else if app.preview_focus_active() {
                    Some(format!(
                        "{} 返回",
                        app.config.keymap.overlay.memo_preview.close.display()
                    ))
                } else if app.state.main.focus == crate::app::Focus::Sidebar {
                    Some(format!(
                        "{} 返回",
                        app.config.keymap.screen.main.focus_memos.display()
                    ))
                } else if app.state.main.memo_search.editing {
                    Some("Esc 取消".to_string())
                } else if app.state.main.memo_search.applied.is_some() {
                    Some("Esc 清除".to_string())
                } else {
                    Some(format!(
                        "{} 退出",
                        app.config.keymap.screen.main.quit.display()
                    ))
                }
            }
        },
    }
}

fn editor_exit_hint(app: &App) -> String {
    match app.state.editor.vim.mode() {
        ratatui_vi::ViMode::Normal => format!(
            "{} 退出",
            app.config.keymap.screen.editor.exit_editor_normal.display()
        ),
        ratatui_vi::ViMode::Insert => "Esc 退出插入".to_string(),
        ratatui_vi::ViMode::Cmdline => "Esc 退出命令模式".to_string(),
        ratatui_vi::ViMode::VisualLine | ratatui_vi::ViMode::VisualChar => {
            "Esc 退出可视".to_string()
        }
    }
}

fn nav_hint(app: &App) -> Option<String> {
    match app.state.global.overlays.top() {
        Some(Overlay::Help(_)) => labeled_keys(
            [
                Some(app.config.keymap.overlay.help.scroll_down.display()),
                Some(app.config.keymap.overlay.help.scroll_up.display()),
            ],
            "上下滚动",
        ),
        Some(Overlay::Confirm(_)) => Some(format!(
            "{} 确认",
            app.config.keymap.overlay.confirm.yes.display()
        )),
        Some(Overlay::TagPicker(_)) => {
            labeled_keys([Some("j".to_string()), Some("k".to_string())], "上下移动")
        }
        None => match app.state.global.screen {
            Screen::Login | Screen::Register => Some("Tab 切换焦点".to_string()),
            Screen::Workspace => {
                if app.editor_visible() {
                    match app.state.editor.vim.mode() {
                        ratatui_vi::ViMode::Normal => labeled_keys(
                            [
                                Some("h".to_string()),
                                Some("j".to_string()),
                                Some("k".to_string()),
                                Some("l".to_string()),
                            ],
                            "移动光标",
                        ),
                        ratatui_vi::ViMode::VisualLine | ratatui_vi::ViMode::VisualChar => {
                            labeled_keys(
                                [
                                    Some("h".to_string()),
                                    Some("j".to_string()),
                                    Some("k".to_string()),
                                    Some("l".to_string()),
                                ],
                                "调整选区",
                            )
                        }
                        ratatui_vi::ViMode::Insert | ratatui_vi::ViMode::Cmdline => None,
                    }
                } else if app.preview_focus_active() {
                    labeled_keys(
                        [
                            Some(app.config.keymap.overlay.memo_preview.prev_memo.display()),
                            Some(app.config.keymap.overlay.memo_preview.next_memo.display()),
                        ],
                        "切换笔记",
                    )
                } else if app.state.main.focus == crate::app::Focus::Sidebar {
                    labeled_keys([Some("j".to_string()), Some("k".to_string())], "上下移动")
                } else if app.state.main.memo_search.editing {
                    Some("Enter 应用".to_string())
                } else {
                    let memo_nav = labeled_keys(
                        [
                            Some(app.config.keymap.main.memos.down.display()),
                            Some(app.config.keymap.main.memos.up.display()),
                        ],
                        "上下移动",
                    );
                    if app.state.main.memo_search.applied.is_some() {
                        match memo_nav {
                            Some(nav) => Some(format!("/ 修改  {}", nav)),
                            None => Some("/ 修改".to_string()),
                        }
                    } else {
                        memo_nav
                    }
                }
            }
        },
    }
}

fn labeled_keys<const N: usize>(keys: [Option<String>; N], label: &str) -> Option<String> {
    let keys = combine_keys(keys);
    if keys.is_empty() {
        None
    } else {
        Some(format!("{} {}", keys, label))
    }
}

fn combine_keys<const N: usize>(keys: [Option<String>; N]) -> String {
    let mut unique = Vec::new();
    for key in keys.into_iter().flatten() {
        let key = key.trim().to_string();
        if !key.is_empty() && !unique.contains(&key) {
            unique.push(key);
        }
    }
    unique.join("/")
}

fn memo_preview_area(
    fullscreen: bool,
    content_area: Rect,
    centered: &UiCenteredRectMaxWidthConfig,
) -> Rect {
    if fullscreen {
        content_area
    } else {
        centered_rect_max_width(centered, content_area)
    }
}

fn memo_preview_title(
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

fn centered_rect_max_width(cfg: &UiCenteredRectMaxWidthConfig, bounds: Rect) -> Rect {
    let height = ((bounds.height as u32 * cfg.height_percent as u32) / 100) as u16;
    let max_height = cfg.max_height.max(1);
    let height_ratio_den = cfg.max_height_ratio.den.max(1) as u32;
    let height_ratio_num = cfg.max_height_ratio.num as u32;
    let height_ratio_max = (((bounds.height as u32) * height_ratio_num) / height_ratio_den) as u16;
    let height_ratio_max = height_ratio_max.max(1);
    let height = height
        .max(1)
        .min(bounds.height)
        .min(max_height)
        .min(height_ratio_max);
    let width_ratio_den = cfg.max_width_ratio.den.max(1) as u32;
    let width_ratio_num = cfg.max_width_ratio.num as u32;
    let width_ratio_max = (((bounds.width as u32) * width_ratio_num) / width_ratio_den) as u16;
    let width_ratio_max = width_ratio_max.max(1);
    let width = bounds.width.min(cfg.max_width).min(width_ratio_max).max(1);
    let x = bounds.x + (bounds.width.saturating_sub(width) / 2);
    let y = bounds.y + (bounds.height.saturating_sub(height) / 2);
    Rect {
        x,
        y,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect, style::Color};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::MemoListEntry;
    use crate::app::{App, AppState, EditorPresentation, Focus, PreviewPresentation, Screen};
    use crate::config;
    use crate::model::Memo;

    use super::*;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(api, config::AppConfig::default(), AppState::default())
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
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
    fn login_dock_shows_screen_and_minimal_shortcuts() {
        let app = app_for_test();

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "登录");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains(&format!(
            "{} 退出",
            app.config.keymap.screen.login.quit.display()
        )));
        assert!(right.contains("Tab 切换焦点"));
    }

    #[test]
    fn memo_list_dock_shows_focus_and_navigation() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "笔记");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains(&format!(
            "{} 退出",
            app.config.keymap.screen.main.quit.display()
        )));
        assert!(right.contains("j/k 上下移动"));
    }

    #[test]
    fn memo_search_dock_shows_query_in_status_bar() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_search.editing = true;
        app.state.main.memo_search.draft = "rust".to_string();

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "笔记搜索 / rust");
        assert!(right.contains("Enter 应用"));
        assert!(right.contains("Esc 取消"));
        assert!(!right.contains("输入 搜索"));
    }

    #[test]
    fn applied_memo_search_dock_shows_clear_and_edit_hints() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_search.applied = Some("rust".to_string());

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "笔记");
        assert!(right.contains("Esc 清除"));
        assert!(right.contains("/ 修改"));
        assert!(right.contains("j/k 上下移动"));
    }

    #[test]
    fn preview_dock_shows_h_l_navigation() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.preview.presentation = PreviewPresentation::Overlay;

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "预览");
        assert!(right.contains("h/l 切换笔记"));
        assert!(!right.contains("j/k 上下移动"));
    }

    #[test]
    fn docked_preview_with_focus_uses_preview_hints() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.preview.presentation = PreviewPresentation::Docked;
        app.state.main.focus = crate::app::Focus::Preview;

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "预览");
        assert!(right.contains("Esc 返回"));
        assert!(right.contains("h/l 切换笔记"));
        assert!(!right.contains("j/k 上下移动"));
    }

    #[test]
    fn editor_dock_shows_current_ex_command() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.editor.presentation = EditorPresentation::Overlay;
        let _ = app
            .state
            .editor
            .vim
            .handle_key(key(KeyCode::Char(':')).into());
        let _ = app
            .state
            .editor
            .vim
            .handle_key(key(KeyCode::Char('w')).into());

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "编辑器 · 命令模式 · 行 1, 列 1 · :w");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains("Esc 退出命令模式"));
        assert!(!right.contains("移动光标"));
    }

    #[test]
    fn editor_dock_in_insert_mode_shows_mode_and_exit_only() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.editor.presentation = EditorPresentation::Overlay;
        app.state.editor.vim = ratatui_vi::ViEditor::from_text("hello\nworld");
        let _ = app
            .state
            .editor
            .vim
            .handle_key(key(KeyCode::Char('i')).into());
        app.state.editor.vim.buffer_mut().set_cursor(1, 2);

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "编辑器 · 插入模式 · 行 2, 列 3");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains("Esc 退出插入"));
        assert!(!right.contains("移动光标"));
    }

    #[test]
    fn expanded_command_dock_hint_uses_j_k_navigation() {
        let app = app_for_test();

        let hint = command_dock_expanded_hint(&app);

        assert!(hint.contains("j/k 切换命令"));
        assert!(!hint.contains("Up"));
        assert!(!hint.contains("Down"));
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

    #[test]
    fn centered_rect_max_width_caps_height_to_two_thirds() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 90,
        };
        let cfg = UiCenteredRectMaxWidthConfig {
            max_width: 200,
            height_percent: 92,
            max_height: 100,
            ..Default::default()
        };

        let got = centered_rect_max_width(&cfg, bounds);

        assert_eq!(got.height, 60);
        assert_eq!(got.y, 15);
    }

    #[test]
    fn centered_rect_max_width_caps_height_to_two_thirds_on_small_bounds() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 30,
        };
        let cfg = UiCenteredRectMaxWidthConfig {
            max_width: 200,
            height_percent: 92,
            max_height: 100,
            ..Default::default()
        };

        let got = centered_rect_max_width(&cfg, bounds);

        assert_eq!(got.height, 20);
        assert_eq!(got.y, 5);
    }

    #[test]
    fn fullscreen_memo_preview_uses_content_area() {
        let content_area = Rect {
            x: 0,
            y: 0,
            width: 120,
            height: 39,
        };

        let got = memo_preview_area(true, content_area, &UiCenteredRectMaxWidthConfig::default());

        assert_eq!(got, content_area);
    }

    #[test]
    fn centered_rect_max_width_respects_cfg_max_height_when_smaller() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 90,
        };
        let cfg = UiCenteredRectMaxWidthConfig {
            max_width: 200,
            height_percent: 92,
            max_height: 30,
            ..Default::default()
        };

        let got = centered_rect_max_width(&cfg, bounds);

        assert_eq!(got.height, 30);
        assert_eq!(got.y, 30);
    }

    #[test]
    fn centered_rect_max_width_caps_width_to_two_thirds() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 120,
            height: 90,
        };
        let cfg = UiCenteredRectMaxWidthConfig {
            max_width: 200,
            height_percent: 92,
            max_height: 100,
            ..Default::default()
        };

        let got = centered_rect_max_width(&cfg, bounds);

        assert_eq!(got.width, 80);
        assert_eq!(got.x, 20);
    }

    #[test]
    fn centered_rect_max_width_respects_cfg_max_width_when_smaller() {
        let bounds = Rect {
            x: 0,
            y: 0,
            width: 120,
            height: 90,
        };
        let cfg = UiCenteredRectMaxWidthConfig {
            max_width: 60,
            height_percent: 92,
            max_height: 100,
            ..Default::default()
        };

        let got = centered_rect_max_width(&cfg, bounds);

        assert_eq!(got.width, 60);
        assert_eq!(got.x, 30);
    }

    fn render_ui(app: &mut App, area: Rect) -> Buffer {
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|f| {
                let _ = draw(f, app);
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
