use crate::tui::ratatui_vi::command::Command;
use crate::tui::ratatui_vi::operator::Operator;

use super::ViEditor;
use super::session::ChangeRecord;

impl ViEditor {
    pub(in crate::tui::ratatui_vi::vi) fn repeat_last_change(&mut self, count: u16) {
        let Some(change) = self.session.last_change.clone() else {
            return;
        };
        let reps = count.max(1);
        for _ in 0..reps {
            match change.clone() {
                ChangeRecord::Simple(cmd) => {
                    let _ = self.execute(cmd, false);
                }
                ChangeRecord::Insert {
                    start,
                    inputs,
                    pre_changed,
                } => {
                    self.enter_insert(start);
                    if pre_changed {
                        self.session.insert_changed = true;
                    }
                    for input in inputs {
                        let _ = self.execute(Command::InsertInput(input), false);
                    }
                    let _ = self.execute(Command::ExitInsert, false);
                }
                ChangeRecord::Change {
                    range,
                    op_count,
                    inputs,
                    pre_changed,
                } => {
                    let _ = self.execute(
                        Command::Operator {
                            op: Operator::Change,
                            op_count,
                            range,
                        },
                        false,
                    );
                    if pre_changed {
                        self.session.insert_changed = true;
                    }
                    for input in inputs {
                        let _ = self.execute(Command::InsertInput(input), false);
                    }
                    let _ = self.execute(Command::ExitInsert, false);
                }
            }
        }
    }
}
