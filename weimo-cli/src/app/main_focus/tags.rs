use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::app::App;

impl App {
    pub(crate) fn on_key_tags(&mut self, key: KeyEvent) -> Result<()> {
        if is_blocked_vertical_arrow(key) {
            return Ok(());
        }

        if self.ui.main.tag_state.is_search_active() {
            let Some(ev) = self.ui.main.tag_state.handle_default_key(key) else {
                return Ok(());
            };
            if matches!(ev, crate::tui::ratatui_tree::TreeEvent::Activated { .. }) {
                self.select_tag()?;
                self.focus_memo_list();
            }
            return Ok(());
        }

        let km = &self.config.keymap.screen.main;
        if km.focus_memos.matches_any_chord(key) {
            self.focus_memo_list();
            return Ok(());
        }

        let Some(ev) = self.ui.main.tag_state.handle_default_key(key) else {
            return Ok(());
        };
        if matches!(ev, crate::tui::ratatui_tree::TreeEvent::Activated { .. }) {
            self.select_tag()?;
            self.focus_memo_list();
        }
        Ok(())
    }
}

fn is_blocked_vertical_arrow(key: KeyEvent) -> bool {
    key.kind == KeyEventKind::Press
        && key.modifiers.is_empty()
        && matches!(key.code, KeyCode::Up | KeyCode::Down)
}
