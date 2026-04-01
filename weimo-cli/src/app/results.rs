use anyhow::Result;
use ratatui_vi::ViEditor;

use crate::application::{CommandResult, Effect, MemoListLoadReason, SaveOnSuccess};
use crate::domain::memo;
use crate::model::{Memo, MemoCreate, MemoId};

use super::{
    App, EditKind, EditorPresentation, Focus, PreviewPresentation, Screen, build_memo_list_entries,
};

impl App {
    pub(crate) fn apply_command_result(&mut self, result: CommandResult) -> Result<()> {
        if result.token().epoch != self.command_epoch {
            return Ok(());
        }

        match result {
            CommandResult::AutoLogin { result, .. } => match result {
                Ok(()) => {
                    self.enter_main();
                }
                Err(e) => {
                    self.enqueue(Effect::ClearSession);
                    self.set_status_err("自动登录失败", e);
                }
            },
            CommandResult::Login { result, .. } => match result {
                Ok(()) => {
                    self.state.login.password.clear();
                    self.enter_main();
                }
                Err(e) => {
                    self.set_status_err("登录失败", e);
                }
            },
            CommandResult::Register { result, .. } => match result {
                Ok(()) => {
                    self.state.global.screen = Screen::Login;
                    self.clear_status();
                }
                Err(e) => self.set_status_err("注册失败", e),
            },
            CommandResult::RefreshAll {
                keep_selected,
                result,
                ..
            } => match result {
                Ok(data) => {
                    self.state.global.me = data.me;
                    self.state.main.tag_meta = data.tag_meta;
                    self.rebuild_tag_tree(keep_selected);
                    self.reset_memos();
                    self.apply_loaded_page(data.first_page, 0);
                    self.sync_selected_memo_with_selected_row();
                }
                Err(e) => self.set_status_err("刷新失败", e),
            },
            CommandResult::LoadMemoList { result, reason, .. } => match result {
                Ok(data) => {
                    self.reset_memos();
                    self.apply_loaded_page(data.first_page, 0);
                    self.sync_selected_memo_with_selected_row();
                }
                Err(e) => {
                    let ctx = match reason {
                        MemoListLoadReason::TagChanged => "切换标签失败",
                        MemoListLoadReason::SearchApplied => "搜索失败",
                        MemoListLoadReason::SearchCleared => "清除搜索失败",
                    };
                    self.set_status_err(ctx, e);
                }
            },
            CommandResult::LoadNextPage { result, .. } => match result {
                Ok(data) => {
                    self.apply_loaded_page(data.page, data.desired_select);
                    self.sync_selected_memo_with_selected_row();
                    if self.preview_is_visible() {
                        if self
                            .state
                            .main
                            .preview
                            .pending_open_after_page_load
                            .take()
                            .is_some()
                            && let Some(id) = self.selected_memo_id()
                        {
                            self.open_memo_preview_overlay(id);
                        }
                    } else {
                        self.state.main.preview.pending_open_after_page_load = None;
                    }
                    self.state.main.pending_open_overlay_preview_after_page_load = None;
                }
                Err(e) => self.set_status_err("加载列表失败", e),
            },
            CommandResult::LoadMemo { id, result, .. } => match result {
                Ok(payload) => {
                    let memo = Memo::from(payload);
                    self.state.main.memo_cache.insert(id, memo.clone());
                    if self.selected_memo_id() == Some(id) {
                        self.state.main.memo = Some(memo);
                    }
                    if self.state.main.preview.pending_load == Some(id)
                        || self.state.main.pending_open_overlay_preview == Some(id)
                    {
                        self.state.main.preview.pending_load = None;
                        self.state.main.pending_open_overlay_preview = None;
                    }
                }
                Err(e) => {
                    self.set_status_err("加载失败", e);
                    if self.selected_memo_id() == Some(id) {
                        self.state.main.memo = None;
                    }
                    if self.state.main.preview.pending_load == Some(id)
                        || self.state.main.pending_open_overlay_preview == Some(id)
                    {
                        self.state.main.preview.pending_load = None;
                        self.state.main.pending_open_overlay_preview = None;
                    }
                }
            },
            CommandResult::CreateMemo { result, .. } => match result {
                Ok(id) => {
                    self.state.editor.vim.clear_dirty();
                    match self.state.editor.save_on_success {
                        SaveOnSuccess::Stay => {
                            self.state.editor.edit_kind = EditKind::Update(id);
                        }
                        SaveOnSuccess::Exit => {
                            self.state.editor.presentation = EditorPresentation::Hidden;
                            self.state.main.focus = self.state.editor.return_focus;
                            if let Some(presentation) = self.state.editor.restore_preview.take() {
                                self.state.main.preview.presentation = presentation;
                            }
                            self.enqueue(Effect::RefreshAll);
                            self.enqueue(Effect::LoadMemo { id });
                        }
                    }
                    self.state.editor.save_on_success = SaveOnSuccess::Stay;
                }
                Err(e) => self.set_status_err("创建失败", e),
            },
            CommandResult::UpdateMemo {
                id, info, result, ..
            } => match result {
                Ok(_) => {
                    self.apply_saved_memo_to_local_state(id, &info);
                    self.state.editor.vim.clear_dirty();
                    if self.state.editor.save_on_success == SaveOnSuccess::Exit {
                        self.state.editor.presentation = EditorPresentation::Hidden;
                        self.state.main.focus = self.state.editor.return_focus;
                        if let Some(presentation) = self.state.editor.restore_preview.take() {
                            self.state.main.preview.presentation = presentation;
                        }
                        self.enqueue(Effect::RefreshAll);
                        self.enqueue(Effect::LoadMemo { id });
                    }
                    self.state.editor.save_on_success = SaveOnSuccess::Stay;
                }
                Err(e) => self.set_status_err("更新失败", e),
            },
            CommandResult::DeleteMemo { id, result, .. } => match result {
                Ok(_) => {
                    if self.state.main.memo.as_ref().is_some_and(|m| m.id == id) {
                        self.state.main.memo = None;
                    }
                    self.enqueue(Effect::RefreshAll);
                }
                Err(e) => self.set_status_err("删除失败", e),
            },
            CommandResult::ClearSession { .. } => {}
        }
        Ok(())
    }

    pub fn refresh_all(&mut self) -> Result<()> {
        self.bump_command_epoch();
        self.enqueue(Effect::RefreshAll);
        Ok(())
    }

    fn enter_main(&mut self) {
        self.state.global.screen = Screen::Workspace;
        self.state.main.focus = Focus::MemoList;
        self.bump_command_epoch();
        self.enqueue(Effect::RefreshAll);
        self.clear_status();
    }

    pub(crate) fn logout(&mut self) {
        self.bump_command_epoch();
        self.enqueue(Effect::ClearSession);
        self.state.global.screen = Screen::Login;
        self.state.global.overlays = Default::default();

        self.state.global.me = None;
        self.state.main.tag_meta = None;
        self.state.main.selected_tag.clear();
        self.state.main.memo_search.editing = false;
        self.state.main.memo_search.draft.clear();
        self.state.main.memo_search.applied = None;
        self.ui.main.tag_state = ratatui_tree::TreeState::default();

        self.state.main.memos.clear();
        self.state.main.selected_memo_row = None;
        self.ui.main.memos_state.select(None);
        self.state.main.memo_cache.clear();
        self.state.main.memo = None;
        self.state.main.preview.presentation = PreviewPresentation::Hidden;
        self.state.main.preview.scroll = 0;
        self.state.main.preview.max_scroll = 0;
        self.state.main.preview.pending_load = None;
        self.state.main.preview.pending_open_after_page_load = None;
        self.state.main.memo_ids_all.clear();
        self.state.main.memo_total_count = 0;
        self.state.main.has_more_memos = false;
        self.state.main.next_memo_cursor = None;
        self.state.main.memos_loaded = 0;

        self.state.editor.edit_kind = EditKind::Create;
        self.state.editor.presentation = EditorPresentation::Hidden;
        self.state.editor.return_focus = Focus::MemoList;
        self.state.editor.restore_preview = None;
        self.state.editor.save_on_success = SaveOnSuccess::Stay;
        self.state.editor.vim = ViEditor::default();
        self.state.editor.tag_completion.reset();
        self.reset_editor_render_cache();
        self.close_command_dock();
        self.state.login.password.clear();
        self.clear_status();
    }

    pub(crate) fn select_tag(&mut self) -> Result<()> {
        let Some(tag) = self.ui.main.tag_state.selected_id().cloned() else {
            return Ok(());
        };
        self.state.main.selected_tag = tag;
        self.bump_command_epoch();
        self.enqueue(Effect::LoadMemoList {
            filter: self.current_memo_filter(),
            reason: MemoListLoadReason::TagChanged,
        });
        Ok(())
    }

    pub(crate) fn open_memo_search(&mut self) {
        self.state.main.memo_search.editing = true;
        self.state.main.memo_search.draft = self
            .state
            .main
            .memo_search
            .applied
            .clone()
            .unwrap_or_default();
    }

    pub(crate) fn cancel_memo_search_editing(&mut self) {
        self.state.main.memo_search.editing = false;
        self.state.main.memo_search.draft = self
            .state
            .main
            .memo_search
            .applied
            .clone()
            .unwrap_or_default();
    }

    pub(crate) fn apply_memo_search(&mut self) {
        let query = self.state.main.memo_search.draft.trim().to_string();
        self.state.main.memo_search.editing = false;
        self.state.main.memo_search.draft = query.clone();
        let reason = if query.is_empty() {
            self.state.main.memo_search.applied = None;
            MemoListLoadReason::SearchCleared
        } else {
            self.state.main.memo_search.applied = Some(query);
            MemoListLoadReason::SearchApplied
        };
        self.bump_command_epoch();
        self.enqueue(Effect::LoadMemoList {
            filter: self.current_memo_filter(),
            reason,
        });
    }

    pub(crate) fn clear_memo_search(&mut self) {
        self.state.main.memo_search.editing = false;
        self.state.main.memo_search.draft.clear();
        self.state.main.memo_search.applied = None;
        self.bump_command_epoch();
        self.enqueue(Effect::LoadMemoList {
            filter: self.current_memo_filter(),
            reason: MemoListLoadReason::SearchCleared,
        });
    }

    pub(crate) fn selected_tag_in_list(&self) -> Option<String> {
        crate::ui::adapter::tag_tree::selected_tag_id(&self.ui)
    }

    pub(crate) fn rebuild_tag_tree(&mut self, keep_selected: Option<String>) {
        crate::ui::adapter::tag_tree::rebuild_from_meta(
            &mut self.ui,
            self.state.main.tag_meta.as_ref(),
            keep_selected,
        );
    }

    fn reset_memos(&mut self) {
        self.state.main.memo_ids_all.clear();
        self.state.main.memo_total_count = 0;
        self.state.main.has_more_memos = false;
        self.state.main.next_memo_cursor = None;
        self.state.main.memos_loaded = 0;
        self.state.main.memos.clear();
        self.state.main.selected_memo_row = None;
        self.ui.main.memos_state.select(None);
        self.state.main.memo_cache.clear();
        self.state.main.memo = None;
    }

    fn apply_loaded_page(
        &mut self,
        page: crate::application::command::MemoSearchPagePayload,
        desired_select: usize,
    ) {
        let crate::application::command::MemoSearchPagePayload {
            items,
            next_cursor,
            has_more,
            total_count,
        } = page;
        let memos: Vec<Memo> = items.into_iter().map(Into::into).collect();
        let ids = memos.iter().map(|memo| memo.id).collect::<Vec<_>>();
        let entries = build_memo_list_entries(&ids, &memos);
        for m in memos {
            self.state.main.memo_cache.insert(m.id, m);
        }
        let prev_len = self.state.main.memos.len();
        self.state.main.memo_ids_all.extend(ids);
        self.state.main.memos.extend(entries);
        self.state.main.memos_loaded = self.state.main.memo_ids_all.len();
        self.state.main.next_memo_cursor = next_cursor;
        self.state.main.has_more_memos = has_more;
        self.state.main.memo_total_count = total_count;

        if self.state.main.memos.is_empty() {
            self.state.main.selected_memo_row = None;
            self.ui.main.memos_state.select(None);
        } else if desired_select < self.state.main.memos.len() {
            self.state.main.selected_memo_row = Some(desired_select);
            self.ui.main.memos_state.select(Some(desired_select));
        } else if prev_len == 0 {
            self.state.main.selected_memo_row = Some(0);
            self.ui.main.memos_state.select(Some(0));
        }
    }

    pub(crate) fn memos_prev(&mut self) {
        let len = self.state.main.memos.len();
        if len == 0 {
            return;
        }
        let next = match self.state.main.selected_memo_row {
            Some(i) if i > 0 => i - 1,
            Some(_) => 0,
            None => 0,
        };
        self.state.main.selected_memo_row = Some(next);
        self.ui.main.memos_state.select(Some(next));
        self.sync_selected_memo_with_selected_row();
    }

    pub(crate) fn memos_next(&mut self) {
        let len = self.state.main.memos.len();
        if len == 0 {
            return;
        }
        let cur = self.state.main.selected_memo_row.unwrap_or(0);
        if cur + 1 < len {
            self.state.main.selected_memo_row = Some(cur + 1);
            self.ui.main.memos_state.select(Some(cur + 1));
            self.sync_selected_memo_with_selected_row();
            return;
        }

        if self.state.main.has_more_memos {
            self.enqueue(Effect::LoadNextPage {
                desired_select: cur + 1,
            });
        } else {
            self.state.main.selected_memo_row = Some(cur);
            self.ui.main.memos_state.select(Some(cur));
        }
    }

    pub(crate) fn open_selected_memo(&mut self) -> Result<()> {
        self.sync_selected_memo_with_selected_row();
        Ok(())
    }

    pub(crate) fn start_create_memo(&mut self) {
        self.state.editor.edit_kind = EditKind::Create;
        self.state.editor.return_focus = if self.preview_focus_active() {
            Focus::Preview
        } else {
            self.state.main.focus
        };
        self.state.editor.restore_preview =
            if self.state.main.preview.presentation != PreviewPresentation::Hidden {
                let presentation = self.state.main.preview.presentation;
                self.state.main.preview.presentation = PreviewPresentation::Hidden;
                Some(presentation)
            } else {
                None
            };
        let initial = if self.state.main.selected_tag.is_empty() {
            "".to_string()
        } else {
            format!("\n\n#{}", self.state.main.selected_tag)
        };
        self.state.editor.vim = ViEditor::from_text(&initial).with_format_hook(ratatui_md::format);
        self.state.editor.tag_completion.reset();
        self.state.editor.vim.buffer_mut().set_cursor(0, 0);
        self.reset_editor_render_cache();
        self.state.editor.markdown_highlighter.borrow_mut().reset();
        self.state.editor.presentation = if self.layout.main.editor_overlay_allowed_by_width {
            EditorPresentation::Overlay
        } else {
            EditorPresentation::Fullscreen
        };
        self.close_command_dock();
    }

    pub(crate) fn start_edit_memo(&mut self) {
        let Some(memo) = self.state.main.memo.as_ref() else {
            return;
        };
        self.state.editor.edit_kind = EditKind::Update(memo.id);
        self.state.editor.return_focus = if self.preview_focus_active() {
            Focus::Preview
        } else {
            self.state.main.focus
        };
        self.state.editor.restore_preview =
            if self.state.main.preview.presentation != PreviewPresentation::Hidden {
                let presentation = self.state.main.preview.presentation;
                self.state.main.preview.presentation = PreviewPresentation::Hidden;
                Some(presentation)
            } else {
                None
            };
        let tags = memo::tags_line(&memo.tags);
        let content = memo.content.trim().to_string();
        let text = if tags.is_empty() {
            content
        } else {
            format!("{}\n\n{}", content, tags)
        };
        self.state.editor.vim = ViEditor::from_text(&text).with_format_hook(ratatui_md::format);
        self.state.editor.tag_completion.reset();
        self.reset_editor_render_cache();
        self.state.editor.markdown_highlighter.borrow_mut().reset();
        self.state.editor.presentation = if self.layout.main.editor_overlay_allowed_by_width {
            EditorPresentation::Overlay
        } else {
            EditorPresentation::Fullscreen
        };
        self.close_command_dock();
    }

    pub(crate) fn save_editor(&mut self) -> Result<()> {
        let text = self.state.editor.vim.buffer().text();
        let info = memo::parse_content_with_tags(&text);
        match self.state.editor.edit_kind {
            EditKind::Create => {
                self.enqueue(Effect::CreateMemo(info));
            }
            EditKind::Update(id) => {
                self.enqueue(Effect::UpdateMemo { id, info });
            }
        }
        Ok(())
    }

    pub(crate) fn prompt_delete_selected(&mut self) {
        let id = self.state.main.memo.as_ref().map(|m| m.id).or_else(|| {
            self.state
                .main
                .selected_memo_row
                .and_then(|i| self.state.main.memos.get(i).map(|m| m.id))
        });
        let Some(id) = id else {
            return;
        };
        self.state
            .global
            .overlays
            .push_confirm(super::Confirm::DeleteMemo { id });
    }

    pub(crate) fn delete_memo_by_id(&mut self, id: MemoId) -> Result<()> {
        self.enqueue(Effect::DeleteMemo { id });
        Ok(())
    }

    pub(crate) fn set_status_err<E: std::fmt::Display>(&mut self, ctx: &str, e: E) {
        self.set_status_error(format!("{}: {}", ctx, e));
    }

    pub(crate) fn apply_saved_memo_to_local_state(&mut self, id: MemoId, info: &MemoCreate) {
        if let Some(m) = self.state.main.memo_cache.get_mut(&id) {
            m.content = info.content.clone();
            m.tags = info.tags.clone();
        }
        if let Some(m) = self.state.main.memo.as_mut().filter(|m| m.id == id) {
            m.content = info.content.clone();
            m.tags = info.tags.clone();
        }
        if let Some(e) = self.state.main.memos.iter_mut().find(|e| e.id == id) {
            e.preview = memo::memo_preview(&info.content);
        }
    }
}
