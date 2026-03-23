#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViKeyCode {
    Char(char),
    Enter,
    Esc,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViKey {
    pub code: ViKeyCode,
    pub modifiers: Modifiers,
}

impl ViKey {
    pub fn plain(code: ViKeyCode) -> Self {
        Self {
            code,
            modifiers: Modifiers::default(),
        }
    }

    pub(crate) fn is_plain_char(&self, c: char) -> bool {
        self.code == ViKeyCode::Char(c)
            && !self.modifiers.ctrl
            && !self.modifiers.alt
            && !self.modifiers.meta
    }

    pub(crate) fn is_plain_char_any(&self) -> Option<char> {
        match self.code {
            ViKeyCode::Char(c)
                if !self.modifiers.ctrl && !self.modifiers.alt && !self.modifiers.meta =>
            {
                Some(c)
            }
            _ => None,
        }
    }
}
