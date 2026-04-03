use crate::tui::ratatui_vi::motion::{FindDir, Motion, WordKind};
use crate::tui::ratatui_vi::parser::LastFind;

use super::super::ViEditor;

impl ViEditor {
    pub(in crate::tui::ratatui_vi::vi) fn apply_move(&mut self, motion: Motion, count: u16) {
        let reps = count.max(1);
        match motion {
            Motion::CharFind {
                dir,
                target: '\0',
                till: _,
            } => {
                if let Some(last) = self.session.last_find {
                    let saved = self.buffer.cursor();
                    let dir = match dir {
                        FindDir::Forward => last.dir,
                        FindDir::Backward => invert_dir(last.dir),
                    };
                    let forward = matches!(dir, FindDir::Forward);
                    if self
                        .buffer
                        .char_find_repeat(forward, last.target, last.till, reps)
                    {
                        self.session.find_highlight = true;
                    } else {
                        self.buffer.set_cursor(saved.0, saved.1);
                    }
                }
            }
            Motion::CharFind { dir, target, till } => {
                let saved = self.buffer.cursor();
                let forward = matches!(dir, FindDir::Forward);
                if self.buffer.char_find_repeat(forward, target, till, reps) {
                    self.session.last_find = Some(LastFind { dir, target, till });
                    self.session.find_highlight = true;
                } else {
                    self.buffer.set_cursor(saved.0, saved.1);
                }
            }
            Motion::CharLeft => {
                for _ in 0..reps {
                    self.buffer.move_left();
                }
            }
            Motion::CharRight => {
                for _ in 0..reps {
                    self.buffer.move_right();
                }
            }
            Motion::LineUp => {
                for _ in 0..reps {
                    self.buffer.move_up();
                }
            }
            Motion::LineDown => {
                for _ in 0..reps {
                    self.buffer.move_down();
                }
            }
            Motion::LineStart => self.buffer.move_home(),
            Motion::LineEnd => self.buffer.move_end(),
            Motion::FirstNonWhitespace => self.buffer.move_first_non_whitespace(),
            Motion::ParagraphBackward => {
                for _ in 0..reps {
                    if !self.buffer.move_paragraph_backward() {
                        break;
                    }
                }
            }
            Motion::ParagraphForward => {
                for _ in 0..reps {
                    if !self.buffer.move_paragraph_forward() {
                        break;
                    }
                }
            }
            Motion::FirstLine => self.buffer.move_to_first_line_keep_col(),
            Motion::LastLine => self.buffer.move_to_last_line_keep_col(),
            Motion::GotoLine(line) => self.buffer.move_to_line_keep_col(line),
            Motion::WordStart(WordKind::Small) => {
                for _ in 0..reps {
                    self.buffer.move_word_start_small();
                }
            }
            Motion::WordStart(WordKind::Big) => {
                for _ in 0..reps {
                    self.buffer.move_word_start_big();
                }
            }
            Motion::WordEnd(WordKind::Small) => {
                for _ in 0..reps {
                    self.buffer.move_word_end_small();
                }
            }
            Motion::WordEnd(WordKind::Big) => {
                for _ in 0..reps {
                    self.buffer.move_word_end_big();
                }
            }
            Motion::WordBack(WordKind::Small) => {
                for _ in 0..reps {
                    self.buffer.move_word_back_small();
                }
            }
            Motion::WordBack(WordKind::Big) => {
                for _ in 0..reps {
                    self.buffer.move_word_back_big();
                }
            }
            Motion::MatchPair => {
                for _ in 0..reps {
                    let saved = self.buffer.cursor();
                    if !self.buffer.move_match_pair() {
                        self.buffer.set_cursor(saved.0, saved.1);
                        break;
                    }
                }
            }
        }
    }
}

fn invert_dir(dir: FindDir) -> FindDir {
    match dir {
        FindDir::Forward => FindDir::Backward,
        FindDir::Backward => FindDir::Forward,
    }
}
