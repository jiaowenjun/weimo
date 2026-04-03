use crate::tui::ratatui_vi::command::Command;
use crate::tui::ratatui_vi::range::RangeSpec;
use crate::tui::ratatui_vi::search::search_next;

use super::{ViEditor, ViEffect, ViMode};

impl ViEditor {
    pub(super) fn execute(&mut self, cmd: Command, record_change: bool) -> Vec<ViEffect> {
        match cmd {
            Command::Nop => Vec::new(),
            Command::CancelNormal => {
                self.session.find_highlight = false;
                self.session.search_highlight = false;
                Vec::new()
            }
            Command::EnterVisualLine => {
                self.enter_visual_line();
                Vec::new()
            }
            Command::EnterVisualChar => {
                self.enter_visual_char();
                Vec::new()
            }
            Command::ExitVisual => {
                self.exit_visual();
                Vec::new()
            }
            Command::EnterCmdline(kind) => {
                self.session.cmdline_kind = kind;
                self.session.cmdline.clear();
                self.session.mode = ViMode::Cmdline;
                Vec::new()
            }
            Command::Cmdline(action) => self.execute_cmdline(action),
            Command::Move { motion, count } => {
                self.apply_move(motion, count);
                Vec::new()
            }
            Command::Operator {
                op,
                op_count,
                range,
            } => self.apply_operator(op, op_count, range, record_change),
            Command::VisualOperator { op, op_count } => {
                self.execute_visual_operator(op, op_count, record_change)
            }
            Command::TextObjectOp {
                op,
                op_count,
                object,
                count,
            } => self.apply_operator(
                op,
                op_count,
                RangeSpec::TextObject { object, count },
                record_change,
            ),
            Command::DeleteLines { count } => {
                self.delete_lines(count, record_change);
                Vec::new()
            }
            Command::YankLines { count } => {
                self.yank_lines(count);
                Vec::new()
            }
            Command::ChangeLines { count } => {
                self.change_lines(count, record_change);
                Vec::new()
            }
            Command::DeleteToLineEnd => self.delete_to_line_end(record_change),
            Command::ChangeToLineEnd => self.change_to_line_end(record_change),
            Command::ReplaceChar { ch, count } => self.replace_char(ch, count, record_change),
            Command::DeleteChars { before, count } => {
                self.delete_chars(before, count, record_change)
            }
            Command::JoinLines { count } => self.join_lines(count, record_change),
            Command::Paste { before, count } => self.paste(before, count, record_change),
            Command::Substitute { count } => self.substitute(count, record_change),
            Command::Undo => {
                self.undo();
                Vec::new()
            }
            Command::Redo => {
                self.redo();
                Vec::new()
            }
            Command::EnterInsert(start) => {
                self.enter_insert(start);
                Vec::new()
            }
            Command::InsertInput(input) => {
                if self.buffer.apply(input) {
                    self.session.dirty = true;
                    self.session.insert_changed = true;
                }
                if let Some(rec) = &mut self.session.insert_recording {
                    rec.inputs.push(input);
                }
                Vec::new()
            }
            Command::ExitInsert => {
                self.exit_insert(record_change);
                Vec::new()
            }
            Command::SearchRepeat { reverse, count } => {
                if let Some(state) = &self.session.last_search {
                    let ok = search_next(&mut self.buffer, state, reverse, count);
                    if ok {
                        self.session.search_highlight = true;
                    }
                }
                Vec::new()
            }
            Command::SelectRegister(id) => {
                self.session.registers.set_active(id);
                Vec::new()
            }
            Command::RepeatLastChange { count } => {
                self.repeat_last_change(count);
                Vec::new()
            }
        }
    }
}
