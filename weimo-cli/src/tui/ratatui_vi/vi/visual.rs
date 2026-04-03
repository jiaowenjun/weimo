use crate::tui::ratatui_vi::operator::Operator;
use crate::tui::ratatui_vi::range::RangeSpec;
use crate::tui::ratatui_vi::selection::{CursorPos, Selection};
use crate::tui::ratatui_vi::util::utf8::{clamp_to_char_boundary, next_char_boundary};

use super::session::{VisualKind, VisualState};
use super::{ViEditor, ViEffect, ViMode};

impl ViEditor {
    pub(super) fn enter_visual_line(&mut self) {
        let (row, col_byte) = self.buffer.cursor_pos_bytes();
        self.session.visual = Some(VisualState {
            kind: VisualKind::Line,
            anchor: CursorPos { row, col_byte },
        });
        self.session.mode = ViMode::VisualLine;
    }

    pub(super) fn enter_visual_char(&mut self) {
        let (row, col_byte) = self.buffer.cursor_pos_bytes();
        self.session.visual = Some(VisualState {
            kind: VisualKind::Char,
            anchor: CursorPos { row, col_byte },
        });
        self.session.mode = ViMode::VisualChar;
    }

    pub(super) fn exit_visual(&mut self) {
        self.session.visual = None;
        self.session.mode = ViMode::Normal;
        self.session.cmdline.clear();
    }

    pub(crate) fn visual_selection(&self) -> Option<Selection> {
        let state = self.session.visual?;
        match (self.session.mode, state.kind) {
            (ViMode::VisualLine, VisualKind::Line) => {
                let anchor_row = state.anchor.row;
                let cursor_row = self.buffer.cursor_pos_bytes().0;
                let (start_row, end_row) = if anchor_row <= cursor_row {
                    (anchor_row, cursor_row)
                } else {
                    (cursor_row, anchor_row)
                };
                Some(Selection::Linewise { start_row, end_row })
            }
            (ViMode::VisualChar, VisualKind::Char) => {
                let (cur_row, cur_col_byte) = self.buffer.cursor_pos_bytes();
                let a = (state.anchor.row, state.anchor.col_byte);
                let b = (cur_row, cur_col_byte);
                let ((start_row, start_col_byte), (end_row, end_col_byte)) =
                    if a <= b { (a, b) } else { (b, a) };

                if self.buffer.lines().is_empty() {
                    return Some(Selection::Charwise {
                        start: CursorPos {
                            row: 0,
                            col_byte: 0,
                        },
                        end: CursorPos {
                            row: 0,
                            col_byte: 0,
                        },
                    });
                }

                let end_row = end_row.min(self.buffer.lines().len().saturating_sub(1));
                let line = &self.buffer.lines()[end_row];
                let end_col_byte = clamp_to_char_boundary(line, end_col_byte);
                let end_col_byte = if end_col_byte >= line.len() {
                    line.len()
                } else {
                    next_char_boundary(line, end_col_byte)
                };

                Some(Selection::Charwise {
                    start: CursorPos {
                        row: start_row,
                        col_byte: start_col_byte,
                    },
                    end: CursorPos {
                        row: end_row,
                        col_byte: end_col_byte,
                    },
                })
            }
            _ => None,
        }
    }

    pub(super) fn execute_visual_operator(
        &mut self,
        op: Operator,
        op_count: u16,
        record_change: bool,
    ) -> Vec<ViEffect> {
        let Some(sel) = self.visual_selection() else {
            self.exit_visual();
            return Vec::new();
        };
        let effects = self.apply_operator(op, op_count, RangeSpec::Selection(sel), record_change);
        if op != Operator::Change {
            self.exit_visual();
        } else {
            self.session.visual = None;
        }
        effects
    }
}
