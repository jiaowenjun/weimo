use std::time::Instant;

use crossterm::event::KeyEvent;

use crate::app::Focus;
use crate::model::MemoId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ToggleHelp,
    CloseHelp,
    HelpScrollBy(i32),
    HelpScrollTop,
    HelpScrollBottom,
    OpenTagPicker,
    CloseTagPicker,
    SelectTag,
    ActivateSelectedTag,
    ConfirmYes,
    ConfirmNo,
    OpenPalette,
    PaletteHandle(KeyEvent),
    OpenMemoPreview(MemoId),
    CloseMemoPreview,
    ToggleMemoPreviewFullscreen,
    MemoPreviewScrollBy(i32),
    MemoPreviewScrollTop,
    MemoPreviewScrollBottom,
    MemoPreviewGPressed(Instant),
    MemoPreviewPrevMemo,
    MemoPreviewNextMemo,
    MemoPreviewJumpLastLoaded,
    Quit,
    RefreshAll,
    Logout,
    ToggleSidebar,
    SetFocus(Focus),
    StartCreateMemo,
    StartEditMemo,
    PromptDeleteSelected,
    ScreenKey(KeyEvent),
}
