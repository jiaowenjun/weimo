use std::str::FromStr;

use anyhow::Result;
use crossterm::event::KeyEvent;
use serde::{Deserialize, Serialize};

use super::{KeyChord, KeyCombo};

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
