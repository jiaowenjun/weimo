use std::fs;
use std::path::{Path, PathBuf};

use crate::tui::ratatui_vi::vi::{Modifiers, ViKey, ViKeyCode};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Config {
    #[serde(default)]
    pub editor: EditorConfig,
    #[serde(default)]
    pub tui: Option<TuiConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            editor: EditorConfig::default(),
            tui: Some(TuiConfig::default()),
        }
    }
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let content = fs::read_to_string(path)?;
        let cfg = toml::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(cfg)
    }

    pub fn default_path() -> std::io::Result<PathBuf> {
        let base = if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            PathBuf::from(xdg)
        } else {
            let home = std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .ok_or_else(|| {
                    std::io::Error::new(std::io::ErrorKind::NotFound, "HOME/USERPROFILE not set")
                })?;
            PathBuf::from(home).join(".config")
        };
        Ok(base.join("ratatui-vi").join("config.toml"))
    }

    pub fn ensure_default_file() -> std::io::Result<PathBuf> {
        const DEFAULT_CONFIG_TOML: &str =
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/config.toml"));

        let path = Self::default_path()?;
        if path.exists() {
            return Ok(path);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, DEFAULT_CONFIG_TOML)?;
        Ok(path)
    }

    pub fn load_default() -> std::io::Result<Self> {
        let path = Self::ensure_default_file()?;
        Self::load(path)
    }

    pub fn to_toml_pretty(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub fn save_pretty(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let content = self.to_toml_pretty().map_err(std::io::Error::other)?;
        fs::write(path, content)
    }

    pub fn save_default_if_missing(path: impl AsRef<Path>) -> std::io::Result<()> {
        let path = path.as_ref();
        if path.exists() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Config::default().save_pretty(path)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub struct EditorConfig {
    #[serde(default)]
    pub shortcuts: EditorShortcuts,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EditorShortcuts {
    #[serde(default = "default_save_key")]
    pub save: KeyChordByPlatform,
    #[serde(default = "default_format_key")]
    pub format: KeyChordByPlatform,
}

fn default_save_key() -> KeyChordByPlatform {
    KeyChordByPlatform {
        default: KeyChord::ctrl_char('s'),
        macos: Some(KeyChord::meta_char('s')),
        windows: None,
        linux: None,
    }
}

fn default_format_key() -> KeyChordByPlatform {
    KeyChordByPlatform {
        default: KeyChord::ctrl_char('f'),
        macos: None,
        windows: None,
        linux: None,
    }
}

impl Default for EditorShortcuts {
    fn default() -> Self {
        Self {
            save: default_save_key(),
            format: default_format_key(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct KeyChordByPlatform {
    pub default: KeyChord,
    #[serde(default)]
    pub macos: Option<KeyChord>,
    #[serde(default)]
    pub windows: Option<KeyChord>,
    #[serde(default)]
    pub linux: Option<KeyChord>,
}

impl KeyChordByPlatform {
    pub fn resolve_for_current_platform(&self) -> &KeyChord {
        if cfg!(target_os = "macos") {
            self.macos.as_ref().unwrap_or(&self.default)
        } else if cfg!(windows) {
            self.windows.as_ref().unwrap_or(&self.default)
        } else if cfg!(target_os = "linux") {
            self.linux.as_ref().unwrap_or(&self.default)
        } else {
            &self.default
        }
    }

    pub fn matches_current_platform(&self, key: ViKey) -> bool {
        self.resolve_for_current_platform().matches(key)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyChord {
    pub key: ViKey,
}

impl KeyChord {
    pub fn ctrl_char(c: char) -> Self {
        Self {
            key: ViKey {
                code: ViKeyCode::Char(c),
                modifiers: Modifiers {
                    ctrl: true,
                    alt: false,
                    meta: false,
                },
            },
        }
    }

    pub fn meta_char(c: char) -> Self {
        Self {
            key: ViKey {
                code: ViKeyCode::Char(c),
                modifiers: Modifiers {
                    ctrl: false,
                    alt: false,
                    meta: true,
                },
            },
        }
    }

    pub fn matches(&self, key: ViKey) -> bool {
        self.key == key
    }
}

impl serde::Serialize for KeyChord {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s: String = (*self).into();
        serializer.serialize_str(&s)
    }
}

impl<'de> serde::Deserialize<'de> for KeyChord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        KeyChord::try_from(s).map_err(serde::de::Error::custom)
    }
}

impl From<KeyChord> for String {
    fn from(value: KeyChord) -> Self {
        let mut parts: Vec<String> = Vec::new();
        if value.key.modifiers.ctrl {
            parts.push(String::from("C"));
        }
        if value.key.modifiers.alt {
            parts.push(String::from("A"));
        }
        if value.key.modifiers.meta {
            parts.push(String::from("D"));
        }

        let base = match value.key.code {
            ViKeyCode::Char(c) => {
                if c == ' ' {
                    String::from("Space")
                } else {
                    c.to_string()
                }
            }
            ViKeyCode::Enter => String::from("Enter"),
            ViKeyCode::Esc => String::from("Esc"),
            ViKeyCode::Backspace => String::from("Backspace"),
            ViKeyCode::Delete => String::from("Delete"),
            ViKeyCode::Left => String::from("Left"),
            ViKeyCode::Right => String::from("Right"),
            ViKeyCode::Up => String::from("Up"),
            ViKeyCode::Down => String::from("Down"),
            ViKeyCode::Home => String::from("Home"),
            ViKeyCode::End => String::from("End"),
            ViKeyCode::Unknown => String::from("Unknown"),
        };

        if parts.is_empty() && matches!(value.key.code, ViKeyCode::Char(c) if c != ' ') {
            return base;
        }

        parts.push(base);
        format!("<{}>", parts.join("-"))
    }
}

impl TryFrom<String> for KeyChord {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        parse_key_chord(value.as_str())
    }
}

fn parse_key_chord(s: &str) -> Result<KeyChord, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err(String::from("empty key chord"));
    }

    if let Some(c) = parse_plain_char(s) {
        return Ok(KeyChord {
            key: ViKey {
                code: ViKeyCode::Char(c),
                modifiers: Modifiers::default(),
            },
        });
    }

    if !(s.starts_with('<') && s.ends_with('>')) {
        return Err(format!("invalid key chord: {}", s));
    }

    let inner = &s[1..s.len() - 1];
    let mut ctrl = false;
    let mut alt = false;
    let mut meta = false;
    let mut base: Option<&str> = None;
    for part in inner.split('-').filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "c" | "ctrl" => ctrl = true,
            "a" | "alt" => alt = true,
            "d" | "cmd" | "command" | "super" | "meta" => meta = true,
            _ => base = Some(part),
        }
    }
    let Some(base) = base else {
        return Err(format!("invalid key chord: {}", s));
    };

    let code = parse_key_code(base)?;
    Ok(KeyChord {
        key: ViKey {
            code,
            modifiers: Modifiers { ctrl, alt, meta },
        },
    })
}

fn parse_plain_char(s: &str) -> Option<char> {
    let mut it = s.chars();
    let c = it.next()?;
    if it.next().is_some() {
        return None;
    }
    Some(c)
}

fn parse_key_code(s: &str) -> Result<ViKeyCode, String> {
    if let Some(c) = parse_plain_char(s) {
        return Ok(ViKeyCode::Char(c));
    }
    match s.to_ascii_lowercase().as_str() {
        "space" => Ok(ViKeyCode::Char(' ')),
        "enter" => Ok(ViKeyCode::Enter),
        "esc" => Ok(ViKeyCode::Esc),
        "backspace" => Ok(ViKeyCode::Backspace),
        "delete" => Ok(ViKeyCode::Delete),
        "left" => Ok(ViKeyCode::Left),
        "right" => Ok(ViKeyCode::Right),
        "up" => Ok(ViKeyCode::Up),
        "down" => Ok(ViKeyCode::Down),
        "home" => Ok(ViKeyCode::Home),
        "end" => Ok(ViKeyCode::End),
        _ => Err(format!("unknown key code: {}", s)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TuiConfig {
    #[serde(default = "default_cursor_blink_ms")]
    pub cursor_blink_ms: u64,
}

fn default_cursor_blink_ms() -> u64 {
    1000
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            cursor_blink_ms: default_cursor_blink_ms(),
        }
    }
}
