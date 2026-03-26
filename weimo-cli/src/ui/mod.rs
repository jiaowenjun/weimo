use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Style},
    widgets::Clear,
};

use ratatui_expanded_clear::ExpandedClear;

use crate::app::{App, EditorPresentation, PreviewPresentation, Screen};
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
    memo_search_bar_visible: bool,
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
    let memo_list_visible_rows =
        components::main::memo_list_visible_rows_in_panel(body[1], memo_search_bar_visible);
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
            measurements.main = Some(measure_main_layout(
                content_area,
                &app.config.ui,
                app.memo_search_bar_visible(),
            ));
            draw_workspace(f, app, content_area, &mut measurements);
        }
    }

    let collapsed_text = command_dock_collapsed_text(app);
    components::command_dock::draw_collapsed(f, dock_area, &collapsed_text);
    if app.command_dock_expanded() {
        components::command_dock::draw_expanded(
            f,
            dock_area,
            &app.state.global.command_dock.palette,
            "Enter 执行 · Esc 关闭 · Tab/方向键 导航",
        );
    }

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
                components::overlay::draw_tag_picker(f, &mut app.ui.main.tag_state, &app.config.ui);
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
        stats: app.state.main.stats.as_ref(),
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
        memo_total: app.state.main.memo_ids_all.len(),
    };
    let suppress_focus_highlight = app.editor_visible()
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
    let border_style = if focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    components::markdown_preview::draw(
        f,
        area,
        components::markdown_preview::DrawArgs {
            title: &title,
            footer: None,
            border_style,
            markdown: markdown.as_deref(),
            empty_hint,
            scroll: app.state.main.preview.scroll.min(max_scroll),
            padding,
        },
    );
    max_scroll
}

fn preview_position_text(app: &App) -> Option<String> {
    let total = app.state.main.memo_ids_all.len();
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

fn command_dock_collapsed_text(app: &App) -> String {
    let dock = app.command_dock_binding().display();
    let help = app.config.keymap.global.toggle_help.display();
    let base = match app.state.global.screen {
        Screen::Login => format!(
            ": {}  {} 命令  {} 帮助  Enter 提交",
            app.state.global.status, dock, help
        ),
        Screen::Register => format!(
            ": {}  {} 命令  {} 帮助  Enter 提交",
            app.state.global.status, dock, help
        ),
        Screen::Workspace => {
            if app.editor_visible() {
                format!(
                    ": {}  {} 命令  {} 帮助  Esc 关闭编辑器  :w 保存",
                    app.state.global.status, dock, help
                )
            } else if matches!(
                app.state.main.preview.presentation,
                PreviewPresentation::Overlay | PreviewPresentation::Fullscreen
            ) {
                format!(
                    ": {}  {} 命令  {} 帮助  Esc 关闭预览  f 全屏",
                    app.state.global.status, dock, help
                )
            } else {
                format!(
                    ": {}  {} 命令  {} 帮助  {}",
                    app.state.global.status,
                    dock,
                    help,
                    memo_list_dock_hint(app)
                )
            }
        }
    };
    base
}

fn memo_list_dock_hint(app: &App) -> &'static str {
    if app.state.main.memo_search.editing {
        "Enter 应用搜索  Backspace 删除  Esc 取消"
    } else if app.state.main.memo_search.applied.is_some() {
        "/ 重新搜索  Esc 清除搜索  Enter/Space 打开预览"
    } else {
        "Tab 切换区域  / 搜索  Enter/Space 打开预览"
    }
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
    let title_prefix = match position_text {
        Some(position_text) => format!("预览 {}", position_text),
        None => "预览".to_string(),
    };
    let title_prefix = if fullscreen {
        format!("{}（全屏）", title_prefix)
    } else {
        title_prefix
    };
    match created_at.filter(|created_at| !created_at.trim().is_empty()) {
        Some(created_at) => format!(" {} · {} ", title_prefix, created_at),
        None => format!(" {} ", title_prefix),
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
    use super::*;

    #[test]
    fn memo_preview_title_uses_created_time_in_top_border() {
        assert_eq!(
            memo_preview_title(Some("2/10"), Some("2026-01-20"), false),
            " 预览 2/10 · 2026-01-20 "
        );
        assert_eq!(
            memo_preview_title(Some("2/10"), Some("2026-01-20"), true),
            " 预览 2/10（全屏） · 2026-01-20 "
        );
        assert_eq!(memo_preview_title(None, Some(""), false), " 预览 ");
        assert_eq!(memo_preview_title(None, None, false), " 预览 ");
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
}
