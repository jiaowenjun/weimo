use std::fmt;
use std::str::FromStr;

use anyhow::{Result, anyhow};
use crossterm::event::KeyEvent;
use serde::{Deserialize, Serialize};

use super::KeyChord;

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
