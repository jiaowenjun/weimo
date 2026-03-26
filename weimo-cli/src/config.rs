use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use crossterm::event::{KeyCode, KeyModifiers};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::keymap::{KeyBindings, KeyChord, KeyCombo};

const DEFAULT_CONFIG_TOML: &str = include_str!("../config.toml");
const APP_DIR_NAME: &str = "weimo-cli";
const LEGACY_APP_DIR_NAME: &str = "weimo-tui";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub api: ApiConfig,
    pub ui: UiConfig,
    pub keymap: KeymapConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiConfig {
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub main: UiMainConfig,
    pub login: UiLoginConfig,
    pub register: UiRegisterConfig,
    pub status_bar: UiStatusBarConfig,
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
    pub stats_panel_height: u16,
}

impl Default for UiMainConfig {
    fn default() -> Self {
        Self {
            sidebar_width: 34,
            stats_panel_height: 5,
        }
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
pub struct UiStatusBarConfig {
    pub compact_max_width: u16,
    pub medium_max_width: u16,
    pub min_gap: u16,
}

impl Default for UiStatusBarConfig {
    fn default() -> Self {
        Self {
            compact_max_width: 79,
            medium_max_width: 119,
            min_gap: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UiCommandDockConfig {
    pub collapsed_height: u16,
    pub expanded_height: u16,
    pub compact_expanded_height: u16,
}

impl Default for UiCommandDockConfig {
    fn default() -> Self {
        Self {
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
            overlay_height_ratio: UiRatio {
                num: 41,
                den: 50,
            },
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiOverlayConfig {
    pub help: UiHelpOverlayConfig,
    pub tag_picker: UiTagPickerOverlayConfig,
    pub confirm: UiConfirmOverlayConfig,
    pub palette: UiPaletteOverlayConfig,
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
pub struct UiPaletteOverlayConfig {
    pub width: u16,
    pub height: u16,
}

impl Default for UiPaletteOverlayConfig {
    fn default() -> Self {
        Self {
            width: 78,
            height: 58,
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
        Self { padding: 1 }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapConfig {
    pub global: KeymapGlobal,
    pub overlay: KeymapOverlay,
    pub screen: KeymapScreen,
    pub main: KeymapMain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapGlobal {
    pub quit: KeyBindings,
    pub open_palette: KeyBindings,
    pub focus_command_dock: KeyBindings,
    pub toggle_help: KeyBindings,
}

impl Default for KeymapGlobal {
    fn default() -> Self {
        Self {
            quit: keys([chord(KeyCode::Char('c'), KeyModifiers::CONTROL)]),
            open_palette: keys([chord(KeyCode::Char('p'), KeyModifiers::CONTROL)]),
            focus_command_dock: keys([chord(KeyCode::Char('p'), KeyModifiers::CONTROL)]),
            toggle_help: keys([chord(KeyCode::Char('h'), KeyModifiers::CONTROL)]),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapOverlay {
    pub confirm: KeymapOverlayConfirm,
    pub help: KeymapOverlayHelp,
    pub palette: KeymapOverlayPalette,
    pub memo_preview: KeymapOverlayMemoPreview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapOverlayConfirm {
    pub yes: KeyBindings,
    pub no: KeyBindings,
}

impl Default for KeymapOverlayConfirm {
    fn default() -> Self {
        Self {
            yes: keys([chord(KeyCode::Enter, KeyModifiers::empty())]),
            no: keys([chord(KeyCode::Esc, KeyModifiers::empty())]),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapOverlayHelp {
    pub close: KeyBindings,
    pub scroll_up: KeyBindings,
    pub scroll_down: KeyBindings,
    pub page_up: KeyBindings,
    pub page_down: KeyBindings,
    pub scroll_top: KeyBindings,
    pub scroll_bottom: KeyBindings,
}

impl Default for KeymapOverlayHelp {
    fn default() -> Self {
        Self {
            close: keys([chord(KeyCode::Esc, KeyModifiers::empty())]),
            scroll_up: keys([chord(KeyCode::Char('k'), KeyModifiers::empty())]),
            scroll_down: keys([chord(KeyCode::Char('j'), KeyModifiers::empty())]),
            page_up: keys([chord(KeyCode::PageUp, KeyModifiers::empty())]),
            page_down: keys([chord(KeyCode::PageDown, KeyModifiers::empty())]),
            scroll_top: keys([chord(KeyCode::Char('g'), KeyModifiers::empty())]),
            scroll_bottom: keys([chord(KeyCode::Char('G'), KeyModifiers::empty())]),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapOverlayPalette {
    pub close: KeyBindings,
    pub accept: KeyBindings,
    pub up: KeyBindings,
    pub down: KeyBindings,
    pub backspace: KeyBindings,
}

impl Default for KeymapOverlayPalette {
    fn default() -> Self {
        Self {
            close: keys([chord(KeyCode::Esc, KeyModifiers::empty())]),
            accept: keys([chord(KeyCode::Enter, KeyModifiers::empty())]),
            up: keys([
                chord(KeyCode::Up, KeyModifiers::empty()),
                chord(KeyCode::BackTab, KeyModifiers::empty()),
            ]),
            down: keys([
                chord(KeyCode::Down, KeyModifiers::empty()),
                chord(KeyCode::Tab, KeyModifiers::empty()),
            ]),
            backspace: keys([chord(KeyCode::Backspace, KeyModifiers::empty())]),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapOverlayMemoPreview {
    pub close: KeyBindings,
    pub fullscreen: KeyBindings,
    pub new_memo: KeyBindings,
    pub edit_memo: KeyBindings,
    pub delete_memo: KeyBindings,
    pub refresh: KeyBindings,
    pub logout: KeyBindings,
    pub prev_memo: KeyBindings,
    pub next_memo: KeyBindings,
    pub scroll_up: KeyBindings,
    pub scroll_down: KeyBindings,
    pub page_up: KeyBindings,
    pub page_down: KeyBindings,
    pub scroll_top: KeyBindings,
    pub scroll_bottom: KeyBindings,
    pub jump_top: KeyBindings,
    pub jump_last_loaded: KeyBindings,
}

impl Default for KeymapOverlayMemoPreview {
    fn default() -> Self {
        Self {
            close: keys([chord(KeyCode::Esc, KeyModifiers::empty())]),
            fullscreen: keys([chord(KeyCode::Char('f'), KeyModifiers::empty())]),
            new_memo: keys([chord(KeyCode::Char('n'), KeyModifiers::empty())]),
            edit_memo: keys([chord(KeyCode::Char('e'), KeyModifiers::empty())]),
            delete_memo: keys([chord(KeyCode::Char('d'), KeyModifiers::empty())]),
            refresh: keys([chord(KeyCode::Char('r'), KeyModifiers::empty())]),
            logout: keys([chord(KeyCode::Char('L'), KeyModifiers::empty())]),
            prev_memo: keys([chord(KeyCode::Char('h'), KeyModifiers::empty())]),
            next_memo: keys([chord(KeyCode::Char('l'), KeyModifiers::empty())]),
            scroll_up: keys([chord(KeyCode::Char('k'), KeyModifiers::empty())]),
            scroll_down: keys([chord(KeyCode::Char('j'), KeyModifiers::empty())]),
            page_up: keys([chord(KeyCode::PageUp, KeyModifiers::empty())]),
            page_down: keys([chord(KeyCode::PageDown, KeyModifiers::empty())]),
            scroll_top: keys([chord(KeyCode::Home, KeyModifiers::empty())]),
            scroll_bottom: keys([chord(KeyCode::End, KeyModifiers::empty())]),
            jump_top: keys([seq([
                chord0(KeyCode::Char('g')),
                chord0(KeyCode::Char('g')),
            ])]),
            jump_last_loaded: keys([chord(KeyCode::Char('G'), KeyModifiers::empty())]),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapScreen {
    pub login: KeymapScreenLogin,
    pub register: KeymapScreenRegister,
    pub main: KeymapScreenMain,
    pub editor: KeymapScreenEditor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapScreenLogin {
    pub quit: KeyBindings,
    pub focus_next: KeyBindings,
    pub focus_prev: KeyBindings,
    pub submit: KeyBindings,
    pub clear_inputs: KeyBindings,
    pub clear_session: KeyBindings,
    pub go_register: KeyBindings,
}

impl Default for KeymapScreenLogin {
    fn default() -> Self {
        Self {
            quit: keys([chord(KeyCode::Char('q'), KeyModifiers::empty())]),
            focus_next: keys([chord(KeyCode::Tab, KeyModifiers::empty())]),
            focus_prev: keys([chord(KeyCode::BackTab, KeyModifiers::empty())]),
            submit: keys([chord(KeyCode::Enter, KeyModifiers::empty())]),
            clear_inputs: keys([chord(KeyCode::Char('r'), KeyModifiers::CONTROL)]),
            clear_session: keys([chord(KeyCode::Char('d'), KeyModifiers::CONTROL)]),
            go_register: keys([chord(KeyCode::Char('g'), KeyModifiers::CONTROL)]),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapScreenRegister {
    pub back_to_login: KeyBindings,
    pub focus_next: KeyBindings,
    pub focus_prev: KeyBindings,
    pub submit: KeyBindings,
}

impl Default for KeymapScreenRegister {
    fn default() -> Self {
        Self {
            back_to_login: keys([chord(KeyCode::Esc, KeyModifiers::empty())]),
            focus_next: keys([chord(KeyCode::Tab, KeyModifiers::empty())]),
            focus_prev: keys([chord(KeyCode::BackTab, KeyModifiers::empty())]),
            submit: keys([chord(KeyCode::Enter, KeyModifiers::empty())]),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapScreenMain {
    pub quit: KeyBindings,
    pub toggle_sidebar: KeyBindings,
    pub select_tag: KeyBindings,
    pub focus_memos: KeyBindings,
    pub toggle_focus: KeyBindings,
    pub toggle_focus_back: KeyBindings,
    pub refresh: KeyBindings,
    pub new_memo: KeyBindings,
    pub edit_memo: KeyBindings,
    pub delete_memo: KeyBindings,
    pub logout: KeyBindings,
}

impl Default for KeymapScreenMain {
    fn default() -> Self {
        Self {
            quit: keys([chord(KeyCode::Char('q'), KeyModifiers::empty())]),
            toggle_sidebar: keys([chord(KeyCode::Char('p'), KeyModifiers::empty())]),
            select_tag: keys([chord(KeyCode::Char('t'), KeyModifiers::empty())]),
            focus_memos: keys([chord(KeyCode::Esc, KeyModifiers::empty())]),
            toggle_focus: KeyBindings::default(),
            toggle_focus_back: KeyBindings::default(),
            refresh: keys([chord(KeyCode::Char('r'), KeyModifiers::empty())]),
            new_memo: keys([chord(KeyCode::Char('n'), KeyModifiers::empty())]),
            edit_memo: keys([chord(KeyCode::Char('e'), KeyModifiers::empty())]),
            delete_memo: keys([chord(KeyCode::Char('d'), KeyModifiers::empty())]),
            logout: keys([chord(KeyCode::Char('L'), KeyModifiers::empty())]),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapScreenEditor {
    pub exit_editor_normal: KeyBindings,
}

impl Default for KeymapScreenEditor {
    fn default() -> Self {
        Self {
            exit_editor_normal: keys([chord(KeyCode::Esc, KeyModifiers::empty())]),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapMain {
    pub memos: KeymapMainMemos,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeymapMainMemos {
    pub jump_top: KeyBindings,
    pub jump_bottom: KeyBindings,
    pub page_up: KeyBindings,
    pub page_down: KeyBindings,
    pub up: KeyBindings,
    pub down: KeyBindings,
    pub open_preview: KeyBindings,
    pub focus_tags: KeyBindings,
}

impl Default for KeymapMainMemos {
    fn default() -> Self {
        Self {
            jump_top: keys([seq([
                chord0(KeyCode::Char('g')),
                chord0(KeyCode::Char('g')),
            ])]),
            jump_bottom: keys([chord(KeyCode::Char('G'), KeyModifiers::empty())]),
            page_up: keys([chord(KeyCode::PageUp, KeyModifiers::empty())]),
            page_down: keys([chord(KeyCode::PageDown, KeyModifiers::empty())]),
            up: keys([chord(KeyCode::Char('k'), KeyModifiers::empty())]),
            down: keys([chord(KeyCode::Char('j'), KeyModifiers::empty())]),
            open_preview: keys([
                chord(KeyCode::Char(' '), KeyModifiers::empty()),
                chord(KeyCode::Enter, KeyModifiers::empty()),
            ]),
            focus_tags: KeyBindings::default(),
        }
    }
}

fn chord0(code: KeyCode) -> KeyChord {
    KeyChord {
        code,
        modifiers: KeyModifiers::empty(),
    }
}

fn chord(code: KeyCode, modifiers: KeyModifiers) -> KeyCombo {
    KeyCombo::Chord(KeyChord { code, modifiers })
}

fn seq<const N: usize>(items: [KeyChord; N]) -> KeyCombo {
    KeyCombo::Sequence(items.into_iter().collect())
}

fn keys<const N: usize>(items: [KeyCombo; N]) -> KeyBindings {
    KeyBindings(items.into_iter().collect())
}

pub fn load_or_init_config() -> Result<AppConfig> {
    let path = config_file()?;
    migrate_legacy_config_if_needed(&path)?;
    let data = match fs::read_to_string(&path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            write_default_config_file(&path, DEFAULT_CONFIG_TOML)?;
            return toml::from_str(DEFAULT_CONFIG_TOML)
                .map(normalize_legacy_config)
                .context("解析默认配置模板失败");
        }
        Err(e) => return Err(e).with_context(|| format!("读取配置文件失败: {}", path.display())),
    };
    toml::from_str::<AppConfig>(&data)
        .map(normalize_legacy_config)
        .with_context(|| format!("解析配置文件失败: {}", path.display()))
}

pub fn resolved_base_url(cfg: &AppConfig) -> Result<Url> {
    if let Ok(v) = env::var("WEIMO_API_BASE_URL")
        && !v.trim().is_empty()
    {
        return normalize_base_url(&v).context("WEIMO_API_BASE_URL 不是合法 URL");
    }
    if let Some(v) = cfg.api.base_url.as_deref()
        && !v.trim().is_empty()
    {
        return normalize_base_url(v).context("配置文件 api.base_url 不是合法 URL");
    }
    normalize_base_url("http://localhost:8000").context("默认 base_url 不是合法 URL")
}

#[allow(dead_code)]
pub fn base_url() -> Result<Url> {
    if let Ok(v) = env::var("WEIMO_API_BASE_URL")
        && !v.trim().is_empty()
    {
        return normalize_base_url(&v).context("WEIMO_API_BASE_URL 不是合法 URL");
    }

    let cfg = load_or_init_config()?;
    resolved_base_url(&cfg)
}

#[allow(dead_code)]
pub fn base_url_string() -> Result<String> {
    Ok(base_url()?.to_string())
}

#[allow(dead_code)]
pub fn config_file_path() -> Result<PathBuf> {
    config_file()
}

fn normalize_base_url(raw: &str) -> Result<Url> {
    let mut base_url = Url::parse(raw).context("不是合法 URL")?;
    if !base_url.as_str().ends_with('/') {
        base_url = Url::parse(&format!("{}/", base_url)).context("无法标准化 base url")?;
    }
    Ok(base_url)
}

fn normalize_legacy_config(cfg: AppConfig) -> AppConfig {
    normalize_legacy_focus_command_dock(normalize_legacy_focus_tags(
        normalize_legacy_focus_memos(normalize_legacy_toggle_help(
            normalize_legacy_stats_panel_height(cfg),
        )),
    ))
}

fn normalize_legacy_stats_panel_height(mut cfg: AppConfig) -> AppConfig {
    if cfg.ui.main.stats_panel_height == 3 {
        cfg.ui.main.stats_panel_height = 5;
    }
    cfg
}

fn normalize_legacy_toggle_help(mut cfg: AppConfig) -> AppConfig {
    let legacy_question_only = keys([chord(KeyCode::Char('?'), KeyModifiers::empty())]);
    let legacy_question_and_f1 = keys([
        chord(KeyCode::Char('?'), KeyModifiers::empty()),
        chord(KeyCode::F(1), KeyModifiers::empty()),
    ]);

    if cfg.keymap.global.toggle_help.0.as_slice() == legacy_question_only.0.as_slice()
        || cfg.keymap.global.toggle_help.0.as_slice() == legacy_question_and_f1.0.as_slice()
    {
        cfg.keymap.global.toggle_help = keys([chord(KeyCode::Char('h'), KeyModifiers::CONTROL)]);
    }

    cfg
}

fn normalize_legacy_focus_tags(mut cfg: AppConfig) -> AppConfig {
    let legacy_focus_tags = keys([chord(KeyCode::Esc, KeyModifiers::empty())]);

    if cfg.keymap.main.memos.focus_tags.0.as_slice() == legacy_focus_tags.0.as_slice() {
        cfg.keymap.main.memos.focus_tags = KeyBindings::default();
    }

    cfg
}

fn normalize_legacy_focus_memos(mut cfg: AppConfig) -> AppConfig {
    let legacy_focus_memos = keys([chord(KeyCode::Char('m'), KeyModifiers::empty())]);

    if cfg.keymap.screen.main.focus_memos.0.as_slice() == legacy_focus_memos.0.as_slice() {
        cfg.keymap.screen.main.focus_memos = keys([chord(KeyCode::Esc, KeyModifiers::empty())]);
    }

    cfg
}

fn normalize_legacy_focus_command_dock(mut cfg: AppConfig) -> AppConfig {
    let default = KeymapGlobal::default();
    if cfg.keymap.global.focus_command_dock.is_empty()
        || cfg.keymap.global.focus_command_dock.0.as_slice()
            == default.focus_command_dock.0.as_slice()
    {
        cfg.keymap.global.focus_command_dock = cfg.keymap.global.open_palette.clone();
    }
    cfg
}

fn config_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

fn legacy_config_file() -> Result<PathBuf> {
    Ok(legacy_config_dir()?.join("config.toml"))
}

fn config_dir() -> Result<PathBuf> {
    named_config_dir(APP_DIR_NAME)
}

fn legacy_config_dir() -> Result<PathBuf> {
    named_config_dir(LEGACY_APP_DIR_NAME)
}

fn named_config_dir(app_dir_name: &str) -> Result<PathBuf> {
    if let Ok(v) = env::var("XDG_CONFIG_HOME")
        && !v.trim().is_empty()
    {
        return Ok(PathBuf::from(v).join(app_dir_name));
    }
    let home = env::var("HOME").context("未设置 HOME 环境变量")?;
    Ok(PathBuf::from(home).join(".config").join(app_dir_name))
}

fn migrate_legacy_config_if_needed(path: &Path) -> Result<()> {
    if path.exists() {
        return Ok(());
    }

    let legacy_path = legacy_config_file()?;
    if !legacy_path.exists() {
        return Ok(());
    }

    let data = fs::read_to_string(&legacy_path)
        .with_context(|| format!("读取旧配置文件失败: {}", legacy_path.display()))?;
    write_default_config_file(path, &data)
}

fn write_default_config_file(path: &Path, data: &str) -> Result<()> {
    let parent = path
        .parent()
        .map(|p| p.to_path_buf())
        .context("无法获取配置文件目录")?;
    fs::create_dir_all(&parent)
        .with_context(|| format!("创建配置文件目录失败: {}", parent.display()))?;

    let tmp = path.with_extension("toml.tmp");

    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)
            .with_context(|| format!("打开临时配置文件失败: {}", tmp.display()))?;
        f.write_all(data.as_bytes())
            .with_context(|| format!("写入临时配置文件失败: {}", tmp.display()))?;
        f.sync_all()
            .with_context(|| format!("同步临时配置文件失败: {}", tmp.display()))?;
    }

    #[cfg(not(unix))]
    {
        fs::write(&tmp, data.as_bytes())
            .with_context(|| format!("写入临时配置文件失败: {}", tmp.display()))?;
    }

    fs::rename(&tmp, path).with_context(|| format!("替换配置文件失败: {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyEvent;
    use serial_test::serial;
    use tempfile::tempdir;

    use super::*;

    fn set_env(key: &str, value: Option<&str>) -> Option<String> {
        let prev = std::env::var(key).ok();
        match value {
            Some(v) => unsafe { std::env::set_var(key, v) },
            None => unsafe { std::env::remove_var(key) },
        }
        prev
    }

    fn restore_env(key: &str, prev: Option<String>) {
        match prev {
            Some(v) => unsafe { std::env::set_var(key, v) },
            None => unsafe { std::env::remove_var(key) },
        }
    }

    #[test]
    #[serial]
    fn config_file_prefers_xdg_config_home() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let got = config_file_path().unwrap();

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);

        assert_eq!(got, xdg.path().join(APP_DIR_NAME).join("config.toml"));
    }

    #[test]
    #[serial]
    fn load_or_init_creates_default_config_when_missing() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
        assert!(!path.exists());

        let cfg = load_or_init_config().unwrap();

        assert!(path.exists());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), DEFAULT_CONFIG_TOML);
        assert_eq!(cfg.ui.main.sidebar_width, 34);
        assert_eq!(cfg.ui.main.stats_panel_height, 5);
        assert_eq!(cfg.ui.overlay.tag_picker.percent_x, 62);
        assert_eq!(cfg.ui.memo_preview.centered.max_height, 30);
        assert_eq!(cfg.ui.markdown_preview.padding, 1);

        let text = std::fs::read_to_string(&path).unwrap();
        let v: toml::Value = toml::from_str(&text).unwrap();
        assert_eq!(
            v["ui"]["overlay"]["tag_picker"]["percent_x"].as_integer(),
            Some(62)
        );
        assert_eq!(
            v["ui"]["overlay"]["tag_picker"]["percent_y"].as_integer(),
            Some(78)
        );
        assert_eq!(
            v["keymap"]["screen"]["main"]["select_tag"]["default"].as_str(),
            Some("t")
        );
        assert_eq!(
            v["keymap"]["screen"]["main"]["toggle_sidebar"]["default"].as_str(),
            Some("p")
        );
        assert_eq!(
            v["keymap"]["overlay"]["confirm"]["yes"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["Enter"]
        );
        assert_eq!(
            v["keymap"]["overlay"]["confirm"]["no"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["Esc"]
        );
        assert_eq!(
            v["keymap"]["overlay"]["help"]["scroll_up"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["k"]
        );
        assert_eq!(
            v["keymap"]["overlay"]["help"]["scroll_top"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["g"]
        );
        assert_eq!(
            v["keymap"]["main"]["memos"]["up"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["k"]
        );
        assert_eq!(
            v["keymap"]["main"]["memos"]["jump_top"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["g g"]
        );
        assert_eq!(
            v["keymap"]["main"]["memos"]["open_preview"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml::Value::as_str)
                .collect::<Vec<_>>(),
            vec!["Space", "Enter"]
        );
        assert_eq!(
            v["ui"]["memo_preview"]["centered"]["max_width_ratio"]["num"].as_integer(),
            Some(2)
        );
        assert_eq!(
            v["ui"]["memo_preview"]["centered"]["max_width_ratio"]["den"].as_integer(),
            Some(3)
        );
        assert_eq!(
            v["ui"]["memo_preview"]["centered"]["max_height_ratio"]["num"].as_integer(),
            Some(2)
        );
        assert_eq!(
            v["ui"]["memo_preview"]["centered"]["max_height_ratio"]["den"].as_integer(),
            Some(3)
        );
        let cfg2: AppConfig = toml::from_str(&text).unwrap();
        assert_eq!(cfg2.ui.main.sidebar_width, 34);
        assert_eq!(cfg2.ui.main.stats_panel_height, 5);

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
    }

    #[test]
    #[serial]
    fn load_or_init_migrates_legacy_weimo_tui_config() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let legacy_path = xdg.path().join(LEGACY_APP_DIR_NAME).join("config.toml");
        std::fs::create_dir_all(legacy_path.parent().unwrap()).unwrap();
        std::fs::write(
            &legacy_path,
            r#"
[api]
base_url = "http://legacy.example.com"
"#,
        )
        .unwrap();

        let cfg = load_or_init_config().unwrap();
        let new_path = xdg.path().join(APP_DIR_NAME).join("config.toml");

        assert!(new_path.exists());
        assert_eq!(
            cfg.api.base_url.as_deref(),
            Some("http://legacy.example.com")
        );

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
    }

    #[test]
    fn default_keymap_prefers_vi_navigation_bindings() {
        let cfg = AppConfig::default();

        assert!(
            cfg.keymap
                .overlay
                .confirm
                .yes
                .matches_any_chord(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .overlay
                .confirm
                .yes
                .matches_any_chord(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE))
        );
        assert!(
            cfg.keymap
                .overlay
                .confirm
                .no
                .matches_any_chord(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .overlay
                .confirm
                .no
                .matches_any_chord(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE))
        );

        assert!(
            cfg.keymap
                .overlay
                .help
                .scroll_up
                .matches_any_chord(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .overlay
                .help
                .scroll_up
                .matches_any_chord(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE))
        );
        assert!(
            cfg.keymap
                .overlay
                .help
                .scroll_top
                .matches_any_chord(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .overlay
                .help
                .scroll_top
                .matches_any_chord(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE))
        );

        assert!(
            cfg.keymap
                .overlay
                .memo_preview
                .scroll_down
                .matches_any_chord(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .overlay
                .memo_preview
                .scroll_down
                .matches_any_chord(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        );

        assert!(
            cfg.keymap
                .main
                .memos
                .down
                .matches_any_chord(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .main
                .memos
                .down
                .matches_any_chord(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        );
        assert!(
            cfg.keymap
                .main
                .memos
                .jump_bottom
                .matches_any_chord(KeyEvent::new(KeyCode::Char('G'), KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .main
                .memos
                .jump_bottom
                .matches_any_chord(KeyEvent::new(KeyCode::End, KeyModifiers::NONE))
        );
        assert!(
            cfg.keymap
                .main
                .memos
                .open_preview
                .matches_any_chord(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE))
        );
        assert!(
            cfg.keymap
                .main
                .memos
                .open_preview
                .matches_any_chord(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        );
        assert_eq!(cfg.keymap.main.memos.jump_top.display(), "g g");
    }

    #[test]
    #[serial]
    fn load_or_init_merges_defaults_with_partial_file() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"
[ui.main]
sidebar_width = 40
"#,
        )
        .unwrap();

        let cfg = load_or_init_config().unwrap();
        assert_eq!(cfg.ui.main.sidebar_width, 40);
        assert_eq!(cfg.ui.main.stats_panel_height, 5);
        assert_eq!(cfg.ui.login.form_height, 9);

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
    }

    #[test]
    #[serial]
    fn load_or_init_ignores_removed_current_tag_height_and_normalizes_compact_stats_height() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"
[ui.main]
current_tag_panel_height = 5
stats_panel_height = 3
"#,
        )
        .unwrap();

        let cfg = load_or_init_config().unwrap();
        assert_eq!(cfg.ui.main.stats_panel_height, 5);
        assert_eq!(cfg.ui.main.sidebar_width, 34);

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
    }

    #[test]
    #[serial]
    fn load_or_init_normalizes_legacy_help_binding_to_ctrl_h() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"
[keymap.global]
toggle_help = { default = "?" }
"#,
        )
        .unwrap();

        let cfg = load_or_init_config().unwrap();
        assert!(
            cfg.keymap
                .global
                .toggle_help
                .matches_any_chord(KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL))
        );
        assert!(
            !cfg.keymap
                .global
                .toggle_help
                .matches_any_chord(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE))
        );

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
    }

    #[test]
    #[serial]
    fn load_or_init_removes_legacy_memo_focus_tags_escape_binding() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"
[keymap.main.memos]
focus_tags = { default = "Esc" }
"#,
        )
        .unwrap();

        let cfg = load_or_init_config().unwrap();
        assert!(cfg.keymap.main.memos.focus_tags.is_empty());
        assert!(
            !cfg.keymap
                .main
                .memos
                .focus_tags
                .matches_any_chord(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        );

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
    }

    #[test]
    #[serial]
    fn load_or_init_normalizes_legacy_focus_memos_binding_to_esc() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"
[keymap.screen.main]
focus_memos = { default = "m" }
"#,
        )
        .unwrap();

        let cfg = load_or_init_config().unwrap();
        assert!(
            cfg.keymap
                .screen
                .main
                .focus_memos
                .matches_any_chord(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        );
        assert!(
            !cfg.keymap
                .screen
                .main
                .focus_memos
                .matches_any_chord(KeyEvent::new(KeyCode::Char('m'), KeyModifiers::NONE))
        );

        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
    }

    #[test]
    #[serial]
    fn resolved_base_url_env_overrides_config_file_value() {
        let prev = set_env("WEIMO_API_BASE_URL", Some("http://env.example.com"));
        let cfg = AppConfig {
            api: ApiConfig {
                base_url: Some("http://file.example.com".to_string()),
            },
            ui: UiConfig::default(),
            keymap: KeymapConfig::default(),
        };
        let got = resolved_base_url(&cfg).unwrap().to_string();
        restore_env("WEIMO_API_BASE_URL", prev);
        assert_eq!(got, "http://env.example.com/");
    }

    #[test]
    #[serial]
    fn base_url_uses_default_when_env_missing() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let prev = set_env("WEIMO_API_BASE_URL", None);
        let got = base_url().unwrap().to_string();
        restore_env("WEIMO_API_BASE_URL", prev);
        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
        assert_eq!(got, "http://localhost:8000/");
        assert_eq!(
            std::fs::read_to_string(xdg.path().join(APP_DIR_NAME).join("config.toml")).unwrap(),
            DEFAULT_CONFIG_TOML
        );
    }

    #[test]
    #[serial]
    fn base_url_normalizes_trailing_slash() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let prev = set_env("WEIMO_API_BASE_URL", Some("http://example.com"));
        let got = base_url().unwrap().to_string();
        restore_env("WEIMO_API_BASE_URL", prev);
        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
        assert_eq!(got, "http://example.com/");
    }

    #[test]
    #[serial]
    fn base_url_rejects_invalid_url() {
        let xdg = tempdir().unwrap();
        let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
        let prev_home = set_env("HOME", Some("/nope"));

        let prev = set_env("WEIMO_API_BASE_URL", Some("http://[::1"));
        let err = base_url().unwrap_err().to_string();
        restore_env("WEIMO_API_BASE_URL", prev);
        restore_env("XDG_CONFIG_HOME", prev_xdg);
        restore_env("HOME", prev_home);
        assert!(err.contains("WEIMO_API_BASE_URL 不是合法 URL"));
    }
}
