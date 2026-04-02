use serde::Deserialize;
use std::{collections::BTreeMap, env, fs, io::Write, path::PathBuf, sync::OnceLock};

static CONFIG_TOML: OnceLock<ConfigToml> = OnceLock::new();
static DEFAULT_CONFIG_TOML_TEXT: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/config.toml"));
static DEFAULT_CONFIG_TOML: OnceLock<ConfigToml> = OnceLock::new();

fn default_config_toml() -> &'static ConfigToml {
    DEFAULT_CONFIG_TOML.get_or_init(|| match toml::from_str(DEFAULT_CONFIG_TOML_TEXT) {
        Ok(value) => value,
        Err(err) => {
            tracing::warn!(error = %err, "failed to parse built-in default config.toml; falling back to empty config");
            ConfigToml::default()
        }
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct ConfigToml {
    #[serde(default)]
    pub style: BTreeMap<String, crate::tui::ratatui_md::style::config::StyleOverride>,
    #[serde(default)]
    pub render: RenderToml,
    #[serde(default)]
    pub parse: ParseToml,
    #[serde(default, rename = "fenced-code-highlight")]
    pub fenced_code_highlight: HighlightToml,
}

impl ConfigToml {
    fn load_default() -> Self {
        let candidates = default_config_toml_paths();
        let base = default_config_toml().clone();

        match Self::load_from_paths_with_status(&candidates) {
            ConfigLoadOutcome::Loaded(value) => {
                let mut value = *value;
                let mut style = base.style.clone();
                style.extend(value.style);
                value.style = style;
                value
            }
            ConfigLoadOutcome::FallbackDefault => base,
            ConfigLoadOutcome::NoConfigFound => {
                let _ = try_create_default_user_config_toml();
                base
            }
        }
    }

    fn load_from_paths_with_status(paths: &[PathBuf]) -> ConfigLoadOutcome {
        for path in paths {
            let config_text = match fs::read_to_string(path) {
                Ok(text) => text,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(err) => {
                    tracing::warn!(path = %path.display(), error = %err, "failed to read config.toml; falling back to defaults");
                    return ConfigLoadOutcome::FallbackDefault;
                }
            };

            return match toml::from_str(&config_text) {
                Ok(value) => ConfigLoadOutcome::Loaded(Box::new(value)),
                Err(err) => {
                    tracing::warn!(path = %path.display(), error = %err, "failed to parse config.toml; falling back to defaults");
                    ConfigLoadOutcome::FallbackDefault
                }
            };
        }

        ConfigLoadOutcome::NoConfigFound
    }
}

enum ConfigLoadOutcome {
    Loaded(Box<ConfigToml>),
    NoConfigFound,
    FallbackDefault,
}

pub(crate) fn config_toml() -> &'static ConfigToml {
    CONFIG_TOML.get_or_init(ConfigToml::load_default)
}

pub(crate) fn default_config_toml_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();

    if let Some(xdg_config_home) = env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
    {
        out.push(xdg_config_home.join("ratatui-md").join("config.toml"));
    }

    if let Some(home) = env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
    {
        out.push(home.join(".config").join("ratatui-md").join("config.toml"));
    }

    out.push(PathBuf::from("config.toml"));
    out.dedup();
    out
}

fn try_create_default_user_config_toml() -> bool {
    let Some(home) = env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
    else {
        return false;
    };

    let path = home.join(".config").join("ratatui-md").join("config.toml");

    let parent = match path.parent() {
        Some(parent) => parent,
        None => return false,
    };

    match fs::metadata(&path) {
        Ok(_) => return false,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => {
            tracing::warn!(path = %path.display(), error = %err, "failed to stat user config.toml; falling back to defaults");
            return false;
        }
    }

    if let Err(err) = fs::create_dir_all(parent) {
        tracing::warn!(path = %parent.display(), error = %err, "failed to create config directory; falling back to defaults");
        return false;
    }

    let mut file = match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => return false,
        Err(err) => {
            tracing::warn!(path = %path.display(), error = %err, "failed to create user config.toml; falling back to defaults");
            return false;
        }
    };

    if let Err(err) = file.write_all(DEFAULT_CONFIG_TOML_TEXT.as_bytes()) {
        tracing::warn!(path = %path.display(), error = %err, "failed to write user config.toml; falling back to defaults");
        let _ = fs::remove_file(&path);
        return false;
    }
    if let Err(err) = file.sync_all() {
        tracing::warn!(path = %path.display(), error = %err, "failed to sync user config.toml; falling back to defaults");
        let _ = fs::remove_file(&path);
        return false;
    }

    true
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderToml {
    pub link: Option<RenderLinkToml>,
    pub heading: Option<RenderHeadingToml>,
    pub task_list: Option<RenderTaskListToml>,
    pub blockquote: Option<RenderBlockquoteToml>,
    pub rule: Option<RenderRuleToml>,
    pub metadata: Option<RenderMetadataToml>,
    pub code: Option<RenderCodeToml>,
    pub list: Option<RenderListToml>,
    pub table: Option<RenderTableToml>,
    pub footnote: Option<RenderFootnoteToml>,
    pub definition_list: Option<RenderDefinitionListToml>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderLinkToml {
    pub append_url: Option<bool>,
    pub url_format: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderHeadingToml {
    pub show_prefix: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderTaskListToml {
    pub marker_style: Option<String>,
    pub replace_bullet: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderBlockquoteToml {
    pub prefix: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderRuleToml {
    pub text: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderMetadataToml {
    pub fence: Option<String>,
    pub blank_line_after_open: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderCodeToml {
    pub fence: Option<String>,
    pub show_language: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderListToml {
    pub indent_width: Option<u16>,
    pub bullet: Option<String>,
    pub preserve_input_marker: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderTableToml {
    pub charset: Option<String>,
    pub cell_padding: Option<u16>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderFootnoteToml {
    pub reference_format: Option<String>,
    pub definition_format: Option<String>,
    pub indent: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RenderDefinitionListToml {
    pub indent: Option<String>,
}

static RESOLVED_RENDER_CONFIG: OnceLock<ResolvedRenderConfig> = OnceLock::new();

#[derive(Debug, Clone, Copy)]
pub(crate) struct TableChars {
    pub top_left: char,
    pub top_mid: char,
    pub top_right: char,
    pub mid_left: char,
    pub mid_mid: char,
    pub mid_right: char,
    pub bottom_left: char,
    pub bottom_mid: char,
    pub bottom_right: char,
    pub horizontal: char,
    pub vertical: char,
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedRenderConfig {
    pub blockquote_prefix: String,
    pub rule_text: String,
    pub metadata_fence: String,
    pub metadata_blank_line_after_open: bool,
    #[allow(dead_code)] // 解析自 TOML；实际绘制走 stylesheet，字段保留用于配置对齐与后续扩展
    pub code_fence: String,
    pub code_show_language: bool,
    pub list_indent_width: u16,
    pub list_bullet: String,
    pub list_preserve_input_marker: bool,
    pub table_cell_padding: u16,
    pub table_chars: TableChars,
    pub link_url_format: String,
    pub footnote_reference_format: String,
    pub footnote_definition_format: String,
    pub footnote_indent: String,
    pub definition_list_indent: String,
}

pub(crate) fn resolved_render_config() -> &'static ResolvedRenderConfig {
    RESOLVED_RENDER_CONFIG.get_or_init(ResolvedRenderConfig::load_default)
}

impl ResolvedRenderConfig {
    fn load_default() -> Self {
        Self::from_toml(config_toml())
    }

    fn from_toml(cfg: &ConfigToml) -> Self {
        let blockquote_prefix = cfg
            .render
            .blockquote
            .as_ref()
            .and_then(|v| v.prefix.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| ">".to_owned());

        let rule_text = cfg
            .render
            .rule
            .as_ref()
            .and_then(|v| v.text.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "---".to_owned());

        let metadata_fence = cfg
            .render
            .metadata
            .as_ref()
            .and_then(|v| v.fence.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "---".to_owned());

        let metadata_blank_line_after_open = cfg
            .render
            .metadata
            .as_ref()
            .and_then(|v| v.blank_line_after_open)
            .unwrap_or(true);

        let code_fence = cfg
            .render
            .code
            .as_ref()
            .and_then(|v| v.fence.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "```".to_owned());

        let code_show_language = cfg
            .render
            .code
            .as_ref()
            .and_then(|v| v.show_language)
            .unwrap_or(true);

        let list_indent_width = cfg
            .render
            .list
            .as_ref()
            .and_then(|v| v.indent_width)
            .unwrap_or(4);

        let list_bullet = cfg
            .render
            .list
            .as_ref()
            .and_then(|v| v.bullet.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "•".to_owned());

        let list_preserve_input_marker = cfg
            .render
            .list
            .as_ref()
            .and_then(|v| v.preserve_input_marker)
            .unwrap_or(false);

        let table_charset = cfg
            .render
            .table
            .as_ref()
            .and_then(|v| v.charset.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "box_drawing".to_owned());

        let table_cell_padding = cfg
            .render
            .table
            .as_ref()
            .and_then(|v| v.cell_padding)
            .unwrap_or(1);

        let table_chars = table_chars_for_charset(&table_charset);

        let link_url_format = cfg
            .render
            .link
            .as_ref()
            .and_then(|v| v.url_format.clone())
            .filter(|v| v.contains("{url}"))
            .unwrap_or_else(|| " ({url})".to_owned());

        let footnote_reference_format = cfg
            .render
            .footnote
            .as_ref()
            .and_then(|v| v.reference_format.clone())
            .filter(|v| v.contains("{label}"))
            .unwrap_or_else(|| "[^{label}]".to_owned());

        let footnote_definition_format = cfg
            .render
            .footnote
            .as_ref()
            .and_then(|v| v.definition_format.clone())
            .filter(|v| v.contains("{label}"))
            .unwrap_or_else(|| "[^{label}]: ".to_owned());

        let footnote_indent = cfg
            .render
            .footnote
            .as_ref()
            .and_then(|v| v.indent.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "   ".to_owned());

        let definition_list_indent = cfg
            .render
            .definition_list
            .as_ref()
            .and_then(|v| v.indent.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "   ".to_owned());

        Self {
            blockquote_prefix,
            rule_text,
            metadata_fence,
            metadata_blank_line_after_open,
            code_fence,
            code_show_language,
            list_indent_width,
            list_bullet,
            list_preserve_input_marker,
            table_cell_padding,
            table_chars,
            link_url_format,
            footnote_reference_format,
            footnote_definition_format,
            footnote_indent,
            definition_list_indent,
        }
    }
}

fn table_chars_for_charset(charset: &str) -> TableChars {
    match charset {
        "ascii" => TableChars {
            top_left: '+',
            top_mid: '+',
            top_right: '+',
            mid_left: '+',
            mid_mid: '+',
            mid_right: '+',
            bottom_left: '+',
            bottom_mid: '+',
            bottom_right: '+',
            horizontal: '-',
            vertical: '|',
        },
        "rounded" | "rounded_box_drawing" => TableChars {
            top_left: '╭',
            top_mid: '┬',
            top_right: '╮',
            mid_left: '├',
            mid_mid: '┼',
            mid_right: '┤',
            bottom_left: '╰',
            bottom_mid: '┴',
            bottom_right: '╯',
            horizontal: '─',
            vertical: '│',
        },
        _ => TableChars {
            top_left: '┌',
            top_mid: '┬',
            top_right: '┐',
            mid_left: '├',
            mid_mid: '┼',
            mid_right: '┤',
            bottom_left: '└',
            bottom_mid: '┴',
            bottom_right: '┘',
            horizontal: '─',
            vertical: '│',
        },
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct ParseToml {
    pub enable: Option<Vec<String>>,
    pub disable: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct HighlightToml {
    pub theme: Option<String>,
    pub theme_fallback: Option<Vec<String>>,
    pub language_alias: Option<BTreeMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::sync::{Mutex, OnceLock};

    static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    fn with_env_vars(xdg_config_home: Option<OsString>, home: Option<OsString>, f: impl FnOnce()) {
        let lock = ENV_LOCK.get_or_init(|| Mutex::new(()));
        let _guard = lock.lock().unwrap();

        let old_xdg_config_home = std::env::var_os("XDG_CONFIG_HOME");
        let old_home = std::env::var_os("HOME");

        match xdg_config_home {
            Some(value) => unsafe { std::env::set_var("XDG_CONFIG_HOME", value) },
            None => unsafe { std::env::remove_var("XDG_CONFIG_HOME") },
        }
        match home {
            Some(value) => unsafe { std::env::set_var("HOME", value) },
            None => unsafe { std::env::remove_var("HOME") },
        }

        f();

        match old_xdg_config_home {
            Some(value) => unsafe { std::env::set_var("XDG_CONFIG_HOME", value) },
            None => unsafe { std::env::remove_var("XDG_CONFIG_HOME") },
        }
        match old_home {
            Some(value) => unsafe { std::env::set_var("HOME", value) },
            None => unsafe { std::env::remove_var("HOME") },
        }
    }

    fn unique_temp_path(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        path.push(format!(
            "ratatui-md-{}-{}-{}.toml",
            name,
            std::process::id(),
            nanos
        ));
        path
    }

    fn unique_temp_dir(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        path.push(format!(
            "ratatui-md-{}-{}-{}",
            name,
            std::process::id(),
            nanos
        ));
        path
    }

    fn with_current_dir(dir: &std::path::Path, f: impl FnOnce()) {
        let old = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir).unwrap();
        f();
        std::env::set_current_dir(old).unwrap();
    }

    #[test]
    fn table_chars_rounded_charset() {
        let chars = table_chars_for_charset("rounded");
        assert_eq!(chars.top_left, '╭');
        assert_eq!(chars.top_right, '╮');
        assert_eq!(chars.bottom_left, '╰');
        assert_eq!(chars.bottom_right, '╯');
        assert_eq!(chars.horizontal, '─');
        assert_eq!(chars.vertical, '│');
        assert_eq!(chars.top_mid, '┬');
        assert_eq!(chars.mid_mid, '┼');
        assert_eq!(chars.bottom_mid, '┴');
    }

    #[test]
    fn default_config_toml_paths_with_xdg_and_home() {
        let xdg = std::env::temp_dir().join("ratatui-md-test-xdg-config");
        let home = std::env::temp_dir().join("ratatui-md-test-home");

        with_env_vars(Some(xdg.clone().into()), Some(home.clone().into()), || {
            let paths = default_config_toml_paths();
            assert!(paths.contains(&xdg.join("ratatui-md").join("config.toml")));
            assert!(paths.contains(&home.join(".config").join("ratatui-md").join("config.toml")));
            assert!(paths.contains(&PathBuf::from("config.toml")));
        });
    }

    #[test]
    fn default_config_toml_paths_without_xdg_and_home() {
        with_env_vars(None, None, || {
            let paths = default_config_toml_paths();
            assert_eq!(paths, vec![PathBuf::from("config.toml")]);
        });
    }

    #[test]
    fn creates_default_user_config_when_missing_everywhere() {
        let home = unique_temp_dir("home");
        let cwd = unique_temp_dir("cwd");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&cwd).unwrap();

        let config_path = home.join(".config").join("ratatui-md").join("config.toml");

        with_env_vars(None, Some(home.clone().into()), || {
            with_current_dir(&cwd, || {
                assert!(!config_path.exists());
                let cfg = ConfigToml::load_default();
                assert!(config_path.exists());
                assert_eq!(
                    fs::read_to_string(&config_path).unwrap(),
                    DEFAULT_CONFIG_TOML_TEXT
                );
                assert_eq!(
                    cfg.render.link.as_ref().and_then(|v| v.append_url),
                    Some(true)
                );
            });
        });

        let _ = fs::remove_dir_all(&home);
        let _ = fs::remove_dir_all(&cwd);
    }

    #[test]
    fn load_default_merges_style_with_built_in_defaults() {
        let xdg = unique_temp_dir("xdg");
        let cwd = unique_temp_dir("cwd");
        fs::create_dir_all(&xdg).unwrap();
        fs::create_dir_all(&cwd).unwrap();

        let config_path = xdg.join("ratatui-md").join("config.toml");
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        fs::write(
            &config_path,
            r#"
[style]
code_fence = { fg = "red" }
"#,
        )
        .unwrap();

        with_env_vars(Some(xdg.clone().into()), None, || {
            with_current_dir(&cwd, || {
                let cfg = ConfigToml::load_default();
                assert!(cfg.style.contains_key("heading_1"));
                assert_eq!(
                    cfg.style.get("code_fence").and_then(|v| v.fg.as_deref()),
                    Some("red")
                );
            });
        });

        let _ = fs::remove_dir_all(&xdg);
        let _ = fs::remove_dir_all(&cwd);
    }

    #[test]
    fn parses_render_and_parse_sections() {
        let path = unique_temp_path("config-sections");
        fs::write(
            &path,
            r#"
[render.link]
append_url = false

[parse]
disable = ["math"]
"#,
        )
        .unwrap();

        let cfg = match ConfigToml::load_from_paths_with_status(&[path.clone()]) {
            ConfigLoadOutcome::Loaded(cfg) => *cfg,
            _ => panic!("expected ConfigLoadOutcome::Loaded"),
        };
        let _ = fs::remove_file(&path);

        assert_eq!(cfg.render.link.unwrap().append_url, Some(false));
        assert_eq!(cfg.parse.disable.unwrap(), vec!["math"]);
    }

    #[test]
    fn resolved_render_config_defaults_and_overrides() {
        let cfg: ConfigToml = toml::from_str(
            r#"
[render.list]
indent_width = 2
bullet = "*"

[render.table]
charset = "ascii"
cell_padding = 0
"#,
        )
        .unwrap();

        let resolved = ResolvedRenderConfig::from_toml(&cfg);
        assert_eq!(resolved.list_indent_width, 2);
        assert_eq!(resolved.list_bullet, "*");
        assert_eq!(resolved.table_chars.horizontal, '-');
        assert_eq!(resolved.table_chars.vertical, '|');
        assert_eq!(resolved.table_cell_padding, 0);
    }
}
