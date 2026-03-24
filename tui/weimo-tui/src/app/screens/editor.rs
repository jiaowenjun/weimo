use anyhow::Result;
use crossterm::event::KeyEvent;

use ratatui_vi::{ViEffect, ViMode};

use super::super::{App, Confirm, SaveOnSuccess, Screen};

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    let km = &app.config.keymap.screen.editor;
    if km.exit_editor_normal.matches_any_chord(key) && app.state.editor.vim.mode() == ViMode::Normal
    {
        if app.state.editor.vim.dirty() {
            app.state
                .global
                .overlays
                .push_confirm(Confirm::DiscardEditor);
        } else {
            app.state.global.screen = Screen::Main;
            app.state.global.status = "已退出编辑器".to_string();
        }
        return Ok(());
    }

    let effects = app.state.editor.vim.handle_key(key.into());
    for effect in effects {
        match effect {
            ViEffect::RequestSave { exit_after } => {
                app.state.editor.save_on_success = if exit_after {
                    SaveOnSuccess::Exit
                } else {
                    SaveOnSuccess::Stay
                };
                return app.save_editor();
            }
            ViEffect::RequestExit => {
                app.state.global.screen = Screen::Main;
                app.state.global.status = "已退出编辑器".to_string();
            }
            ViEffect::OpenConfirmDiscard => {
                app.state
                    .global
                    .overlays
                    .push_confirm(Confirm::DiscardEditor);
            }
            ViEffect::Status(s) => {
                app.state.global.status = s;
            }
        }
    }
    Ok(())
}
