use std::time::Instant;

use crate::tui::ratatui_vi::command::{CmdlineKind, Command, InsertStart};
use crate::tui::ratatui_vi::core::{EditInput, TextBuffer};
use crate::tui::ratatui_vi::parser::{InputState, LastFind};
use crate::tui::ratatui_vi::range::RangeSpec;
use crate::tui::ratatui_vi::register::RegisterFile;
use crate::tui::ratatui_vi::search::SearchState;
use crate::tui::ratatui_vi::selection::CursorPos;

use super::ViMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum VisualKind {
    Line,
    Char,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct VisualState {
    pub(super) kind: VisualKind,
    pub(super) anchor: CursorPos,
}

#[derive(Debug, Clone)]
pub(super) enum InsertRecordingStart {
    Insert(InsertStart),
    Change { range: RangeSpec, op_count: u16 },
}

#[derive(Debug, Clone)]
pub(super) struct InsertRecording {
    pub(super) start: InsertRecordingStart,
    pub(super) inputs: Vec<EditInput>,
    pub(super) pre_changed: bool,
}

#[derive(Debug, Clone)]
pub(super) enum ChangeRecord {
    Simple(Command),
    Insert {
        start: InsertStart,
        inputs: Vec<EditInput>,
        pre_changed: bool,
    },
    Change {
        range: RangeSpec,
        op_count: u16,
        inputs: Vec<EditInput>,
        pre_changed: bool,
    },
}

#[derive(Debug, Clone)]
pub(super) struct ViSession {
    pub(super) mode: ViMode,
    pub(super) visual: Option<VisualState>,
    pub(super) cmdline: String,
    pub(super) cmdline_kind: CmdlineKind,
    pub(super) input: InputState,
    pub(super) registers: RegisterFile,
    pub(super) last_find: Option<LastFind>,
    pub(super) last_search: Option<SearchState>,
    pub(super) find_highlight: bool,
    pub(super) search_highlight: bool,
    pub(super) undo_stack: Vec<TextBuffer>,
    pub(super) redo_stack: Vec<TextBuffer>,
    pub(super) pending_insert_snapshot: Option<TextBuffer>,
    pub(super) insert_changed: bool,
    pub(super) insert_recording: Option<InsertRecording>,
    pub(super) last_change: Option<ChangeRecord>,
    pub(super) dirty: bool,
    pub(super) last_input_at: Instant,
}

impl Default for ViSession {
    fn default() -> Self {
        Self {
            mode: ViMode::Normal,
            visual: None,
            cmdline: String::new(),
            cmdline_kind: CmdlineKind::Ex,
            input: InputState::default(),
            registers: RegisterFile::default(),
            last_find: None,
            last_search: None,
            find_highlight: false,
            search_highlight: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            pending_insert_snapshot: None,
            insert_changed: false,
            insert_recording: None,
            last_change: None,
            dirty: false,
            last_input_at: Instant::now(),
        }
    }
}
