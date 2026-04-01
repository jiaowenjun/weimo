use ratatui::layout::{Constraint, Direction, Layout, Rect};

use crate::application::RenderFeedback;
use crate::config::{UiCenteredRectMaxWidthConfig, UiConfig};

use super::components;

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

pub(crate) fn measure_main_layout(content_area: Rect, ui: &UiConfig) -> MainLayoutMeasurements {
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

pub(super) fn preview_dock_width(content_area: Rect, ui: &UiConfig) -> u16 {
    let ratio = ui.workspace.preview_dock_width_ratio;
    let den = ratio.den.max(1) as u32;
    let num = ratio.num as u32;
    (((content_area.width as u32) * num) / den).max(28) as u16
}

pub(super) fn editor_overlay_area(content_area: Rect, ui: &UiConfig) -> Rect {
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

pub(super) fn memo_preview_area(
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

pub(super) fn centered_rect_max_width(cfg: &UiCenteredRectMaxWidthConfig, bounds: Rect) -> Rect {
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
    use ratatui::layout::Rect;

    use crate::config::UiCenteredRectMaxWidthConfig;

    use super::{centered_rect_max_width, memo_preview_area};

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
