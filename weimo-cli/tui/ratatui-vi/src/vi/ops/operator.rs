use crate::tui::ratatui_vi::command::Command;
use crate::tui::ratatui_vi::operator::Operator;
use crate::tui::ratatui_vi::range::{RangeSpec, resolve_range};

use super::super::session::{ChangeRecord, InsertRecordingStart};
use super::super::{ViEditor, ViEffect};

impl ViEditor {
    pub(in crate::tui::ratatui_vi::vi) fn apply_operator(
        &mut self,
        op: Operator,
        op_count: u16,
        range: RangeSpec,
        record_change: bool,
    ) -> Vec<ViEffect> {
        match op {
            Operator::Yank => {
                if let Some(selection) = resolve_range(&self.buffer, range) {
                    let (text, kind) = self.buffer.yank_selection(selection);
                    self.session.registers.write_active(text, kind);
                }
                Vec::new()
            }
            Operator::Delete => {
                let snapshot = self.buffer.clone();
                let Some(selection) = resolve_range(&self.buffer, range) else {
                    return Vec::new();
                };
                let (text, kind) = self.buffer.yank_selection(selection);
                let changed = self.buffer.delete_selection(selection);
                if changed {
                    self.session.registers.write_active(text, kind);
                    self.commit_snapshot(snapshot);
                    if record_change {
                        self.session.last_change = Some(ChangeRecord::Simple(Command::Operator {
                            op,
                            op_count,
                            range,
                        }));
                    }
                }
                Vec::new()
            }
            Operator::Change => {
                let snapshot = self.buffer.clone();
                let Some(selection) = resolve_range(&self.buffer, range) else {
                    return Vec::new();
                };
                let (text, kind) = self.buffer.yank_selection(selection);
                let changed = self.buffer.delete_selection(selection);
                if changed {
                    self.session.registers.write_active(text, kind);
                }
                self.begin_insert_from_snapshot(
                    snapshot,
                    changed,
                    InsertRecordingStart::Change { range, op_count },
                    changed,
                );
                Vec::new()
            }
        }
    }
}
