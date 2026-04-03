use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};

use crate::app::{App, Focus};

impl App {
    pub(crate) fn preprocess_workspace_key(&mut self, key: KeyEvent) -> Result<bool> {
        if self.state.main.focus == Focus::MemoList {
            self.reset_pending_g_for_memo_key(key);

            if self.state.main.memo_search.editing {
                self.on_key_memo_search(key)?;
                return Ok(true);
            }

            if matches!(key.code, KeyCode::Esc)
                && key.modifiers.is_empty()
                && self.state.main.memo_search.applied.is_some()
            {
                self.clear_memo_search();
                return Ok(true);
            }
        }

        if self.state.main.focus == Focus::Sidebar && self.ui.main.tag_state.is_search_active() {
            self.on_key_tags(key)?;
            return Ok(true);
        }

        Ok(false)
    }

    pub(crate) fn route_workspace_focus_key(&mut self, key: KeyEvent) -> Result<()> {
        match self.state.main.focus {
            Focus::Sidebar => self.on_key_tags(key)?,
            Focus::MemoList => self.on_key_memos(key)?,
            Focus::Preview => {}
        }
        Ok(())
    }
}
