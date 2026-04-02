use anyhow::Result;
use crossterm::event::KeyEvent;

use super::super::{App, PaletteAction, palette_input_char};

impl App {
    pub(super) fn open_command_dock(&mut self) {
        self.state.global.command_dock.palette =
            super::super::palette::PaletteState::new(self.palette_commands());
        self.state.global.command_dock.expanded = true;
    }

    pub(crate) fn close_command_dock(&mut self) {
        self.state.global.command_dock.expanded = false;
    }

    pub(super) fn toggle_command_dock(&mut self) {
        if self.command_dock_expanded() {
            self.close_command_dock();
        } else {
            self.open_command_dock();
        }
    }

    pub(super) fn handle_command_dock_key(&mut self, key: KeyEvent) -> Result<()> {
        let km = &self.config.keymap.overlay.palette;
        let palette_action = {
            let palette = &mut self.state.global.command_dock.palette;
            if km.close.matches_any_chord(key) {
                Some(PaletteAction::Close)
            } else if km.accept.matches_any_chord(key) {
                palette
                    .selected_id()
                    .map(|selected_id| PaletteAction::Submit(selected_id.to_string()))
            } else if km.up.matches_any_chord(key) {
                palette.move_up();
                None
            } else if km.down.matches_any_chord(key) {
                palette.move_down();
                None
            } else if km.backspace.matches_any_chord(key) {
                palette.backspace();
                None
            } else {
                if let Some(ch) = palette_input_char(key) {
                    palette.input_char(ch);
                }
                None
            }
        };

        match palette_action {
            None => {}
            Some(PaletteAction::Close) => self.close_command_dock(),
            Some(PaletteAction::Submit(selected_id)) => {
                let should_close_preview =
                    self.should_close_preview_after_palette_accept(&selected_id);
                self.close_command_dock();
                let actions = self.run_palette_item(&selected_id);
                self.dispatch(actions)?;
                if should_close_preview && self.preview_is_visible() {
                    self.close_memo_preview_overlay();
                }
            }
        }
        Ok(())
    }

    fn should_close_preview_after_palette_accept(&self, command: &str) -> bool {
        matches!(command, "select_tag" | "focus_memos")
    }
}
