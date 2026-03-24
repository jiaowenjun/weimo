use anyhow::Result;
use crossterm::event::KeyEvent;

use ratatui_vi::{ViEffect, ViMode};

use super::super::{App, Confirm, EditorViewMode, SaveOnSuccess, Screen};

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    let km = &app.config.keymap.screen.editor;
    if km.toggle_preview.matches_any_chord(key) {
        app.state.editor.view_mode = match app.state.editor.view_mode {
            EditorViewMode::Edit => {
                app.state.editor.preview_scroll = 0;
                app.state.editor.preview_max_scroll = 0;
                app.state.global.status = "预览模式".to_string();
                EditorViewMode::Preview
            }
            EditorViewMode::Preview => {
                app.state.global.status = "编辑模式".to_string();
                EditorViewMode::Edit
            }
        };
        return Ok(());
    }

    if app.state.editor.view_mode == EditorViewMode::Preview {
        if km.preview_exit.matches_any_chord(key) {
            app.state.editor.view_mode = EditorViewMode::Edit;
            app.state.global.status = "编辑模式".to_string();
            return Ok(());
        }
        if km.preview_scroll_up.matches_any_chord(key) {
            app.state.editor.preview_scroll = app.state.editor.preview_scroll.saturating_sub(1);
            return Ok(());
        }
        if km.preview_scroll_down.matches_any_chord(key) {
            let max = if app.state.editor.preview_max_scroll == 0 {
                u16::MAX
            } else {
                app.state.editor.preview_max_scroll
            };
            app.state.editor.preview_scroll =
                app.state.editor.preview_scroll.saturating_add(1).min(max);
            return Ok(());
        }
        if km.preview_page_up.matches_any_chord(key) {
            app.state.editor.preview_scroll = app.state.editor.preview_scroll.saturating_sub(10);
            return Ok(());
        }
        if km.preview_page_down.matches_any_chord(key) {
            let max = if app.state.editor.preview_max_scroll == 0 {
                u16::MAX
            } else {
                app.state.editor.preview_max_scroll
            };
            app.state.editor.preview_scroll =
                app.state.editor.preview_scroll.saturating_add(10).min(max);
            return Ok(());
        }
        if km.preview_scroll_top.matches_any_chord(key) {
            app.state.editor.preview_scroll = 0;
            return Ok(());
        }
        if km.preview_scroll_bottom.matches_any_chord(key) {
            app.state.editor.preview_scroll = if app.state.editor.preview_max_scroll == 0 {
                u16::MAX
            } else {
                app.state.editor.preview_max_scroll
            };
            return Ok(());
        }
        return Ok(());
    }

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
