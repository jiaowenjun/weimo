use std::cell::RefCell;
use std::time::Instant;

use crate::app::{AppState, MarkdownHighlighter};
use crate::domain::tag_completion::{self, TagCompletionSession};
use crate::tui::ratatui_vi::{CursorBlink, ViEditor, ViMode};

pub(crate) struct EditorVm<'a> {
    pub vim: &'a ViEditor,
    pub cursor_visible: bool,
    pub markdown_highlighter: &'a RefCell<MarkdownHighlighter>,
    pub tag_completion: Option<EditorTagCompletionVm>,
}

pub(crate) struct EditorTagCompletionVm {
    pub session: TagCompletionSession,
    pub selected: usize,
}

impl<'a> EditorVm<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self::new_at(state, Instant::now())
    }

    pub(super) fn new_at(state: &'a AppState, now: Instant) -> Self {
        let overlay_active = state.global.overlays.is_active();
        let cursor_visible = if overlay_active {
            false
        } else {
            CursorBlink::default().visible(state.editor.vim.last_input_at(), now)
        };
        let tag_completion = if overlay_active || state.editor.vim.mode() != ViMode::Insert {
            None
        } else {
            state.main.tag_meta.as_ref().and_then(|meta| {
                let session = tag_completion::session_for_cursor(
                    meta,
                    state.editor.vim.buffer().lines(),
                    state.editor.vim.buffer().cursor_pos_bytes(),
                )?;
                let selected = state
                    .editor
                    .tag_completion
                    .selected(session.suggestions.len());
                Some(EditorTagCompletionVm { session, selected })
            })
        };
        Self {
            vim: &state.editor.vim,
            cursor_visible,
            markdown_highlighter: &state.editor.markdown_highlighter,
            tag_completion,
        }
    }
}
