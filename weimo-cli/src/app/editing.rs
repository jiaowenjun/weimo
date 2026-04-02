use crate::tui::ratatui_vi::{ViEditor, ViEffect};
use anyhow::Result as AnyResult;

use crate::application::{Effect, SaveOnSuccess};
use crate::domain::memo;
use crate::model::{MemoCreate, MemoId};

use super::{App, Confirm, EditKind, EditorPresentation, Focus, PreviewPresentation};

impl App {
    pub(crate) fn handle_create_memo_result(
        &mut self,
        result: std::result::Result<MemoId, String>,
    ) {
        match result {
            Ok(id) => {
                self.state.editor.vim.clear_dirty();
                match self.state.editor.save_on_success {
                    SaveOnSuccess::Stay => {
                        self.state.editor.edit_kind = EditKind::Update(id);
                    }
                    SaveOnSuccess::Exit => self.finish_editor_save_exit(id),
                }
                self.state.editor.save_on_success = SaveOnSuccess::Stay;
            }
            Err(e) => self.set_status_err("创建失败", e),
        }
    }

    pub(crate) fn handle_update_memo_result(
        &mut self,
        id: MemoId,
        info: MemoCreate,
        result: std::result::Result<MemoId, String>,
    ) {
        match result {
            Ok(_) => {
                self.apply_saved_memo_to_local_state(id, &info);
                self.state.editor.vim.clear_dirty();
                if self.state.editor.save_on_success == SaveOnSuccess::Exit {
                    self.finish_editor_save_exit(id);
                }
                self.state.editor.save_on_success = SaveOnSuccess::Stay;
            }
            Err(e) => self.set_status_err("更新失败", e),
        }
    }

    pub(crate) fn exit_editor(&mut self) {
        self.state.editor.presentation = EditorPresentation::Hidden;
        self.state.main.focus = self.state.editor.return_focus;
        if let Some(presentation) = self.state.editor.restore_preview.take() {
            self.state.main.preview.presentation = presentation;
        }
    }

    pub(crate) fn request_editor_exit(&mut self) {
        if self.state.editor.vim.dirty() {
            self.prompt_discard_editor();
        } else {
            self.exit_editor();
        }
    }

    pub(crate) fn prompt_discard_editor(&mut self) {
        self.state
            .global
            .overlays
            .push_confirm(Confirm::DiscardEditor);
    }

    pub(crate) fn discard_editor(&mut self) {
        self.exit_editor();
        self.state.editor.vim = ViEditor::default();
        self.state.editor.tag_completion.reset();
        self.reset_editor_render_cache();
    }

    pub(crate) fn open_editor_fullscreen(&mut self) {
        if self.editor_visible() {
            self.state.editor.presentation = EditorPresentation::Fullscreen;
        }
    }

    pub(crate) fn restore_editor_overlay(&mut self) {
        if self.editor_visible() && self.layout.main.editor_overlay_allowed_by_width {
            self.state.editor.presentation = EditorPresentation::Overlay;
        }
    }

    pub(crate) fn start_create_memo(&mut self) {
        let initial = if self.state.main.selected_tag.is_empty() {
            String::new()
        } else {
            format!("\n\n#{}", self.state.main.selected_tag)
        };
        self.begin_editor_session(EditKind::Create, &initial);
        self.state.editor.vim.buffer_mut().set_cursor(0, 0);
    }

    pub(crate) fn start_edit_memo(&mut self) {
        let Some(memo) = self.state.main.memo.as_ref() else {
            return;
        };
        let tags = memo::tags_line(&memo.tags);
        let content = memo.content.trim().to_string();
        let text = if tags.is_empty() {
            content
        } else {
            format!("{}\n\n{}", content, tags)
        };
        self.begin_editor_session(EditKind::Update(memo.id), &text);
    }

    pub(crate) fn save_editor(&mut self) -> AnyResult<()> {
        let text = self.state.editor.vim.buffer().text();
        let info = memo::parse_content_with_tags(&text);
        match self.state.editor.edit_kind {
            EditKind::Create => self.enqueue(Effect::CreateMemo(info)),
            EditKind::Update(id) => self.enqueue(Effect::UpdateMemo { id, info }),
        }
        Ok(())
    }

    pub(crate) fn apply_saved_memo_to_local_state(&mut self, id: MemoId, info: &MemoCreate) {
        if let Some(memo) = self.state.main.memo_cache.get_mut(&id) {
            memo.content = info.content.clone();
            memo.tags = info.tags.clone();
        }
        if let Some(memo) = self.state.main.memo.as_mut().filter(|memo| memo.id == id) {
            memo.content = info.content.clone();
            memo.tags = info.tags.clone();
        }
        if let Some(entry) = self
            .state
            .main
            .memos
            .iter_mut()
            .find(|entry| entry.id == id)
        {
            entry.preview = memo::memo_preview(&info.content);
        }
    }

    pub(crate) fn apply_editor_vi_effect(&mut self, effect: ViEffect) -> AnyResult<()> {
        match effect {
            ViEffect::RequestSave { exit_after } => {
                self.state.editor.save_on_success = if exit_after {
                    SaveOnSuccess::Exit
                } else {
                    SaveOnSuccess::Stay
                };
                self.save_editor()
            }
            ViEffect::RequestExit => {
                self.exit_editor();
                Ok(())
            }
            ViEffect::OpenConfirmDiscard => {
                self.prompt_discard_editor();
                Ok(())
            }
            ViEffect::Status(_) => Ok(()),
        }
    }

    pub(crate) fn reset_editor_render_cache(&mut self) {
        self.ui.editor.textarea_cache = crate::tui::ratatui_vi::TextareaCache::default();
    }

    fn begin_editor_session(&mut self, edit_kind: EditKind, text: &str) {
        self.state.editor.edit_kind = edit_kind;
        self.state.editor.return_focus = if self.preview_focus_active() {
            Focus::Preview
        } else {
            self.state.main.focus
        };
        self.state.editor.restore_preview = self.take_visible_preview_for_editor();
        self.state.editor.vim =
            ViEditor::from_text(text).with_format_hook(crate::tui::ratatui_md::format);
        self.state.editor.tag_completion.reset();
        self.reset_editor_render_cache();
        self.state.editor.markdown_highlighter.borrow_mut().reset();
        self.state.editor.presentation = self.editor_presentation_by_width();
        self.close_command_dock();
    }

    fn take_visible_preview_for_editor(&mut self) -> Option<PreviewPresentation> {
        if self.state.main.preview.presentation == PreviewPresentation::Hidden {
            return None;
        }
        let presentation = self.state.main.preview.presentation;
        self.state.main.preview.presentation = PreviewPresentation::Hidden;
        Some(presentation)
    }

    fn editor_presentation_by_width(&self) -> EditorPresentation {
        if self.layout.main.editor_overlay_allowed_by_width {
            EditorPresentation::Overlay
        } else {
            EditorPresentation::Fullscreen
        }
    }

    fn finish_editor_save_exit(&mut self, id: MemoId) {
        self.exit_editor();
        self.enqueue(Effect::RefreshAll);
        self.enqueue(Effect::LoadMemo { id });
    }
}
