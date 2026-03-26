use std::fmt;
use std::str::FromStr;

use anyhow::{Result, anyhow};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyChord {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeyChord {
    pub fn matches(self, key: KeyEvent) -> bool {
        if self.code != key.code {
            return false;
        }

        if self.modifiers.is_empty() {
            let forbidden = KeyModifiers::CONTROL
                | KeyModifiers::ALT
                | KeyModifiers::SUPER
                | KeyModifiers::HYPER
                | KeyModifiers::META;
            return !key.modifiers.intersects(forbidden);
        }

        key.modifiers.contains(self.modifiers)
    }
}

impl fmt::Display for KeyChord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<&'static str> = Vec::new();
        if self.modifiers.contains(KeyModifiers::CONTROL) {
            parts.push("Ctrl");
        }
        if self.modifiers.contains(KeyModifiers::ALT) {
            parts.push("Alt");
        }
        if self.modifiers.contains(KeyModifiers::SHIFT) {
            parts.push("Shift");
        }
        if self.modifiers.contains(KeyModifiers::SUPER) {
            parts.push("Super");
        }
        if self.modifiers.contains(KeyModifiers::HYPER) {
            parts.push("Hyper");
        }
        if self.modifiers.contains(KeyModifiers::META) {
            parts.push("Meta");
        }
        if !parts.is_empty() {
            write!(f, "{}+", parts.join("+"))?;
        }
        write!(f, "{}", key_code_to_string(self.code))
    }
}

impl FromStr for KeyChord {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.trim();
        if s.is_empty() {
            return Err(anyhow!("快捷键不能为空"));
        }

        let mut modifiers = KeyModifiers::empty();
        let mut key_part: Option<&str> = None;
        for part in s.split('+') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if is_modifier_token(part) {
                modifiers |= modifier_from_token(part)?;
            } else {
                if key_part.is_some() {
                    return Err(anyhow!("快捷键中只能有一个主键: {}", s));
                }
                key_part = Some(part);
            }
        }

        let key_part = key_part.unwrap_or(s);
        let code = parse_key_code(key_part, modifiers)?;
        Ok(Self { code, modifiers })
    }
}

impl Serialize for KeyChord {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for KeyChord {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        KeyChord::from_str(&s).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyCombo {
    Chord(KeyChord),
    Sequence(Vec<KeyChord>),
}

impl KeyCombo {
    pub fn matches_chord(&self, key: KeyEvent) -> bool {
        matches!(self, KeyCombo::Chord(c) if c.matches(key))
    }
}

impl fmt::Display for KeyCombo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyCombo::Chord(c) => write!(f, "{c}"),
            KeyCombo::Sequence(seq) => {
                let parts: Vec<String> = seq.iter().map(|c| c.to_string()).collect();
                write!(f, "{}", parts.join(" "))
            }
        }
    }
}

impl FromStr for KeyCombo {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let s = s.trim();
        if s.is_empty() {
            return Err(anyhow!("快捷键不能为空"));
        }

        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() <= 1 {
            return Ok(KeyCombo::Chord(KeyChord::from_str(s)?));
        }
        let mut seq: Vec<KeyChord> = Vec::with_capacity(parts.len());
        for p in parts {
            seq.push(KeyChord::from_str(p)?);
        }
        Ok(KeyCombo::Sequence(seq))
    }
}

#[derive(Debug, Clone, Default)]
pub struct KeyBindings(pub Vec<KeyCombo>);

impl KeyBindings {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn sequences(&self) -> impl Iterator<Item = &'_ [KeyChord]> + '_ {
        self.0.iter().filter_map(|c| match c {
            KeyCombo::Sequence(seq) => Some(seq.as_slice()),
            _ => None,
        })
    }

    pub fn display(&self) -> String {
        self.0
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" / ")
    }

    pub fn matches_any_chord(&self, key: KeyEvent) -> bool {
        self.0.iter().any(|c| c.matches_chord(key))
    }

    pub fn repeated_double_press_chord(&self) -> Option<KeyChord> {
        for seq in self.sequences() {
            if seq.len() == 2 && seq[0] == seq[1] {
                return Some(seq[0]);
            }
        }
        None
    }
}

impl FromStr for KeyBindings {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        Ok(KeyBindings(vec![KeyCombo::from_str(s)?]))
    }
}

impl Serialize for KeyCombo {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for KeyCombo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        KeyCombo::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl Serialize for KeyBindings {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for KeyBindings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Leaf {
            One(String),
            Many(Vec<String>),
        }

        #[derive(Deserialize)]
        struct OsTable {
            default: Leaf,
            macos: Option<Leaf>,
            mac: Option<Leaf>,
            windows: Option<Leaf>,
            win: Option<Leaf>,
            linux: Option<Leaf>,
            unix: Option<Leaf>,
        }

        let OsTable {
            default,
            macos,
            mac,
            windows,
            win,
            linux,
            unix,
        } = OsTable::deserialize(deserializer)?;

        let picked = if cfg!(target_os = "macos") {
            macos.or(mac)
        } else if cfg!(target_os = "windows") {
            windows.or(win)
        } else if cfg!(target_os = "linux") {
            linux
        } else if cfg!(unix) {
            unix
        } else {
            None
        };
        let leaf = picked.unwrap_or(default);

        let items = match leaf {
            Leaf::One(s) => vec![s],
            Leaf::Many(v) => v,
        };

        let mut combos: Vec<KeyCombo> = Vec::with_capacity(items.len());
        for s in items {
            combos.push(KeyCombo::from_str(&s).map_err(serde::de::Error::custom)?);
        }
        Ok(KeyBindings(combos))
    }
}

fn is_modifier_token(s: &str) -> bool {
    matches!(
        s.to_ascii_lowercase().as_str(),
        "ctrl" | "control" | "alt" | "shift" | "super" | "hyper" | "meta" | "cmd" | "command"
    )
}

fn modifier_from_token(s: &str) -> Result<KeyModifiers> {
    let s = s.trim().to_ascii_lowercase();
    match s.as_str() {
        "ctrl" | "control" => Ok(KeyModifiers::CONTROL),
        "alt" => Ok(KeyModifiers::ALT),
        "shift" => Ok(KeyModifiers::SHIFT),
        "super" | "cmd" | "command" => Ok(KeyModifiers::SUPER),
        "hyper" => Ok(KeyModifiers::HYPER),
        "meta" => Ok(KeyModifiers::META),
        _ => Err(anyhow!("未知修饰键: {}", s)),
    }
}

fn parse_key_code(raw: &str, modifiers: KeyModifiers) -> Result<KeyCode> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(anyhow!("主键不能为空"));
    }

    let lower = s.to_ascii_lowercase();
    let code = match lower.as_str() {
        "esc" | "escape" => KeyCode::Esc,
        "enter" | "return" => KeyCode::Enter,
        "tab" => KeyCode::Tab,
        "backtab" => KeyCode::BackTab,
        "backspace" => KeyCode::Backspace,
        "space" => KeyCode::Char(' '),
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pageup" | "pgup" => KeyCode::PageUp,
        "pagedown" | "pgdn" => KeyCode::PageDown,
        _ if lower.starts_with('f') && lower.len() > 1 => {
            let n: u8 = lower[1..]
                .parse()
                .map_err(|_| anyhow!("未知功能键: {}", s))?;
            KeyCode::F(n)
        }
        _ => {
            let mut chars = s.chars();
            let ch = chars.next().ok_or_else(|| anyhow!("主键不能为空"))?;
            if chars.next().is_some() {
                return Err(anyhow!("主键必须是单个字符或命名键: {}", s));
            }
            let ch = if modifiers.contains(KeyModifiers::CONTROL) && ch.is_ascii_uppercase() {
                ch.to_ascii_lowercase()
            } else {
                ch
            };
            KeyCode::Char(ch)
        }
    };
    Ok(code)
}

fn key_code_to_string(code: KeyCode) -> String {
    match code {
        KeyCode::Esc => "Esc".to_string(),
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::BackTab => "BackTab".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        KeyCode::Char(' ') => "Space".to_string(),
        KeyCode::Char(ch) => ch.to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::F(n) => format!("F{}", n),
        other => format!("{:?}", other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEventKind, KeyEventState};

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    #[test]
    fn key_chord_parses_simple_chars() {
        assert_eq!(
            KeyChord::from_str("g").unwrap(),
            KeyChord {
                code: KeyCode::Char('g'),
                modifiers: KeyModifiers::empty()
            }
        );
        assert_eq!(
            KeyChord::from_str("G").unwrap(),
            KeyChord {
                code: KeyCode::Char('G'),
                modifiers: KeyModifiers::empty()
            }
        );
    }

    #[test]
    fn key_chord_parses_ctrl_letter_case_insensitive() {
        assert_eq!(
            KeyChord::from_str("Ctrl+G").unwrap(),
            KeyChord {
                code: KeyCode::Char('g'),
                modifiers: KeyModifiers::CONTROL
            }
        );
        assert_eq!(
            KeyChord::from_str("ctrl+g").unwrap(),
            KeyChord {
                code: KeyCode::Char('g'),
                modifiers: KeyModifiers::CONTROL
            }
        );
    }

    #[test]
    fn key_combo_parses_sequence() {
        let combo = KeyCombo::from_str("g g").unwrap();
        assert!(matches!(combo, KeyCombo::Sequence(_)));
        assert_eq!(combo.to_string(), "g g");
    }

    #[test]
    fn key_bindings_matches_any_chord() {
        let bindings: KeyBindings = "Ctrl+P".parse().unwrap();
        assert!(bindings.matches_any_chord(key(KeyCode::Char('p'), KeyModifiers::CONTROL)));
        assert!(!bindings.matches_any_chord(key(KeyCode::Char('p'), KeyModifiers::empty())));
    }

    #[test]
    fn key_bindings_deserializes_os_table_and_picks_platform() {
        #[derive(serde::Deserialize)]
        struct Wrap {
            focus_command_dock: KeyBindings,
        }

        let w: Wrap = toml::from_str(
            r#"
focus_command_dock = { default = "Ctrl+P", macos = "Cmd+P" }
"#,
        )
        .unwrap();

        let got = w.focus_command_dock.display();
        if cfg!(target_os = "macos") {
            assert_eq!(got, "Super+P");
        } else {
            assert_eq!(got, "Ctrl+p");
        }
    }
}
