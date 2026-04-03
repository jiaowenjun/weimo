use crossterm::event::KeyEvent;

use crate::app::{Action, App};

pub(super) fn actions_for_confirm_key(app: &App, key: KeyEvent) -> Vec<Action> {
    let km = &app.config.keymap.overlay.confirm;
    if km.yes.matches_any_chord(key) {
        return vec![Action::ConfirmYes];
    }
    if km.no.matches_any_chord(key) {
        return vec![Action::ConfirmNo];
    }
    Vec::new()
}

pub(super) fn actions_for_help_key(app: &App, key: KeyEvent) -> Vec<Action> {
    if app.command_dock_binding().matches_any_chord(key) {
        return vec![Action::ToggleCommandDock];
    }
    if app.config.keymap.global.toggle_help.matches_any_chord(key) {
        return vec![Action::ToggleHelp];
    }
    let km = &app.config.keymap.overlay.help;
    if km.close.matches_any_chord(key) {
        return vec![Action::CloseHelp];
    }
    if km.scroll_up.matches_any_chord(key) {
        return vec![Action::HelpScrollBy(-1)];
    }
    if km.scroll_down.matches_any_chord(key) {
        return vec![Action::HelpScrollBy(1)];
    }
    if km.page_up.matches_any_chord(key) {
        return vec![Action::HelpScrollBy(-10)];
    }
    if km.page_down.matches_any_chord(key) {
        return vec![Action::HelpScrollBy(10)];
    }
    if km.scroll_top.matches_any_chord(key) {
        return vec![Action::HelpScrollTop];
    }
    if km.scroll_bottom.matches_any_chord(key) {
        return vec![Action::HelpScrollBottom];
    }
    Vec::new()
}
