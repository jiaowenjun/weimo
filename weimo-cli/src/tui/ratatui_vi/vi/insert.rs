use crate::tui::ratatui_vi::command::InsertStart;
use crate::tui::ratatui_vi::core::TextBuffer;

use super::session::{ChangeRecord, InsertRecording, InsertRecordingStart};
use super::{ViEditor, ViMode};

impl ViEditor {
    pub(in crate::tui::ratatui_vi::vi) fn enter_insert(&mut self, start: InsertStart) {
        let snapshot = self.buffer.clone();
        let mut pre_changed = false;
        match start {
            InsertStart::AtCursor => {}
            InsertStart::AfterCursor => self.buffer.move_right_in_line(),
            InsertStart::LineEnd => self.buffer.move_end(),
            InsertStart::FirstNonWhitespace => self.buffer.move_first_non_whitespace(),
            InsertStart::NewLineBelow => {
                pre_changed = self.buffer.insert_line_below();
            }
            InsertStart::NewLineAbove => {
                pre_changed = self.buffer.insert_line_above();
            }
            InsertStart::ReplaceLine => {
                pre_changed = self.buffer.clear_current_line_keep_line();
            }
        }
        self.begin_insert_from_snapshot(
            snapshot,
            pre_changed,
            InsertRecordingStart::Insert(start),
            pre_changed,
        );
    }

    pub(in crate::tui::ratatui_vi::vi) fn begin_insert_from_snapshot(
        &mut self,
        snapshot: TextBuffer,
        changed: bool,
        record_start: InsertRecordingStart,
        pre_changed: bool,
    ) {
        if changed {
            self.session.dirty = true;
        }
        self.session.pending_insert_snapshot = Some(snapshot);
        self.session.insert_changed = changed;
        self.session.redo_stack.clear();
        self.session.mode = ViMode::Insert;
        self.session.insert_recording = Some(InsertRecording {
            start: record_start,
            inputs: Vec::new(),
            pre_changed,
        });
    }

    pub(in crate::tui::ratatui_vi::vi) fn exit_insert(&mut self, record_change: bool) {
        self.session.mode = ViMode::Normal;
        self.session.cmdline.clear();

        if let Some(snapshot) = self.session.pending_insert_snapshot.take()
            && self.session.insert_changed
        {
            self.session.undo_stack.push(snapshot);
            self.session.redo_stack.clear();
        }

        if let Some(rec) = self.session.insert_recording.take() {
            let changed = self.session.insert_changed || rec.pre_changed;
            if record_change && changed {
                match rec.start {
                    InsertRecordingStart::Insert(start) => {
                        self.session.last_change = Some(ChangeRecord::Insert {
                            start,
                            inputs: rec.inputs,
                            pre_changed: rec.pre_changed,
                        });
                    }
                    InsertRecordingStart::Change { range, op_count } => {
                        self.session.last_change = Some(ChangeRecord::Change {
                            range,
                            op_count,
                            inputs: rec.inputs,
                            pre_changed: rec.pre_changed,
                        });
                    }
                }
            }
        }

        self.session.insert_changed = false;
        self.buffer.move_left_in_line();
    }
}

#[cfg(test)]
impl ViEditor {
    pub fn handle_paste(&mut self, text: &str) -> Vec<super::ViEffect> {
        use std::time::Instant;

        use crate::tui::ratatui_vi::core::EditInput;

        self.session.last_input_at = Instant::now();

        if self.session.mode != ViMode::Insert {
            return Vec::new();
        }

        if self.session.pending_insert_snapshot.is_none() {
            self.session.pending_insert_snapshot = Some(self.buffer.clone());
            self.session.insert_changed = false;
            self.session.redo_stack.clear();
        }

        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        if normalized.is_empty() {
            return Vec::new();
        }

        if self.buffer.paste_before_cursor(&normalized) {
            self.session.dirty = true;
            self.session.insert_changed = true;
            if let Some(rec) = &mut self.session.insert_recording {
                for ch in normalized.chars() {
                    if ch == '\n' {
                        rec.inputs.push(EditInput::Enter);
                    } else {
                        rec.inputs.push(EditInput::InsertChar(ch));
                    }
                }
            }
        }

        Vec::new()
    }
}
