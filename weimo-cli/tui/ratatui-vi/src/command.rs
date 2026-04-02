use crate::tui::ratatui_vi::motion::Motion;
use crate::tui::ratatui_vi::operator::Operator;
use crate::tui::ratatui_vi::range::RangeSpec;
use crate::tui::ratatui_vi::register::RegisterId;
use crate::tui::ratatui_vi::search::SearchDir;
use crate::tui::ratatui_vi::text_object::TextObject;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertStart {
    AtCursor,
    AfterCursor,
    LineEnd,
    FirstNonWhitespace,
    NewLineBelow,
    NewLineAbove,
    ReplaceLine,
    Substitute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CmdlineKind {
    Ex,
    Search(SearchDir),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CmdlineAction {
    Cancel,
    Backspace,
    Push(char),
    Execute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Nop,
    CancelNormal,
    EnterVisualLine,
    EnterVisualChar,
    ExitVisual,
    Move {
        motion: Motion,
        count: u16,
    },
    Operator {
        op: Operator,
        op_count: u16,
        range: RangeSpec,
    },
    VisualOperator {
        op: Operator,
        op_count: u16,
    },
    DeleteLines {
        count: u16,
    },
    YankLines {
        count: u16,
    },
    ChangeLines {
        count: u16,
    },
    DeleteToLineEnd,
    ChangeToLineEnd,
    ReplaceChar {
        ch: char,
        count: u16,
    },
    DeleteChars {
        before: bool,
        count: u16,
    },
    JoinLines {
        count: u16,
    },
    Paste {
        before: bool,
        count: u16,
    },
    Substitute {
        count: u16,
    },
    Undo,
    Redo,
    EnterCmdline(CmdlineKind),
    Cmdline(CmdlineAction),
    EnterInsert(InsertStart),
    ExitInsert,
    InsertInput(crate::tui::ratatui_vi::core::EditInput),
    SearchRepeat {
        reverse: bool,
        count: u16,
    },
    SelectRegister(RegisterId),
    RepeatLastChange {
        count: u16,
    },
    TextObjectOp {
        op: Operator,
        op_count: u16,
        object: TextObject,
        count: u16,
    },
}
