use crossterm::event::KeyEvent;

use crate::app::{Action, App};

pub(super) fn actions_for_memo_preview_key(app: &App, key: KeyEvent) -> Vec<Action> {
    if app.command_dock_binding().matches_any_chord(key) {
        return vec![Action::ToggleCommandDock];
    }
    if app.config.keymap.global.toggle_help.matches_any_chord(key) {
        return vec![Action::ToggleHelp];
    }
    let km = &app.config.keymap.overlay.memo_preview;
    if km.close.matches_any_chord(key) {
        return vec![Action::CloseMemoPreview];
    }
    if km.fullscreen.matches_any_chord(key) {
        return vec![Action::ToggleMemoPreviewFullscreen];
    }
    if km.new_memo.matches_any_chord(key) {
        return vec![Action::StartCreateMemo];
    }
    if km.edit_memo.matches_any_chord(key) {
        return vec![Action::StartEditMemo];
    }
    if km.delete_memo.matches_any_chord(key) {
        return vec![Action::PromptDeleteSelected];
    }
    if km.refresh.matches_any_chord(key) {
        return vec![Action::RefreshAll];
    }
    if km.logout.matches_any_chord(key) {
        return vec![Action::Logout];
    }
    if km.prev_memo.matches_any_chord(key) {
        return vec![Action::MemoPreviewPrevMemo];
    }
    if km.next_memo.matches_any_chord(key) {
        return vec![Action::MemoPreviewNextMemo];
    }
    if km.scroll_up.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(-1)];
    }
    if km.scroll_down.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(1)];
    }
    if km.page_up.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(-10)];
    }
    if km.page_down.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(10)];
    }
    if km.scroll_top.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollTop];
    }
    if km.scroll_bottom.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBottom];
    }
    if km.jump_last_loaded.matches_any_chord(key) {
        return vec![Action::MemoPreviewJumpLastLoaded];
    }
    if let Some(ch) = km.jump_top.repeated_double_press_chord()
        && ch.matches(key)
    {
        use std::time::Instant;
        return vec![Action::MemoPreviewGPressed(Instant::now())];
    }
    Vec::new()
}
