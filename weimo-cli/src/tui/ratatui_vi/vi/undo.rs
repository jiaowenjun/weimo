use super::ViEditor;

use crate::tui::ratatui_vi::core::TextBuffer;

impl ViEditor {
    pub(super) fn commit_snapshot(&mut self, snapshot: TextBuffer) {
        self.session.undo_stack.push(snapshot);
        self.session.redo_stack.clear();
        self.session.dirty = true;
        self.session.input.clear_pending();
    }

    pub(super) fn undo(&mut self) {
        if let Some(prev) = self.session.undo_stack.pop() {
            self.session.redo_stack.push(self.buffer.clone());
            self.buffer = prev;
            self.session.dirty = true;
            self.session.input.clear_pending();
        }
    }

    pub(super) fn redo(&mut self) {
        if let Some(prev) = self.session.redo_stack.pop() {
            self.session.undo_stack.push(self.buffer.clone());
            self.buffer = prev;
            self.session.dirty = true;
            self.session.input.clear_pending();
        }
    }
}
