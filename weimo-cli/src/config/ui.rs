use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub main: UiMainConfig,
    pub login: UiLoginConfig,
    pub register: UiRegisterConfig,
    pub command_dock: UiCommandDockConfig,
    pub workspace: UiWorkspaceConfig,
    pub editor: UiEditorConfig,
    pub overlay: UiOverlayConfig,
    pub memo_preview: UiMemoPreviewConfig,
    pub markdown_preview: UiMarkdownPreviewConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiMainConfig {
    pub sidebar_width: u16,
}

impl Default for UiMainConfig {
    fn default() -> Self {
        Self { sidebar_width: 30 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiLoginConfig {
    pub title_height: u16,
    pub form_height: u16,
}

impl Default for UiLoginConfig {
    fn default() -> Self {
        Self {
            title_height: 3,
            form_height: 9,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiRegisterConfig {
    pub title_height: u16,
    pub form_height: u16,
}

impl Default for UiRegisterConfig {
    fn default() -> Self {
        Self {
            title_height: 3,
            form_height: 11,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiCommandDockConfig {
    pub compact_max_width: u16,
    pub collapsed_height: u16,
    pub expanded_height: u16,
    pub compact_expanded_height: u16,
}

impl Default for UiCommandDockConfig {
    fn default() -> Self {
        Self {
            compact_max_width: 79,
            collapsed_height: 1,
            expanded_height: 7,
            compact_expanded_height: 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiWorkspaceConfig {
    pub preview_dock_min_width: u16,
    pub preview_dock_width_ratio: UiRatio,
}

impl Default for UiWorkspaceConfig {
    fn default() -> Self {
        Self {
            preview_dock_min_width: 120,
            preview_dock_width_ratio: UiRatio { num: 2, den: 5 },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiEditorConfig {
    pub overlay_width_ratio: UiRatio,
    pub overlay_height_ratio: UiRatio,
}

impl Default for UiEditorConfig {
    fn default() -> Self {
        Self {
            overlay_width_ratio: UiRatio { num: 4, den: 5 },
            overlay_height_ratio: UiRatio { num: 41, den: 50 },
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiOverlayConfig {
    pub help: UiHelpOverlayConfig,
    pub tag_picker: UiTagPickerOverlayConfig,
    pub confirm: UiConfirmOverlayConfig,
    pub expanded_clear: UiExpandedClearConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiHelpOverlayConfig {
    pub percent_x: u16,
    pub percent_y: u16,
    pub two_column_min_width: u16,
    pub two_column_min_height: u16,
    pub column_gap_width: u16,
}

impl Default for UiHelpOverlayConfig {
    fn default() -> Self {
        Self {
            percent_x: 78,
            percent_y: 78,
            two_column_min_width: 80,
            two_column_min_height: 8,
            column_gap_width: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiTagPickerOverlayConfig {
    pub percent_x: u16,
    pub percent_y: u16,
}

impl Default for UiTagPickerOverlayConfig {
    fn default() -> Self {
        Self {
            percent_x: 62,
            percent_y: 78,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiConfirmOverlayConfig {
    pub percent_x: u16,
    pub percent_y: u16,
    pub button_row_height: u16,
    pub button_left_percent: u16,
    pub button_gap_percent: u16,
    pub button_right_percent: u16,
}

impl Default for UiConfirmOverlayConfig {
    fn default() -> Self {
        Self {
            percent_x: 62,
            percent_y: 28,
            button_row_height: 3,
            button_left_percent: 48,
            button_gap_percent: 4,
            button_right_percent: 48,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiExpandedClearConfig {
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub left: u16,
}

impl Default for UiExpandedClearConfig {
    fn default() -> Self {
        Self {
            top: 1,
            right: 1,
            bottom: 2,
            left: 2,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiMemoPreviewConfig {
    pub centered: UiCenteredRectMaxWidthConfig,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct UiRatio {
    pub num: u16,
    pub den: u16,
}

impl Default for UiRatio {
    fn default() -> Self {
        Self { num: 2, den: 3 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiCenteredRectMaxWidthConfig {
    pub max_width: u16,
    pub max_width_ratio: UiRatio,
    pub height_percent: u16,
    pub max_height: u16,
    pub max_height_ratio: UiRatio,
}

impl Default for UiCenteredRectMaxWidthConfig {
    fn default() -> Self {
        Self {
            max_width: 80,
            max_width_ratio: UiRatio::default(),
            height_percent: 92,
            max_height: 30,
            max_height_ratio: UiRatio::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiMarkdownPreviewConfig {
    pub padding: u16,
}

impl Default for UiMarkdownPreviewConfig {
    fn default() -> Self {
        Self { padding: 2 }
    }
}
