use ratatui::style::{Color, Modifier, Style};

use crate::tui::ratatui_md::style::merge::{ModifierMergeMode, apply_style_delta};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct StylePatch {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub add_modifier: Modifier,
    pub sub_modifier: Modifier,
}

impl StylePatch {
    pub fn apply(self, base: Style) -> Style {
        apply_style_delta(
            base,
            self.fg,
            self.bg,
            Some(self.add_modifier),
            Some(self.sub_modifier),
            ModifierMergeMode::Or,
        )
    }
}

impl From<Style> for StylePatch {
    fn from(style: Style) -> Self {
        Self {
            fg: style.fg,
            bg: style.bg,
            add_modifier: style.add_modifier,
            sub_modifier: style.sub_modifier,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StyledSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub patch: StylePatch,
}
