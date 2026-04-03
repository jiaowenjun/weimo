use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::app::{Action, App};

impl App {
    pub(crate) fn on_key_memos(&mut self, key: KeyEvent) -> Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        if matches!(key.code, KeyCode::Char('/')) && key.modifiers.is_empty() {
            self.clear_pending_g();
            self.open_memo_search();
            return Ok(());
        }

        let km = self.config.keymap.main.memos.clone();
        if self.memo_jump_top_double_press_matches(key) {
            use std::time::{Duration, Instant};

            self.handle_double_g(Instant::now(), Duration::from_millis(400), |app| {
                let _ = app.select_loaded_memo_row(0);
            });
            return Ok(());
        }

        if km.jump_bottom.matches_any_chord(key) {
            self.clear_pending_g();
            let len = self.state.main.memos.len();
            if len == 0 {
                return Ok(());
            }
            let _ = self.select_loaded_memo_row(len - 1);
            return Ok(());
        }

        if km.jump_top.matches_any_chord(key) {
            self.clear_pending_g();
            let _ = self.select_loaded_memo_row(0);
            return Ok(());
        }

        if km.page_up.matches_any_chord(key) || km.page_down.matches_any_chord(key) {
            self.clear_pending_g();
            let len = self.state.main.memos.len();
            if len == 0 {
                return Ok(());
            }
            let cur = self.state.main.selected_memo_row.unwrap_or(0).min(len - 1);
            let step = (self.layout.main.memo_list_visible_rows as usize)
                .saturating_sub(1)
                .max(1);
            let next = if km.page_up.matches_any_chord(key) {
                cur.saturating_sub(step)
            } else {
                (cur + step).min(len - 1)
            };
            let _ = self.select_loaded_memo_row(next);
            return Ok(());
        }

        if km.up.matches_any_chord(key) {
            self.clear_pending_g();
            self.memos_prev();
            return Ok(());
        }

        if km.down.matches_any_chord(key) {
            self.clear_pending_g();
            self.memos_next();
            return Ok(());
        }

        if km.open_preview.matches_any_chord(key) {
            self.clear_pending_g();
            let id = self
                .state
                .main
                .selected_memo_row
                .and_then(|i| self.state.main.memos.get(i).map(|m| m.id));
            let Some(id) = id else {
                return Ok(());
            };
            self.dispatch([Action::OpenMemoPreview(id)])?;
            return Ok(());
        }

        if km.focus_tags.matches_any_chord(key) {
            self.clear_pending_g();
            self.focus_sidebar();
            return Ok(());
        }

        self.clear_pending_g();
        Ok(())
    }

    pub(super) fn reset_pending_g_for_memo_key(&mut self, key: KeyEvent) {
        if !self.memo_jump_top_double_press_matches(key) {
            self.state.main.pending_g_at = None;
        }
    }

    fn memo_jump_top_double_press_matches(&self, key: KeyEvent) -> bool {
        self.config
            .keymap
            .main
            .memos
            .jump_top
            .repeated_double_press_chord()
            .map(|ch| ch.matches(key))
            .unwrap_or(false)
    }
}
