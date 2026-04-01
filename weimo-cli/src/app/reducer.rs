mod command_dock;
mod focus;
mod overlays;
mod preview;
mod render_feedback;

use anyhow::Result;
use crossterm::event::KeyEvent;

use crate::application::Action;

use super::{App, Screen, screens};

impl App {
    pub fn dispatch<I: IntoIterator<Item = Action>>(&mut self, actions: I) -> Result<()> {
        for action in actions {
            self.dispatch_one(action)?;
        }
        Ok(())
    }

    fn dispatch_one(&mut self, action: Action) -> Result<()> {
        match action {
            Action::ToggleHelp => self.toggle_help_overlay(),
            Action::CloseHelp => self.close_help_overlay(),
            Action::OpenTagPicker => {
                self.clear_pending_g();
                self.open_tag_picker_overlay();
            }
            Action::CloseTagPicker => {
                self.clear_pending_g();
                self.close_tag_picker_overlay();
            }
            Action::SelectTag => {
                self.clear_pending_g();
                self.handle_select_tag_action()?;
            }
            Action::ActivateSelectedTag => {
                self.clear_pending_g();
                self.activate_selected_tag_from_picker()?;
            }
            Action::HelpScrollBy(delta) => self.scroll_help_overlay_by(delta),
            Action::HelpScrollTop => self.scroll_help_overlay_to_top(),
            Action::HelpScrollBottom => self.scroll_help_overlay_to_bottom(),
            Action::ConfirmYes => self.confirm_overlay_yes()?,
            Action::ConfirmNo => self.confirm_overlay_no(),
            Action::ToggleCommandDock => self.toggle_command_dock(),
            Action::CommandDockHandle(key) => self.handle_command_dock_key(key)?,
            Action::OpenMemoPreview(id) => {
                self.clear_pending_g();
                self.open_memo_preview_overlay(id);
            }
            Action::CloseMemoPreview => {
                self.clear_pending_g();
                self.close_memo_preview_overlay();
            }
            Action::ToggleMemoPreviewFullscreen => {
                self.clear_pending_g();
                self.toggle_memo_preview_fullscreen();
            }
            Action::MemoPreviewScrollBy(delta) => {
                self.clear_pending_g();
                self.scroll_memo_preview_by(delta);
            }
            Action::MemoPreviewScrollTop => {
                self.clear_pending_g();
                self.scroll_memo_preview_to_top();
            }
            Action::MemoPreviewScrollBottom => {
                self.clear_pending_g();
                self.scroll_memo_preview_to_bottom();
            }
            Action::MemoPreviewGPressed(now) => {
                if !self.preview_is_visible() {
                    return Ok(());
                }
                use std::time::Duration;

                self.handle_double_g(now, Duration::from_millis(400), |app| {
                    let Some(id) = app.select_loaded_memo_row(0) else {
                        return;
                    };
                    app.open_memo_preview_overlay(id);
                });
            }
            Action::MemoPreviewPrevMemo => {
                self.clear_pending_g();
                self.preview_prev_memo();
            }
            Action::MemoPreviewNextMemo => {
                self.clear_pending_g();
                self.preview_next_memo();
            }
            Action::MemoPreviewJumpLastLoaded => {
                self.clear_pending_g();
                self.preview_jump_last_loaded();
            }
            Action::Quit => {
                self.state.global.should_quit = true;
            }
            Action::RefreshAll => {
                self.clear_pending_g();
                self.refresh_all()?;
            }
            Action::Logout => {
                self.clear_pending_g();
                self.logout();
            }
            Action::ToggleSidebar => {
                self.clear_pending_g();
                self.toggle_sidebar();
            }
            Action::SetFocus(focus) => self.set_main_focus(focus),
            Action::StartCreateMemo => {
                self.clear_pending_g();
                self.start_create_memo();
            }
            Action::StartEditMemo => {
                self.clear_pending_g();
                self.start_edit_memo();
            }
            Action::PromptDeleteSelected => {
                self.clear_pending_g();
                self.close_command_dock();
                self.prompt_delete_selected();
            }
            Action::OpenEditorFullscreen => self.open_editor_fullscreen(),
            Action::RestoreEditorOverlay => self.restore_editor_overlay(),
            Action::ScreenKey(key) => self.handle_screen_key(key)?,
        }
        Ok(())
    }

    fn handle_screen_key(&mut self, key: KeyEvent) -> Result<()> {
        match self.state.global.screen {
            Screen::Login => screens::login::on_key(self, key)?,
            Screen::Register => screens::register::on_key(self, key)?,
            Screen::Workspace => {
                if self.editor_visible() {
                    screens::editor::on_key(self, key)?;
                } else {
                    screens::main::on_key(self, key)?;
                }
            }
        }
        Ok(())
    }
}
