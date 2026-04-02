use crate::tui::ratatui_vi::vi::{Modifiers, ViKey, ViKeyCode};

impl From<crossterm::event::KeyEvent> for ViKey {
    fn from(value: crossterm::event::KeyEvent) -> Self {
        use crossterm::event::{KeyCode, KeyModifiers};
        let modifiers = Modifiers {
            ctrl: value.modifiers.contains(KeyModifiers::CONTROL),
            alt: value.modifiers.contains(KeyModifiers::ALT),
            meta: value.modifiers.contains(KeyModifiers::SUPER),
        };
        let code = match value.code {
            KeyCode::Char(c) => ViKeyCode::Char(c),
            KeyCode::Enter => ViKeyCode::Enter,
            KeyCode::Esc => ViKeyCode::Esc,
            KeyCode::Backspace => ViKeyCode::Backspace,
            KeyCode::Delete => ViKeyCode::Delete,
            KeyCode::Left => ViKeyCode::Left,
            KeyCode::Right => ViKeyCode::Right,
            KeyCode::Up => ViKeyCode::Up,
            KeyCode::Down => ViKeyCode::Down,
            KeyCode::Home => ViKeyCode::Home,
            KeyCode::End => ViKeyCode::End,
            _ => ViKeyCode::Unknown,
        };
        ViKey { code, modifiers }
    }
}
