use crossterm::event::KeyEvent;

use super::CommandResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderFeedback {
    pub memo_list_visible_rows: Option<u16>,
    pub sidebar_allowed_by_width: Option<bool>,
    pub preview_dock_allowed_by_width: Option<bool>,
    pub editor_overlay_allowed_by_width: Option<bool>,
    pub help_max_scroll: Option<u16>,
    pub memo_preview_max_scroll: Option<u16>,
}

#[derive(Debug)]
pub enum AppEvent {
    Key(KeyEvent),
    Tick,
    Rendered(RenderFeedback),
    CommandFinished(Box<CommandResult>),
}
