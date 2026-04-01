use anyhow::Result;
use ratatui_vi::ViEditor;

use crate::application::{Action, RenderFeedback};
use crate::model::MemoId;

use super::{
    App, EditorPresentation, Focus, PaletteAction, PreviewPresentation, Screen, palette_input_char,
    screens,
};

impl App {
    pub fn dispatch<I: IntoIterator<Item = Action>>(&mut self, actions: I) -> Result<()> {
        for action in actions {
            self.dispatch_one(action)?;
        }
        Ok(())
    }

    pub(crate) fn apply_render_feedback(&mut self, feedback: RenderFeedback) -> Result<()> {
        if let Some(visible_rows) = feedback.memo_list_visible_rows {
            self.layout.main.memo_list_visible_rows = visible_rows;
        }
        if let Some(sidebar_allowed) = feedback.sidebar_allowed_by_width {
            self.layout.main.sidebar_allowed_by_width = sidebar_allowed;
            if !sidebar_allowed && self.state.main.focus == Focus::Sidebar {
                self.state.main.focus = Focus::MemoList;
            }
        }
        if let Some(preview_allowed) = feedback.preview_dock_allowed_by_width {
            self.layout.main.preview_dock_allowed_by_width = preview_allowed;
            if self.preview_is_visible()
                && self.state.main.preview.presentation != PreviewPresentation::Fullscreen
            {
                self.state.main.preview.presentation = if preview_allowed {
                    PreviewPresentation::Docked
                } else {
                    PreviewPresentation::Overlay
                };
            }
        }
        if let Some(editor_allowed) = feedback.editor_overlay_allowed_by_width {
            self.layout.main.editor_overlay_allowed_by_width = editor_allowed;
            if !editor_allowed && self.state.editor.presentation == EditorPresentation::Overlay {
                self.state.editor.presentation = EditorPresentation::Fullscreen;
            }
        }
        if let Some(max_scroll) = feedback.help_max_scroll
            && let Some(h) = self.state.global.overlays.help_mut()
        {
            h.max_scroll = max_scroll;
            h.scroll = h.scroll.min(max_scroll);
        }
        if let Some(max_scroll) = feedback.memo_preview_max_scroll {
            self.state.main.preview.max_scroll = max_scroll;
            self.state.main.preview.scroll = self.state.main.preview.scroll.min(max_scroll);
        }
        Ok(())
    }

    fn open_command_dock(&mut self) {
        self.state.global.command_dock.palette =
            super::palette::PaletteState::new(self.palette_commands());
        self.state.global.command_dock.expanded = true;
    }

    pub(crate) fn close_command_dock(&mut self) {
        self.state.global.command_dock.expanded = false;
    }

    pub(crate) fn restore_tag_highlight_to_selected(&mut self) {
        crate::ui::adapter::tag_tree::restore_highlight_to_selected_tag(
            &mut self.ui,
            &self.state.main.selected_tag,
        );
    }

    fn close_memo_preview_overlay(&mut self) {
        self.state.main.preview.presentation = PreviewPresentation::Hidden;
        self.state.main.preview.scroll = 0;
        self.state.main.preview.max_scroll = 0;
        self.state.main.preview.pending_load = None;
        self.state.main.preview.pending_open_after_page_load = None;
        self.state.main.pending_open_overlay_preview = None;
        self.state.main.pending_open_overlay_preview_after_page_load = None;
        if self.state.main.focus == Focus::Preview {
            self.state.main.focus = Focus::MemoList;
        }
    }

    fn should_close_preview_after_palette_accept(&self, cmd: &str) -> bool {
        matches!(cmd, "select_tag" | "focus_memos")
    }

    fn sidebar_effective_visible(&self) -> bool {
        self.state.main.sidebar_visible && self.layout.main.sidebar_allowed_by_width
    }

    fn preview_default_presentation(&self) -> PreviewPresentation {
        if self.layout.main.preview_dock_allowed_by_width {
            PreviewPresentation::Docked
        } else {
            PreviewPresentation::Overlay
        }
    }

    pub(crate) fn reset_editor_render_cache(&mut self) {
        self.ui.editor.textarea_cache = ratatui_vi::TextareaCache::default();
    }

    fn toggle_sidebar(&mut self) {
        self.state.main.sidebar_visible = !self.state.main.sidebar_visible;
        if self.sidebar_effective_visible() {
            self.state.main.focus = Focus::Sidebar;
        } else if self.state.main.focus == Focus::Sidebar {
            self.state.main.focus = Focus::MemoList;
        }
    }

    fn set_main_focus(&mut self, focus: Focus) {
        if focus == Focus::Sidebar && !self.sidebar_effective_visible() {
            return;
        }
        if focus == Focus::Preview
            && self.state.main.preview.presentation != PreviewPresentation::Docked
        {
            return;
        }
        self.state.main.focus = focus;
    }

    pub(crate) fn open_memo_preview_overlay(&mut self, id: MemoId) {
        if self.state.main.preview.presentation == PreviewPresentation::Hidden {
            self.state.main.preview.presentation = self.preview_default_presentation();
        }
        if self.state.main.preview.presentation == PreviewPresentation::Docked {
            self.state.main.focus = Focus::Preview;
        }
        self.state.main.preview.pending_open_after_page_load = None;
        self.state.main.pending_open_overlay_preview_after_page_load = None;

        if self.state.main.memo_cache.contains_key(&id) {
            self.state.main.preview.pending_load = None;
            self.state.main.pending_open_overlay_preview = None;
        } else {
            self.state.main.preview.pending_load = Some(id);
            self.state.main.pending_open_overlay_preview = Some(id);
            self.enqueue(crate::application::Effect::LoadMemo { id });
        }
    }

    fn memo_preview_jump_by(&mut self, delta: i32) {
        let Some(cur_id) = self.selected_memo_id() else {
            return;
        };
        let total = self.state.main.memo_ids_all.len();
        if total == 0 {
            return;
        }

        let cur_idx = self
            .state
            .main
            .memo_ids_all
            .iter()
            .position(|&id| id == cur_id)
            .or_else(|| self.state.main.memos.iter().position(|m| m.id == cur_id))
            .or(self.state.main.selected_memo_row)
            .unwrap_or(0)
            .min(total.saturating_sub(1));

        let desired_idx = if delta < 0 {
            cur_idx.saturating_sub(1)
        } else {
            (cur_idx + 1).min(total.saturating_sub(1))
        };
        if desired_idx == cur_idx {
            return;
        }

        if desired_idx < self.state.main.memos.len() {
            let _ = self.select_loaded_memo_row(desired_idx);
            let id = self.state.main.memo_ids_all[desired_idx];
            self.open_memo_preview_overlay(id);
            return;
        }

        if !self.state.main.has_more_memos {
            return;
        }
        self.state.main.preview.pending_open_after_page_load = Some(cur_id);
        self.state.main.pending_open_overlay_preview_after_page_load = Some(cur_id);
        self.enqueue(crate::application::Effect::LoadNextPage {
            desired_select: desired_idx,
        });
    }

    fn dispatch_one(&mut self, action: Action) -> Result<()> {
        match action {
            Action::ToggleHelp => {
                self.close_command_dock();
                self.state.global.overlays.toggle_help();
            }
            Action::CloseHelp => {
                self.state.global.overlays.close_help();
            }
            Action::OpenTagPicker => {
                self.clear_pending_g();
                self.close_command_dock();
                self.state.global.overlays.open_tag_picker();
            }
            Action::CloseTagPicker => {
                self.clear_pending_g();
                self.restore_tag_highlight_to_selected();
                self.state.global.overlays.close_tag_picker();
            }
            Action::SelectTag => {
                self.clear_pending_g();
                if self.sidebar_effective_visible() {
                    self.state.global.overlays.close_tag_picker();
                    self.set_main_focus(Focus::Sidebar);
                } else {
                    self.dispatch([Action::OpenTagPicker])?;
                }
            }
            Action::ActivateSelectedTag => {
                self.clear_pending_g();
                self.select_tag()?;
                self.state.global.overlays.close_tag_picker();
                self.state.main.focus = Focus::MemoList;
            }
            Action::HelpScrollBy(delta) => {
                if let Some(h) = self.state.global.overlays.help_mut() {
                    let max = if h.max_scroll == 0 {
                        u16::MAX
                    } else {
                        h.max_scroll
                    } as i32;
                    let cur = h.scroll as i32;
                    let next = (cur + delta).clamp(0, max);
                    h.scroll = next as u16;
                }
            }
            Action::HelpScrollTop => {
                if let Some(h) = self.state.global.overlays.help_mut() {
                    h.scroll = 0;
                }
            }
            Action::HelpScrollBottom => {
                if let Some(h) = self.state.global.overlays.help_mut() {
                    h.scroll = if h.max_scroll == 0 {
                        u16::MAX
                    } else {
                        h.max_scroll
                    };
                }
            }
            Action::ConfirmYes => {
                let Some(confirm) = self.state.global.overlays.take_confirm() else {
                    return Ok(());
                };
                match confirm {
                    super::Confirm::DeleteMemo { id } => self.delete_memo_by_id(id)?,
                    super::Confirm::DiscardEditor => {
                        self.state.editor.presentation = EditorPresentation::Hidden;
                        self.state.main.focus = self.state.editor.return_focus;
                        if let Some(presentation) = self.state.editor.restore_preview.take() {
                            self.state.main.preview.presentation = presentation;
                        }
                        self.state.editor.vim = ViEditor::default();
                        self.state.editor.tag_completion.reset();
                        self.reset_editor_render_cache();
                    }
                }
            }
            Action::ConfirmNo => {
                self.state.global.overlays.clear_confirm();
            }
            Action::ToggleCommandDock => {
                if self.command_dock_expanded() {
                    self.close_command_dock();
                } else {
                    self.open_command_dock();
                }
            }
            Action::CommandDockHandle(key) => {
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
            }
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
                self.state.main.preview.presentation = match self.state.main.preview.presentation {
                    PreviewPresentation::Hidden => PreviewPresentation::Hidden,
                    PreviewPresentation::Fullscreen => self.preview_default_presentation(),
                    PreviewPresentation::Docked | PreviewPresentation::Overlay => {
                        PreviewPresentation::Fullscreen
                    }
                };
                if self.state.main.preview.presentation == PreviewPresentation::Docked {
                    self.state.main.focus = Focus::Preview;
                }
            }
            Action::MemoPreviewScrollBy(delta) => {
                self.clear_pending_g();
                let max = if self.state.main.preview.max_scroll == 0 {
                    u16::MAX
                } else {
                    self.state.main.preview.max_scroll
                } as i32;
                let cur = self.state.main.preview.scroll as i32;
                let next = (cur + delta).clamp(0, max);
                self.state.main.preview.scroll = next as u16;
            }
            Action::MemoPreviewScrollTop => {
                self.clear_pending_g();
                self.state.main.preview.scroll = 0;
            }
            Action::MemoPreviewScrollBottom => {
                self.clear_pending_g();
                self.state.main.preview.scroll = if self.state.main.preview.max_scroll == 0 {
                    u16::MAX
                } else {
                    self.state.main.preview.max_scroll
                };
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
                self.memo_preview_jump_by(-1);
            }
            Action::MemoPreviewNextMemo => {
                self.clear_pending_g();
                self.memo_preview_jump_by(1);
            }
            Action::MemoPreviewJumpLastLoaded => {
                if !self.preview_is_visible() {
                    return Ok(());
                }
                self.clear_pending_g();
                let len = self.state.main.memos.len();
                if len == 0 {
                    return Ok(());
                }
                let Some(id) = self.select_loaded_memo_row(len - 1) else {
                    return Ok(());
                };
                self.open_memo_preview_overlay(id);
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
            Action::SetFocus(focus) => {
                self.set_main_focus(focus);
            }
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
            Action::OpenEditorFullscreen => {
                if self.editor_visible() {
                    self.state.editor.presentation = EditorPresentation::Fullscreen;
                }
            }
            Action::RestoreEditorOverlay => {
                if self.editor_visible() && self.layout.main.editor_overlay_allowed_by_width {
                    self.state.editor.presentation = EditorPresentation::Overlay;
                }
            }
            Action::ScreenKey(key) => match self.state.global.screen {
                Screen::Login => screens::login::on_key(self, key)?,
                Screen::Register => screens::register::on_key(self, key)?,
                Screen::Workspace => {
                    if self.editor_visible() {
                        screens::editor::on_key(self, key)?;
                    } else {
                        screens::main::on_key(self, key)?;
                    }
                }
            },
        }
        Ok(())
    }
}
