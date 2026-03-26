use std::borrow::Cow;

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders},
};

use crate::application::StatusTone;

pub(super) const ACCENT: Color = Color::Cyan;
pub(super) const BORDER: Color = Color::Gray;
pub(super) const MUTED: Color = Color::Gray;
pub(super) const ERROR: Color = Color::LightRed;

pub(super) fn rounded_block<'a>(title: Line<'a>, focused: bool) -> Block<'a> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style(focused))
        .title(title)
}

pub(super) fn plain_rounded_block() -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style(false))
}

pub(super) fn modal_block<'a>(title: Line<'a>) -> Block<'a> {
    rounded_block(title, false)
}

pub(super) fn title<'a>(text: impl Into<Cow<'a, str>>, focused: bool) -> Line<'a> {
    Line::from(Span::styled(text.into(), title_style(focused)))
}

pub(super) fn title_style(focused: bool) -> Style {
    if focused {
        Style::default()
            .fg(ACCENT)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::BOLD)
    }
}

pub(crate) fn border_style(focused: bool) -> Style {
    if focused {
        Style::default().fg(ACCENT)
    } else {
        Style::default().fg(BORDER)
    }
}

pub(super) fn muted_style() -> Style {
    Style::default().fg(MUTED)
}

pub(super) fn selected_style() -> Style {
    Style::default()
        .fg(ACCENT)
        .add_modifier(Modifier::BOLD)
}

pub(super) fn primary_style() -> Style {
    selected_style()
}

pub(super) fn status_style(tone: StatusTone) -> Style {
    match tone {
        StatusTone::Info => muted_style(),
        StatusTone::Loading => Style::default()
            .fg(ACCENT)
            .add_modifier(Modifier::DIM),
        StatusTone::Error => Style::default().fg(ERROR).add_modifier(Modifier::BOLD),
    }
}
