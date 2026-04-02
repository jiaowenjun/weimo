use crate::tui::ratatui_vi::command::Command;
use crate::tui::ratatui_vi::motion::Motion;
use crate::tui::ratatui_vi::range::{RangeSpec, resolve_range};
use crate::tui::ratatui_vi::register::RegisterKind;

use super::super::session::{ChangeRecord, InsertRecordingStart};
use super::super::{ViEditor, ViEffect};

impl ViEditor {
    pub(in crate::tui::ratatui_vi::vi) fn delete_to_line_end(&mut self, record_change: bool) -> Vec<ViEffect> {
        let snapshot = self.buffer.clone();
        let start_sel = self.selection_to_line_end();
        let (yanked, kind) = self.buffer.yank_selection(start_sel);
        let changed = self.buffer.delete_to_line_end();
        if changed {
            self.session.registers.write_active(yanked, kind);
            self.commit_snapshot(snapshot);
            if record_change {
                self.session.last_change = Some(ChangeRecord::Simple(Command::DeleteToLineEnd));
            }
        }
        Vec::new()
    }

    pub(in crate::tui::ratatui_vi::vi) fn change_to_line_end(&mut self, _record_change: bool) -> Vec<ViEffect> {
        let snapshot = self.buffer.clone();
        let start_sel = self.selection_to_line_end();
        let (yanked, kind) = self.buffer.yank_selection(start_sel);
        let changed = self.buffer.delete_to_line_end();
        if changed {
            self.session.registers.write_active(yanked, kind);
        }
        self.begin_insert_from_snapshot(
            snapshot,
            changed,
            InsertRecordingStart::Change {
                range: RangeSpec::Motion {
                    motion: Motion::LineEnd,
                    count: 1,
                },
                op_count: 1,
            },
            changed,
        );
        Vec::new()
    }

    pub(in crate::tui::ratatui_vi::vi) fn replace_char(
        &mut self,
        ch: char,
        count: u16,
        record_change: bool,
    ) -> Vec<ViEffect> {
        let snapshot = self.buffer.clone();
        let reps = count.max(1);
        let mut changed = false;
        for i in 0..reps {
            if !self.buffer.replace_char_under_cursor_in_line(ch) {
                break;
            }
            changed = true;
            if i + 1 < reps {
                self.buffer.move_right_in_line();
            }
        }
        if changed {
            self.commit_snapshot(snapshot);
            if record_change {
                self.session.last_change =
                    Some(ChangeRecord::Simple(Command::ReplaceChar { ch, count }));
            }
        }
        Vec::new()
    }

    pub(in crate::tui::ratatui_vi::vi) fn delete_chars(
        &mut self,
        before: bool,
        count: u16,
        record_change: bool,
    ) -> Vec<ViEffect> {
        let snapshot = self.buffer.clone();
        let mut changed = false;
        for _ in 0..count.max(1) {
            if before {
                if self.buffer.cursor_pos_bytes().1 == 0 {
                    break;
                }
                self.buffer.move_left_in_line();
            }
            let sel = self.selection_char_under_cursor();
            let (yanked, kind) = self.buffer.yank_selection(sel);
            if !self.buffer.delete_char_under_cursor_in_line() {
                break;
            }
            self.session.registers.write_active(yanked, kind);
            changed = true;
        }
        if changed {
            self.commit_snapshot(snapshot);
            if record_change {
                self.session.last_change =
                    Some(ChangeRecord::Simple(Command::DeleteChars { before, count }));
            }
        }
        Vec::new()
    }

    pub(in crate::tui::ratatui_vi::vi) fn join_lines(&mut self, count: u16, record_change: bool) -> Vec<ViEffect> {
        let snapshot = self.buffer.clone();
        let mut changed = false;
        for _ in 0..count.max(1) {
            if !self.buffer.join_line_with_next() {
                break;
            }
            changed = true;
        }
        if changed {
            self.commit_snapshot(snapshot);
            if record_change {
                self.session.last_change = Some(ChangeRecord::Simple(Command::JoinLines { count }));
            }
        }
        Vec::new()
    }

    pub(in crate::tui::ratatui_vi::vi) fn paste(
        &mut self,
        before: bool,
        count: u16,
        record_change: bool,
    ) -> Vec<ViEffect> {
        let Some((text, kind)) = self.session.registers.read_active() else {
            return Vec::new();
        };
        let snapshot = self.buffer.clone();
        let mut changed = false;
        for _ in 0..count.max(1) {
            changed |= match (kind, before) {
                (RegisterKind::Linewise, false) => self.buffer.paste_line_below(text),
                (RegisterKind::Linewise, true) => self.buffer.paste_line_above(text),
                (RegisterKind::Charwise, false) => self.buffer.paste_after_cursor(text),
                (RegisterKind::Charwise, true) => self.buffer.paste_before_cursor(text),
                (RegisterKind::Blockwise, false) => self.buffer.paste_block_after_cursor(text),
                (RegisterKind::Blockwise, true) => self.buffer.paste_block_before_cursor(text),
            };
        }
        if changed {
            self.commit_snapshot(snapshot);
            if record_change {
                self.session.last_change =
                    Some(ChangeRecord::Simple(Command::Paste { before, count }));
            }
        }
        Vec::new()
    }

    pub(in crate::tui::ratatui_vi::vi) fn substitute(&mut self, count: u16, _record_change: bool) -> Vec<ViEffect> {
        let snapshot = self.buffer.clone();
        let range = RangeSpec::Motion {
            motion: Motion::CharRight,
            count: count.max(1),
        };
        let Some(selection) = resolve_range(&self.buffer, range) else {
            return Vec::new();
        };
        let (yanked, kind) = self.buffer.yank_selection(selection);
        let changed = self.buffer.delete_selection(selection);
        if changed {
            self.session.registers.write_active(yanked, kind);
        }
        self.begin_insert_from_snapshot(
            snapshot,
            changed,
            InsertRecordingStart::Change { range, op_count: 1 },
            changed,
        );
        Vec::new()
    }
}
