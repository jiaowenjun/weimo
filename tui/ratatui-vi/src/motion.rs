#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordKind {
    Small,
    Big,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindDir {
    Forward,
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    WordStart(WordKind),
    WordEnd(WordKind),
    WordBack(WordKind),
    CharLeft,
    CharRight,
    LineUp,
    LineDown,
    LineStart,
    LineEnd,
    FirstNonWhitespace,
    ParagraphBackward,
    ParagraphForward,
    FirstLine,
    LastLine,
    GotoLine(usize),
    CharFind {
        dir: FindDir,
        target: char,
        till: bool,
    },
    MatchPair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MotionFlags {
    pub inclusive: bool,
    pub linewise: bool,
}

impl Motion {
    pub fn flags(self) -> MotionFlags {
        match self {
            Motion::WordStart(_) => MotionFlags {
                inclusive: false,
                linewise: false,
            },
            Motion::WordEnd(_) => MotionFlags {
                inclusive: true,
                linewise: false,
            },
            Motion::WordBack(_) => MotionFlags {
                inclusive: false,
                linewise: false,
            },
            Motion::CharLeft | Motion::CharRight => MotionFlags {
                inclusive: false,
                linewise: false,
            },
            Motion::LineUp | Motion::LineDown => MotionFlags {
                inclusive: true,
                linewise: true,
            },
            Motion::LineStart => MotionFlags {
                inclusive: false,
                linewise: false,
            },
            Motion::LineEnd => MotionFlags {
                inclusive: true,
                linewise: false,
            },
            Motion::FirstNonWhitespace => MotionFlags {
                inclusive: false,
                linewise: false,
            },
            Motion::ParagraphBackward | Motion::ParagraphForward => MotionFlags {
                inclusive: false,
                linewise: false,
            },
            Motion::FirstLine | Motion::LastLine => MotionFlags {
                inclusive: true,
                linewise: true,
            },
            Motion::GotoLine(_) => MotionFlags {
                inclusive: true,
                linewise: true,
            },
            Motion::CharFind { .. } => MotionFlags {
                inclusive: true,
                linewise: false,
            },
            Motion::MatchPair => MotionFlags {
                inclusive: true,
                linewise: false,
            },
        }
    }
}
