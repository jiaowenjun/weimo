use std::fmt;
use std::str::FromStr;

use anyhow::{Result, anyhow};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Serialize};

use super::parse::{is_modifier_token, key_code_to_string, modifier_from_token, parse_key_code};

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
