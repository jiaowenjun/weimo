use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::app::{Action, App};

pub(super) fn handle_key(app: &mut App, key: KeyEvent) -> anyhow::Result<()> {
    if is_blocked_vertical_arrow(key) {
        return Ok(());
    }

    if app.command_dock_binding().matches_any_chord(key) {
        return app.dispatch([Action::ToggleCommandDock]);
    }
    if app.config.keymap.global.toggle_help.matches_any_chord(key) {
        return app.dispatch([Action::ToggleHelp]);
    }

    if matches!(key.code, KeyCode::Esc) && !app.ui.main.tag_state.is_search_active() {
        return app.dispatch([Action::CloseTagPicker]);
    }

    let Some(ev) = app.ui.main.tag_state.handle_default_key(key) else {
        return Ok(());
    };
    if matches!(ev, crate::tui::ratatui_tree::TreeEvent::Activated { .. }) {
        app.dispatch([Action::ActivateSelectedTag])?;
    }
    Ok(())
}

fn is_blocked_vertical_arrow(key: KeyEvent) -> bool {
    key.kind == KeyEventKind::Press
        && key.modifiers.is_empty()
        && matches!(key.code, KeyCode::Up | KeyCode::Down)
}
