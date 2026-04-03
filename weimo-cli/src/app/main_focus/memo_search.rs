use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::App;

impl App {
    pub(crate) fn on_key_memo_search(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        match key.code {
            KeyCode::Esc => {
                self.clear_pending_g();
                self.cancel_memo_search_editing();
            }
            KeyCode::Enter => {
                self.clear_pending_g();
                self.apply_memo_search();
            }
            KeyCode::Backspace => {
                self.clear_pending_g();
                self.state.main.memo_search.draft.pop();
            }
            KeyCode::Char(ch)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::META) =>
            {
                self.clear_pending_g();
                self.state.main.memo_search.draft.push(ch);
            }
            _ => {}
        }

        Ok(())
    }
}
