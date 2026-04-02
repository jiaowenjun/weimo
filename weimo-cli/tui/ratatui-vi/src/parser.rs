use crate::tui::ratatui_vi::command::{CmdlineAction, CmdlineKind, Command, InsertStart};
use crate::tui::ratatui_vi::core::EditInput;
use crate::tui::ratatui_vi::motion::{FindDir, Motion, WordKind};
use crate::tui::ratatui_vi::operator::Operator;
use crate::tui::ratatui_vi::range::RangeSpec;
use crate::tui::ratatui_vi::register::RegisterId;
use crate::tui::ratatui_vi::search::SearchDir;
use crate::tui::ratatui_vi::text_object::TextObject;
use crate::tui::ratatui_vi::vi::{ViKey, ViKeyCode, ViMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindKind {
    FindForward,
    FindBackward,
    TillForward,
    TillBackward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LastFind {
    pub dir: FindDir,
    pub target: char,
    pub till: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MotionPrefix {
    G,
    Find(FindKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextObjectPrefix {
    Inner,
    Around,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PendingState {
    Operator {
        op: Operator,
        op_count: u16,
        range_count: u16,
        motion_prefix: Option<MotionPrefix>,
        text_object_prefix: Option<TextObjectPrefix>,
    },
    GPrefix {
        count: u16,
    },
    Replace {
        count: u16,
    },
    Find {
        kind: FindKind,
        count: u16,
    },
    RegisterSelect,
}

#[derive(Debug, Clone)]
pub(crate) struct InputState {
    pending: Option<PendingState>,
    count_prefix: u16,
    active_register: RegisterId,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            pending: None,
            count_prefix: 0,
            active_register: RegisterId::Unnamed,
        }
    }
}

impl InputState {
    pub(crate) fn clear_pending(&mut self) {
        self.pending = None;
    }
}

pub(crate) fn parse_key(mode: ViMode, key: ViKey, input: &mut InputState) -> Option<Command> {
    match mode {
        ViMode::Cmdline => parse_cmdline(key),
        ViMode::Insert => parse_insert(key),
        ViMode::Normal => parse_normal(key, input),
        ViMode::VisualLine => parse_visual_line(key, input),
        ViMode::VisualChar => parse_visual_char(key, input),
    }
}

fn parse_cmdline(key: ViKey) -> Option<Command> {
    match key.code {
        ViKeyCode::Esc => Some(Command::Cmdline(CmdlineAction::Cancel)),
        ViKeyCode::Enter => Some(Command::Cmdline(CmdlineAction::Execute)),
        ViKeyCode::Backspace => Some(Command::Cmdline(CmdlineAction::Backspace)),
        ViKeyCode::Char(c) if !key.modifiers.ctrl && !key.modifiers.alt => {
            Some(Command::Cmdline(CmdlineAction::Push(c)))
        }
        _ => Some(Command::Nop),
    }
}

fn parse_insert(key: ViKey) -> Option<Command> {
    match key.code {
        ViKeyCode::Esc => Some(Command::ExitInsert),
        _ => to_edit_input(key)
            .map(Command::InsertInput)
            .or(Some(Command::Nop)),
    }
}

fn parse_normal(key: ViKey, input: &mut InputState) -> Option<Command> {
    if let Some(cmd) = parse_pending_operator_key(key, input) {
        return Some(cmd);
    }

    if let Some(d) = digit_from_key(key)
        && (d != 0 || input.count_prefix != 0)
    {
        input.count_prefix = input.count_prefix.saturating_mul(10).saturating_add(d);
        return Some(Command::Nop);
    }

    match key.code {
        ViKeyCode::Esc => {
            input.pending = None;
            input.count_prefix = 0;
            Some(Command::CancelNormal)
        }
        ViKeyCode::Char('h') | ViKeyCode::Left => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharLeft,
                count: n,
            })
        }
        ViKeyCode::Char('j') | ViKeyCode::Down => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineDown,
                count: n,
            })
        }
        ViKeyCode::Char('k') | ViKeyCode::Up => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineUp,
                count: n,
            })
        }
        ViKeyCode::Char('l') | ViKeyCode::Right => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharRight,
                count: n,
            })
        }
        ViKeyCode::Home | ViKeyCode::Char('0')
            if key.is_plain_char('0') || key.code == ViKeyCode::Home =>
        {
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineStart,
                count: 1,
            })
        }
        ViKeyCode::End | ViKeyCode::Char('$')
            if key.is_plain_char('$') || key.code == ViKeyCode::End =>
        {
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineEnd,
                count: 1,
            })
        }
        ViKeyCode::Char('^') if key.is_plain_char('^') => {
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::FirstNonWhitespace,
                count: 1,
            })
        }
        ViKeyCode::Char('{') if key.is_plain_char('{') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::ParagraphBackward,
                count: n,
            })
        }
        ViKeyCode::Char('}') if key.is_plain_char('}') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::ParagraphForward,
                count: n,
            })
        }
        ViKeyCode::Char('%') if key.is_plain_char('%') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::MatchPair,
                count: n,
            })
        }
        ViKeyCode::Char('i') if key.is_plain_char('i') => {
            input.count_prefix = 0;
            Some(Command::EnterInsert(InsertStart::AtCursor))
        }
        ViKeyCode::Char('a') if key.is_plain_char('a') => {
            input.count_prefix = 0;
            Some(Command::EnterInsert(InsertStart::AfterCursor))
        }
        ViKeyCode::Char('A') if key.is_plain_char('A') => {
            input.count_prefix = 0;
            Some(Command::EnterInsert(InsertStart::LineEnd))
        }
        ViKeyCode::Char('I') if key.is_plain_char('I') => {
            input.count_prefix = 0;
            Some(Command::EnterInsert(InsertStart::FirstNonWhitespace))
        }
        ViKeyCode::Char('S') if key.is_plain_char('S') => {
            input.count_prefix = 0;
            Some(Command::EnterInsert(InsertStart::ReplaceLine))
        }
        ViKeyCode::Char('o') if key.is_plain_char('o') => {
            input.count_prefix = 0;
            Some(Command::EnterInsert(InsertStart::NewLineBelow))
        }
        ViKeyCode::Char('O') if key.is_plain_char('O') => {
            input.count_prefix = 0;
            Some(Command::EnterInsert(InsertStart::NewLineAbove))
        }
        ViKeyCode::Char('V') if key.is_plain_char('V') => {
            input.count_prefix = 0;
            input.pending = None;
            Some(Command::EnterVisualLine)
        }
        ViKeyCode::Char('v') if key.is_plain_char('v') => {
            input.count_prefix = 0;
            input.pending = None;
            Some(Command::EnterVisualChar)
        }
        ViKeyCode::Char(':') if key.is_plain_char(':') => {
            input.count_prefix = 0;
            input.pending = None;
            Some(Command::EnterCmdline(CmdlineKind::Ex))
        }
        ViKeyCode::Char('/') if key.is_plain_char('/') => {
            input.count_prefix = 0;
            input.pending = None;
            Some(Command::EnterCmdline(CmdlineKind::Search(
                SearchDir::Forward,
            )))
        }
        ViKeyCode::Char('d') if key.is_plain_char('d') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Operator {
                op: Operator::Delete,
                op_count,
                range_count: 0,
                motion_prefix: None,
                text_object_prefix: None,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('c') if key.is_plain_char('c') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Operator {
                op: Operator::Change,
                op_count,
                range_count: 0,
                motion_prefix: None,
                text_object_prefix: None,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('C') if key.is_plain_char('C') => {
            input.count_prefix = 0;
            Some(Command::ChangeToLineEnd)
        }
        ViKeyCode::Char('D') if key.is_plain_char('D') => {
            input.count_prefix = 0;
            Some(Command::DeleteToLineEnd)
        }
        ViKeyCode::Char('r') if key.is_plain_char('r') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Replace { count });
            Some(Command::Nop)
        }
        ViKeyCode::Char('x') if key.is_plain_char('x') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::DeleteChars {
                before: false,
                count,
            })
        }
        ViKeyCode::Char('X') if key.is_plain_char('X') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::DeleteChars {
                before: true,
                count,
            })
        }
        ViKeyCode::Char('s') if key.is_plain_char('s') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Substitute { count })
        }
        ViKeyCode::Char('J') if key.is_plain_char('J') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::JoinLines { count })
        }
        ViKeyCode::Char('y') if key.is_plain_char('y') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Operator {
                op: Operator::Yank,
                op_count,
                range_count: 0,
                motion_prefix: None,
                text_object_prefix: None,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('Y') if key.is_plain_char('Y') => {
            input.count_prefix = 0;
            Some(Command::YankLines { count: 1 })
        }
        ViKeyCode::Char('f') if key.is_plain_char('f') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::FindForward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('F') if key.is_plain_char('F') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::FindBackward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('t') if key.is_plain_char('t') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::TillForward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('T') if key.is_plain_char('T') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::TillBackward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('p') if key.is_plain_char('p') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Paste {
                before: false,
                count,
            })
        }
        ViKeyCode::Char('P') if key.is_plain_char('P') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Paste {
                before: true,
                count,
            })
        }
        ViKeyCode::Char(';') if key.is_plain_char(';') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharFind {
                    dir: FindDir::Forward,
                    target: '\0',
                    till: false,
                },
                count,
            })
        }
        ViKeyCode::Char(',') if key.is_plain_char(',') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharFind {
                    dir: FindDir::Backward,
                    target: '\0',
                    till: false,
                },
                count,
            })
        }
        ViKeyCode::Char('u') if key.is_plain_char('u') => {
            input.count_prefix = 0;
            Some(Command::Undo)
        }
        ViKeyCode::Char('g') if key.is_plain_char('g') => {
            let count = input.count_prefix;
            input.count_prefix = 0;
            input.pending = Some(PendingState::GPrefix { count });
            Some(Command::Nop)
        }
        ViKeyCode::Char('G') if key.is_plain_char('G') => {
            let n = input.count_prefix;
            input.count_prefix = 0;
            Some(Command::Move {
                motion: if n > 0 {
                    Motion::GotoLine(n.saturating_sub(1) as usize)
                } else {
                    Motion::LastLine
                },
                count: 1,
            })
        }
        ViKeyCode::Char('w') if key.is_plain_char('w') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordStart(WordKind::Small),
                count: n,
            })
        }
        ViKeyCode::Char('W') if key.is_plain_char('W') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordStart(WordKind::Big),
                count: n,
            })
        }
        ViKeyCode::Char('e') if key.is_plain_char('e') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordEnd(WordKind::Small),
                count: n,
            })
        }
        ViKeyCode::Char('E') if key.is_plain_char('E') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordEnd(WordKind::Big),
                count: n,
            })
        }
        ViKeyCode::Char('b') if key.is_plain_char('b') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordBack(WordKind::Small),
                count: n,
            })
        }
        ViKeyCode::Char('B') if key.is_plain_char('B') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordBack(WordKind::Big),
                count: n,
            })
        }
        ViKeyCode::Char('n') if key.is_plain_char('n') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::SearchRepeat {
                reverse: false,
                count,
            })
        }
        ViKeyCode::Char('N') if key.is_plain_char('N') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::SearchRepeat {
                reverse: true,
                count,
            })
        }
        ViKeyCode::Char('"') if key.is_plain_char('"') => {
            input.pending = Some(PendingState::RegisterSelect);
            Some(Command::Nop)
        }
        ViKeyCode::Char('.') if key.is_plain_char('.') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::RepeatLastChange { count })
        }
        _ => Some(Command::Nop),
    }
}

fn parse_visual_line(key: ViKey, input: &mut InputState) -> Option<Command> {
    if key.code == ViKeyCode::Esc {
        input.pending = None;
        input.count_prefix = 0;
        return Some(Command::ExitVisual);
    }

    if let Some(PendingState::GPrefix { count }) = input.pending.take()
        && key.is_plain_char('g')
    {
        return Some(Command::Move {
            motion: if count > 0 {
                Motion::GotoLine(count.saturating_sub(1) as usize)
            } else {
                Motion::FirstLine
            },
            count: 1,
        });
    }

    if let Some(d) = digit_from_key(key)
        && (d != 0 || input.count_prefix != 0)
    {
        input.count_prefix = input.count_prefix.saturating_mul(10).saturating_add(d);
        return Some(Command::Nop);
    }

    match key.code {
        ViKeyCode::Char('V') if key.is_plain_char('V') => {
            input.pending = None;
            input.count_prefix = 0;
            Some(Command::ExitVisual)
        }
        ViKeyCode::Char('j') | ViKeyCode::Down => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineDown,
                count: n,
            })
        }
        ViKeyCode::Char('k') | ViKeyCode::Up => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineUp,
                count: n,
            })
        }
        ViKeyCode::Char('g') if key.is_plain_char('g') => {
            let count = input.count_prefix;
            input.count_prefix = 0;
            input.pending = Some(PendingState::GPrefix { count });
            Some(Command::Nop)
        }
        ViKeyCode::Char('G') if key.is_plain_char('G') => {
            let n = input.count_prefix;
            input.count_prefix = 0;
            Some(Command::Move {
                motion: if n > 0 {
                    Motion::GotoLine(n.saturating_sub(1) as usize)
                } else {
                    Motion::LastLine
                },
                count: 1,
            })
        }
        ViKeyCode::Char('d') if key.is_plain_char('d') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Delete,
                op_count,
            })
        }
        ViKeyCode::Char('x') | ViKeyCode::Char('X')
            if key.is_plain_char('x') || key.is_plain_char('X') =>
        {
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Delete,
                op_count: 1,
            })
        }
        ViKeyCode::Char('y') if key.is_plain_char('y') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Yank,
                op_count,
            })
        }
        ViKeyCode::Char('c') if key.is_plain_char('c') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Change,
                op_count,
            })
        }
        _ => Some(Command::Nop),
    }
}

fn parse_visual_char(key: ViKey, input: &mut InputState) -> Option<Command> {
    if key.code == ViKeyCode::Esc {
        input.pending = None;
        input.count_prefix = 0;
        return Some(Command::ExitVisual);
    }

    if let Some(pending) = input.pending.take() {
        match pending {
            PendingState::GPrefix { count } => {
                if key.is_plain_char('g') {
                    return Some(Command::Move {
                        motion: if count > 0 {
                            Motion::GotoLine(count.saturating_sub(1) as usize)
                        } else {
                            Motion::FirstLine
                        },
                        count: 1,
                    });
                }
            }
            PendingState::Find { kind, count } => {
                if let Some(target) = key.is_plain_char_any() {
                    let (dir, till) = find_params(kind);
                    return Some(Command::Move {
                        motion: Motion::CharFind { dir, target, till },
                        count,
                    });
                }
                return Some(Command::Nop);
            }
            _ => {}
        }
    }

    if let Some(d) = digit_from_key(key)
        && (d != 0 || input.count_prefix != 0)
    {
        input.count_prefix = input.count_prefix.saturating_mul(10).saturating_add(d);
        return Some(Command::Nop);
    }

    match key.code {
        ViKeyCode::Char('v') if key.is_plain_char('v') => {
            input.pending = None;
            input.count_prefix = 0;
            Some(Command::ExitVisual)
        }
        ViKeyCode::Char('h') | ViKeyCode::Left => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharLeft,
                count: n,
            })
        }
        ViKeyCode::Char('j') | ViKeyCode::Down => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineDown,
                count: n,
            })
        }
        ViKeyCode::Char('k') | ViKeyCode::Up => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineUp,
                count: n,
            })
        }
        ViKeyCode::Char('l') | ViKeyCode::Right => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharRight,
                count: n,
            })
        }
        ViKeyCode::Home | ViKeyCode::Char('0')
            if key.is_plain_char('0') || key.code == ViKeyCode::Home =>
        {
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineStart,
                count: 1,
            })
        }
        ViKeyCode::End | ViKeyCode::Char('$')
            if key.is_plain_char('$') || key.code == ViKeyCode::End =>
        {
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::LineEnd,
                count: 1,
            })
        }
        ViKeyCode::Char('^') if key.is_plain_char('^') => {
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::FirstNonWhitespace,
                count: 1,
            })
        }
        ViKeyCode::Char('{') if key.is_plain_char('{') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::ParagraphBackward,
                count: n,
            })
        }
        ViKeyCode::Char('}') if key.is_plain_char('}') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::ParagraphForward,
                count: n,
            })
        }
        ViKeyCode::Char('%') if key.is_plain_char('%') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::MatchPair,
                count: n,
            })
        }
        ViKeyCode::Char('g') if key.is_plain_char('g') => {
            let count = input.count_prefix;
            input.count_prefix = 0;
            input.pending = Some(PendingState::GPrefix { count });
            Some(Command::Nop)
        }
        ViKeyCode::Char('G') if key.is_plain_char('G') => {
            let n = input.count_prefix;
            input.count_prefix = 0;
            Some(Command::Move {
                motion: if n > 0 {
                    Motion::GotoLine(n.saturating_sub(1) as usize)
                } else {
                    Motion::LastLine
                },
                count: 1,
            })
        }
        ViKeyCode::Char('w') if key.is_plain_char('w') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordStart(WordKind::Small),
                count: n,
            })
        }
        ViKeyCode::Char('W') if key.is_plain_char('W') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordStart(WordKind::Big),
                count: n,
            })
        }
        ViKeyCode::Char('e') if key.is_plain_char('e') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordEnd(WordKind::Small),
                count: n,
            })
        }
        ViKeyCode::Char('E') if key.is_plain_char('E') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordEnd(WordKind::Big),
                count: n,
            })
        }
        ViKeyCode::Char('b') if key.is_plain_char('b') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordBack(WordKind::Small),
                count: n,
            })
        }
        ViKeyCode::Char('B') if key.is_plain_char('B') => {
            let n = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::WordBack(WordKind::Big),
                count: n,
            })
        }
        ViKeyCode::Char('f') if key.is_plain_char('f') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::FindForward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('F') if key.is_plain_char('F') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::FindBackward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('t') if key.is_plain_char('t') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::TillForward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char('T') if key.is_plain_char('T') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            input.pending = Some(PendingState::Find {
                kind: FindKind::TillBackward,
                count,
            });
            Some(Command::Nop)
        }
        ViKeyCode::Char(';') if key.is_plain_char(';') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharFind {
                    dir: FindDir::Forward,
                    target: '\0',
                    till: false,
                },
                count,
            })
        }
        ViKeyCode::Char(',') if key.is_plain_char(',') => {
            let count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::Move {
                motion: Motion::CharFind {
                    dir: FindDir::Backward,
                    target: '\0',
                    till: false,
                },
                count,
            })
        }
        ViKeyCode::Char('d') if key.is_plain_char('d') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Delete,
                op_count,
            })
        }
        ViKeyCode::Char('x') | ViKeyCode::Char('X')
            if key.is_plain_char('x') || key.is_plain_char('X') =>
        {
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Delete,
                op_count: 1,
            })
        }
        ViKeyCode::Char('y') if key.is_plain_char('y') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Yank,
                op_count,
            })
        }
        ViKeyCode::Char('c') if key.is_plain_char('c') => {
            let op_count = input.count_prefix.max(1);
            input.count_prefix = 0;
            Some(Command::VisualOperator {
                op: Operator::Change,
                op_count,
            })
        }
        _ => Some(Command::Nop),
    }
}

fn parse_pending_operator_key(key: ViKey, input: &mut InputState) -> Option<Command> {
    let pending = input.pending.take()?;

    if key.code == ViKeyCode::Esc {
        input.pending = None;
        input.count_prefix = 0;
        return Some(Command::CancelNormal);
    }

    match pending {
        PendingState::GPrefix { count } => {
            if key.is_plain_char('g') {
                return Some(Command::Move {
                    motion: if count > 0 {
                        Motion::GotoLine(count.saturating_sub(1) as usize)
                    } else {
                        Motion::FirstLine
                    },
                    count: 1,
                });
            }
            input.pending = None;
            None
        }
        PendingState::RegisterSelect => {
            if let Some(c) = key.is_plain_char_any()
                && let Some(id) = RegisterId::named(c)
            {
                input.active_register = id;
                return Some(Command::SelectRegister(id));
            }
            input.pending = None;
            Some(Command::Nop)
        }
        PendingState::Replace { count } => {
            if let Some(c) = key.is_plain_char_any() {
                return Some(Command::ReplaceChar { ch: c, count });
            }
            Some(Command::Nop)
        }
        PendingState::Find { kind, count } => {
            if let Some(target) = key.is_plain_char_any() {
                let (dir, till) = find_params(kind);
                return Some(Command::Move {
                    motion: Motion::CharFind { dir, target, till },
                    count,
                });
            }
            Some(Command::Nop)
        }
        PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix,
            text_object_prefix,
        } => parse_operator_pending_key(
            key,
            input,
            op,
            op_count,
            range_count,
            motion_prefix,
            text_object_prefix,
        ),
    }
}

fn parse_operator_pending_key(
    key: ViKey,
    input: &mut InputState,
    op: Operator,
    op_count: u16,
    range_count: u16,
    motion_prefix: Option<MotionPrefix>,
    text_object_prefix: Option<TextObjectPrefix>,
) -> Option<Command> {
    if let Some(MotionPrefix::Find(kind)) = motion_prefix {
        if let Some(target) = key.is_plain_char_any() {
            let (dir, till) = find_params(kind);
            let reps = range_count.max(1);
            let total = multiply_counts(op_count, reps);
            return Some(Command::Operator {
                op,
                op_count: 1,
                range: RangeSpec::Motion {
                    motion: Motion::CharFind { dir, target, till },
                    count: total,
                },
            });
        }
        return Some(Command::Nop);
    }

    if let Some(prefix) = text_object_prefix {
        if let Some(c) = key.is_plain_char_any()
            && c == 'w'
        {
            let obj = match prefix {
                TextObjectPrefix::Inner => TextObject::InnerWord,
                TextObjectPrefix::Around => TextObject::AroundWord,
            };
            let reps = range_count.max(1);
            let total = multiply_counts(op_count, 1);
            return Some(Command::TextObjectOp {
                op,
                op_count: total,
                object: obj,
                count: reps,
            });
        }
        return Some(Command::Nop);
    }

    if let Some(d) = digit_from_key(key)
        && (d != 0 || range_count != 0)
    {
        let range_count = range_count.saturating_mul(10).saturating_add(d);
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix,
            text_object_prefix,
        });
        return Some(Command::Nop);
    }

    if let Some(MotionPrefix::G) = motion_prefix {
        if key.is_plain_char('g') {
            return Some(Command::Operator {
                op,
                op_count,
                range: RangeSpec::Motion {
                    motion: Motion::FirstLine,
                    count: 1,
                },
            });
        }
        return Some(Command::Nop);
    }

    if key.is_plain_char('g') {
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix: Some(MotionPrefix::G),
            text_object_prefix: None,
        });
        return Some(Command::Nop);
    }

    if key.is_plain_char('f') {
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix: Some(MotionPrefix::Find(FindKind::FindForward)),
            text_object_prefix: None,
        });
        return Some(Command::Nop);
    }
    if key.is_plain_char('F') {
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix: Some(MotionPrefix::Find(FindKind::FindBackward)),
            text_object_prefix: None,
        });
        return Some(Command::Nop);
    }
    if key.is_plain_char('t') {
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix: Some(MotionPrefix::Find(FindKind::TillForward)),
            text_object_prefix: None,
        });
        return Some(Command::Nop);
    }
    if key.is_plain_char('T') {
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix: Some(MotionPrefix::Find(FindKind::TillBackward)),
            text_object_prefix: None,
        });
        return Some(Command::Nop);
    }

    if key.is_plain_char('i') {
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix: None,
            text_object_prefix: Some(TextObjectPrefix::Inner),
        });
        return Some(Command::Nop);
    }
    if key.is_plain_char('a') {
        input.pending = Some(PendingState::Operator {
            op,
            op_count,
            range_count,
            motion_prefix: None,
            text_object_prefix: Some(TextObjectPrefix::Around),
        });
        return Some(Command::Nop);
    }

    if op == Operator::Delete && key.is_plain_char('d') {
        return Some(Command::DeleteLines {
            count: op_count.max(1),
        });
    }
    if op == Operator::Change && key.is_plain_char('c') {
        return Some(Command::ChangeLines {
            count: op_count.max(1),
        });
    }
    if op == Operator::Yank && key.is_plain_char('y') {
        return Some(Command::YankLines {
            count: op_count.max(1),
        });
    }

    if let Some((motion, reps)) = parse_operator_motion(key, range_count) {
        let total = multiply_counts(op_count, reps);
        return Some(Command::Operator {
            op,
            op_count: 1,
            range: RangeSpec::Motion {
                motion,
                count: total,
            },
        });
    }

    Some(Command::Nop)
}

fn digit_from_key(key: ViKey) -> Option<u16> {
    let c = key.is_plain_char_any()?;
    if !c.is_ascii_digit() {
        return None;
    }
    Some(c.to_digit(10)? as u16)
}

fn multiply_counts(a: u16, b: u16) -> u16 {
    let v = (a as u32).saturating_mul(b as u32);
    v.min(u16::MAX as u32) as u16
}

fn find_params(kind: FindKind) -> (FindDir, bool) {
    match kind {
        FindKind::FindForward => (FindDir::Forward, false),
        FindKind::FindBackward => (FindDir::Backward, false),
        FindKind::TillForward => (FindDir::Forward, true),
        FindKind::TillBackward => (FindDir::Backward, true),
    }
}

fn parse_operator_motion(key: ViKey, motion_count: u16) -> Option<(Motion, u16)> {
    match key.code {
        ViKeyCode::Char('w') if key.is_plain_char('w') => {
            Some((Motion::WordStart(WordKind::Small), motion_count.max(1)))
        }
        ViKeyCode::Char('W') if key.is_plain_char('W') => {
            Some((Motion::WordStart(WordKind::Big), motion_count.max(1)))
        }
        ViKeyCode::Char('e') if key.is_plain_char('e') => {
            Some((Motion::WordEnd(WordKind::Small), motion_count.max(1)))
        }
        ViKeyCode::Char('E') if key.is_plain_char('E') => {
            Some((Motion::WordEnd(WordKind::Big), motion_count.max(1)))
        }
        ViKeyCode::Char('b') if key.is_plain_char('b') => {
            Some((Motion::WordBack(WordKind::Small), motion_count.max(1)))
        }
        ViKeyCode::Char('B') if key.is_plain_char('B') => {
            Some((Motion::WordBack(WordKind::Big), motion_count.max(1)))
        }
        ViKeyCode::Char('h') if key.is_plain_char('h') => {
            Some((Motion::CharLeft, motion_count.max(1)))
        }
        ViKeyCode::Left => Some((Motion::CharLeft, motion_count.max(1))),
        ViKeyCode::Char('l') if key.is_plain_char('l') => {
            Some((Motion::CharRight, motion_count.max(1)))
        }
        ViKeyCode::Right => Some((Motion::CharRight, motion_count.max(1))),
        ViKeyCode::Char('k') if key.is_plain_char('k') => {
            Some((Motion::LineUp, motion_count.max(1)))
        }
        ViKeyCode::Up => Some((Motion::LineUp, motion_count.max(1))),
        ViKeyCode::Char('j') if key.is_plain_char('j') => {
            Some((Motion::LineDown, motion_count.max(1)))
        }
        ViKeyCode::Down => Some((Motion::LineDown, motion_count.max(1))),
        ViKeyCode::Home => Some((Motion::LineStart, 1)),
        ViKeyCode::Char('0') if key.is_plain_char('0') => Some((Motion::LineStart, 1)),
        ViKeyCode::Char('^') if key.is_plain_char('^') => Some((Motion::FirstNonWhitespace, 1)),
        ViKeyCode::Char('{') if key.is_plain_char('{') => {
            Some((Motion::ParagraphBackward, motion_count.max(1)))
        }
        ViKeyCode::Char('}') if key.is_plain_char('}') => {
            Some((Motion::ParagraphForward, motion_count.max(1)))
        }
        ViKeyCode::Char('%') if key.is_plain_char('%') => {
            Some((Motion::MatchPair, motion_count.max(1)))
        }
        ViKeyCode::End => Some((Motion::LineEnd, 1)),
        ViKeyCode::Char('$') if key.is_plain_char('$') => Some((Motion::LineEnd, 1)),
        ViKeyCode::Char('G') if key.is_plain_char('G') => {
            if motion_count > 0 {
                Some((Motion::GotoLine(motion_count.saturating_sub(1) as usize), 1))
            } else {
                Some((Motion::LastLine, 1))
            }
        }
        _ => None,
    }
}

fn to_edit_input(key: ViKey) -> Option<EditInput> {
    match key.code {
        ViKeyCode::Char(c) if !key.modifiers.ctrl && !key.modifiers.alt => {
            Some(EditInput::InsertChar(c))
        }
        ViKeyCode::Enter => Some(EditInput::Enter),
        ViKeyCode::Backspace => Some(EditInput::Backspace),
        ViKeyCode::Delete => Some(EditInput::Delete),
        ViKeyCode::Left => Some(EditInput::Left),
        ViKeyCode::Right => Some(EditInput::Right),
        ViKeyCode::Up => Some(EditInput::Up),
        ViKeyCode::Down => Some(EditInput::Down),
        ViKeyCode::Home => Some(EditInput::Home),
        ViKeyCode::End => Some(EditInput::End),
        _ => None,
    }
}
