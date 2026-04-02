use crate::tui::ratatui_vi::command::Command;
use crate::tui::ratatui_vi::range::RangeSpec;
use crate::tui::ratatui_vi::selection::Selection;

use super::super::ViEditor;
use super::super::session::{ChangeRecord, InsertRecordingStart};

impl ViEditor {
    pub(in crate::tui::ratatui_vi::vi) fn delete_lines(&mut self, count: u16, record_change: bool) {
        let snapshot = self.buffer.clone();
        let mut changed = false;
        let reps = count.max(1);
        for _ in 0..reps {
            let row = self.buffer.cursor_pos_bytes().0;
            let sel = Selection::Linewise {
                start_row: row,
                end_row: row,
            };
            let (text, kind) = self.buffer.yank_selection(sel);
            if !self.buffer.delete_current_line() {
                break;
            }
            self.session.registers.write_active(text, kind);
            changed = true;
        }
        if changed {
            self.commit_snapshot(snapshot);
            if record_change {
                self.session.last_change =
                    Some(ChangeRecord::Simple(Command::DeleteLines { count }));
            }
        }
    }

    pub(in crate::tui::ratatui_vi::vi) fn yank_lines(&mut self, count: u16) {
        let reps = count.max(1) as usize;
        let row = self.buffer.cursor_pos_bytes().0;
        let end = row.saturating_add(reps.saturating_sub(1));
        let sel = Selection::Linewise {
            start_row: row,
            end_row: end,
        };
        let (text, kind) = self.buffer.yank_selection(sel);
        self.session.registers.write_active(text, kind);
    }

    pub(in crate::tui::ratatui_vi::vi) fn change_lines(&mut self, count: u16, record_change: bool) {
        let snapshot = self.buffer.clone();
        let reps = count.max(1) as usize;
        let row = self.buffer.cursor_pos_bytes().0;
        let end = row.saturating_add(reps.saturating_sub(1));
        let sel = Selection::Linewise {
            start_row: row,
            end_row: end,
        };
        let (text, kind) = self.buffer.yank_selection(sel);
        let changed = self.buffer.delete_selection(sel);
        if changed {
            self.session.registers.write_active(text, kind);
        }
        self.begin_insert_from_snapshot(
            snapshot,
            changed,
            InsertRecordingStart::Change {
                range: RangeSpec::Selection(sel),
                op_count: count,
            },
            changed,
        );
        if record_change && changed {
            self.session.last_change = None;
        }
    }
}
