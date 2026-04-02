use crate::tui::ratatui_vi::core::TextBuffer;
use crate::tui::ratatui_vi::motion::Motion;
use crate::tui::ratatui_vi::selection::{Selection, compute_selection};
use crate::tui::ratatui_vi::text_object::{TextObject, compute_text_object_selection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeSpec {
    Motion { motion: Motion, count: u16 },
    TextObject { object: TextObject, count: u16 },
    Selection(Selection),
}

pub fn resolve_range(buffer: &TextBuffer, range: RangeSpec) -> Option<Selection> {
    match range {
        RangeSpec::Motion { motion, count } => compute_selection(buffer, motion, count),
        RangeSpec::TextObject { object, count } => {
            compute_text_object_selection(buffer, object, count)
        }
        RangeSpec::Selection(sel) => Some(sel),
    }
}
