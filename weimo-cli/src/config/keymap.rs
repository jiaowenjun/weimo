use crossterm::event::{KeyCode, KeyModifiers};
use serde::{Deserialize, Serialize};

use crate::keymap::{KeyBindings, KeyChord, KeyCombo};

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
    pub focus_command_dock: KeyBindings,
    pub toggle_help: KeyBindings,
}

impl Default for KeymapGlobal {
    fn default() -> Self {
        Self {
            quit: keys([chord(KeyCode::Char('c'), KeyModifiers::CONTROL)]),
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
            up: keys([chord(KeyCode::Char('k'), KeyModifiers::empty())]),
            down: keys([chord(KeyCode::Char('j'), KeyModifiers::empty())]),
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
            open_preview: keys([chord(KeyCode::Char(' '), KeyModifiers::empty())]),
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
