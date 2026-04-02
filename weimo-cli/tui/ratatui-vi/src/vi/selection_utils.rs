use crate::tui::ratatui_vi::selection::{CursorPos, Selection};

use super::ViEditor;

impl ViEditor {
    pub(in crate::tui::ratatui_vi::vi) fn selection_char_under_cursor(&self) -> Selection {
        let (row, col_byte) = self.buffer.cursor_pos_bytes();
        let end = self.buffer.next_char_boundary_in_line(row, col_byte);
        Selection::Charwise {
            start: CursorPos { row, col_byte },
            end: CursorPos { row, col_byte: end },
        }
    }

    pub(in crate::tui::ratatui_vi::vi) fn selection_to_line_end(&self) -> Selection {
        let (row, col_byte) = self.buffer.cursor_pos_bytes();
        Selection::Charwise {
            start: CursorPos { row, col_byte },
            end: CursorPos {
                row,
                col_byte: self.buffer.lines()[row].len(),
            },
        }
    }
}
