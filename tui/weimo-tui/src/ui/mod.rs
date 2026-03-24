use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Style},
    widgets::{Clear, StatefulWidget},
};

use ratatui_command_palette::{CommandPalette, palette_rect};
use ratatui_expanded_clear::ExpandedClear;

use crate::app::{App, Screen};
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
            help_max_scroll: value.help_max_scroll,
            memo_preview_max_scroll: value.memo_preview_max_scroll,
        }
    }
}

pub(crate) fn measure_main_layout(
    content_area: Rect,
    ui: &crate::config::UiConfig,
) -> MainLayoutMeasurements {
    let memo_list_visible_rows = components::main::memo_list_visible_rows(content_area, ui);
    let sidebar_allowed_by_width = components::main::sidebar_allowed_by_width(content_area.width);
    MainLayoutMeasurements {
        memo_list_visible_rows,
        sidebar_allowed_by_width,
    }
}

pub fn draw(f: &mut Frame<'_>, app: &mut App) -> UiMeasurements {
    let overlay_active = app.state.global.overlays.is_active();
    let size = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(size);
    let content_area = chunks[0];
    let status_area = chunks[1];
    let user_display = app
        .state
        .global
        .me
        .as_ref()
        .map(|u| format!("{} ({})", u.nickname, u.username))
        .unwrap_or_else(|| "(未登录)".to_string());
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
        Screen::Main => {
            measurements.main = Some(MainLayoutMeasurements {
                memo_list_visible_rows: components::main::memo_list_visible_rows(
                    content_area,
                    &app.config.ui,
                ),
                sidebar_allowed_by_width: components::main::sidebar_allowed_by_width(
                    content_area.width,
                ),
            });
            let preview_focused = matches!(
                app.state.global.overlays.top(),
                Some(crate::app::Overlay::MemoPreview(_))
            );
            app.ui
                .main
                .memos_state
                .select(app.state.main.selected_memo_row);
            let tag_state = &mut app.ui.main.tag_state;
            let memos_state = &mut app.ui.main.memos_state;

            let main_vm = vm::MainVm {
                stats: app.state.main.stats.as_ref(),
                focus: app.state.main.focus,
                sidebar_visible: app.state.main.sidebar_visible,
                selected_tag: &app.state.main.selected_tag,
                memos: &app.state.main.memos,
                memo_total: app.state.main.memo_ids_all.len(),
            };
            components::main::draw(
                f,
                main_vm,
                tag_state,
                memos_state,
                components::main::DrawCtx {
                    area: content_area,
                    ui: &app.config.ui,
                    suppress_focus_highlight: preview_focused,
                },
            );
        }
        Screen::Editor => components::editor::draw(
            f,
            vm::EditorVm::new(&app.state),
            overlay_active,
            content_area,
            &mut app.ui.editor.textarea_cache,
            &app.config.ui,
            &app.config.keymap,
        ),
    }

    components::status_bar::draw(
        f,
        &app.state,
        status_area,
        &app.config.ui,
        &app.config.keymap,
        components::status_bar::StatusBarProps {
            user_display: &user_display,
            status: &app.state.global.status,
            tag_search_active: app.ui.main.tag_state.is_search_active(),
        },
    );

    // Handle palette overlay separately to avoid borrow issues
    if app.state.global.overlays.has_palette()
        && let Some(p) = app.state.global.overlays.palette_mut()
    {
        let bounds = f.area();
        let palette_area = palette_rect(bounds);
        let ec = &app.config.ui.overlay.expanded_clear;
        f.render_widget(
            ExpandedClear::new(Clear)
                .bounds(bounds)
                .expand(ec.top, ec.right, ec.bottom, ec.left),
            palette_area,
        );
        CommandPalette.render(bounds, f.buffer_mut(), p);
    }

    for overlay in app.state.global.overlays.iter() {
        match overlay {
            crate::app::Overlay::Help(h) => {
                let max_scroll = components::overlay::draw_help(
                    f,
                    vm::HelpVm::new(&app.state),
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
            crate::app::Overlay::Palette(_) => {
                // Palette is handled above
            }
            crate::app::Overlay::MemoPreview(p) => {
                let area = if p.fullscreen {
                    size
                } else {
                    centered_rect_max_width(&app.config.ui.memo_preview.centered, size)
                };
                let ec = &app.config.ui.overlay.expanded_clear;
                f.render_widget(
                    ExpandedClear::new(Clear)
                        .bounds(size)
                        .expand(ec.top, ec.right, ec.bottom, ec.left),
                    area,
                );
                let markdown = app
                    .state
                    .main
                    .memo_cache
                    .get(&p.memo_id)
                    .map(crate::app::App::preview_markdown_source);
                let empty_hint = if app.state.main.pending_open_overlay_preview == Some(p.memo_id) {
                    "加载中..."
                } else {
                    "暂无内容"
                };
                let padding = app.config.ui.markdown_preview.padding;
                let metrics = components::markdown_preview::measure(
                    area,
                    padding,
                    markdown.as_deref(),
                    empty_hint,
                );
                let visible = components::markdown_preview::visible_rows(area, padding);
                let max_scroll = metrics.total_rows.saturating_sub(visible);
                measurements.memo_preview_max_scroll = Some(max_scroll);
                let total = app.state.main.memo_ids_all.len();
                let position = app
                    .state
                    .main
                    .memo_ids_all
                    .iter()
                    .position(|&id| id == p.memo_id);
                let (position_text, has_prev, has_next) = position
                    .map(|idx| {
                        let position_text = if total > 0 {
                            Some(format!("{}/{}", idx + 1, total))
                        } else {
                            None
                        };
                        (position_text, idx > 0, idx + 1 < total)
                    })
                    .unwrap_or((None, false, false));
                let km = &app.config.keymap.overlay.memo_preview;
                let prev_key = km.prev_memo.display();
                let next_key = km.next_memo.display();
                let footer = match (has_prev, has_next) {
                    (true, true) => Some(format!(" {} 上一篇  {} 下一篇 ", prev_key, next_key)),
                    (true, false) => Some(format!(" {} 上一篇 ", prev_key)),
                    (false, true) => Some(format!(" {} 下一篇 ", next_key)),
                    (false, false) => None,
                };
                let created_at = app
                    .state
                    .main
                    .memo_cache
                    .get(&p.memo_id)
                    .map(|memo| memo.ct.as_str());
                let title = memo_preview_title(position_text.as_deref(), created_at, p.fullscreen);
                let scroll = p.scroll.min(max_scroll);
                let border_style = if matches!(
                    app.state.global.overlays.top(),
                    Some(crate::app::Overlay::MemoPreview(_))
                ) {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                };
                components::markdown_preview::draw(
                    f,
                    area,
                    components::markdown_preview::DrawArgs {
                        title: &title,
                        footer: footer.as_deref(),
                        border_style,
                        markdown: markdown.as_deref(),
                        empty_hint,
                        scroll,
                        padding,
                    },
                );
            }
        }
    }
    measurements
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
