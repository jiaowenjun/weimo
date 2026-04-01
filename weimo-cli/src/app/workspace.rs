use anyhow::Result as AnyResult;

use crate::application::command::{
    LoadMemoListData, LoadNextPageData, MemoPayload, MemoSearchPagePayload, RefreshAllData,
};
use crate::application::{Effect, MemoListLoadReason};
use crate::model::{Memo, MemoId};

use super::{App, build_memo_list_entries};

impl App {
    pub(crate) fn handle_refresh_all_result(
        &mut self,
        keep_selected: Option<String>,
        result: std::result::Result<RefreshAllData, String>,
    ) {
        match result {
            Ok(data) => {
                self.state.global.me = data.me;
                self.state.main.tag_meta = data.tag_meta;
                self.rebuild_tag_tree(keep_selected);
                self.reset_memos();
                self.apply_loaded_page(data.first_page, 0);
                self.sync_selected_memo_with_selected_row();
            }
            Err(e) => self.set_status_err("刷新失败", e),
        }
    }

    pub(crate) fn handle_load_memo_list_result(
        &mut self,
        reason: MemoListLoadReason,
        result: std::result::Result<LoadMemoListData, String>,
    ) {
        match result {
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
        }
    }

    pub(crate) fn handle_load_next_page_result(
        &mut self,
        result: std::result::Result<LoadNextPageData, String>,
    ) {
        match result {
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
        }
    }

    pub(crate) fn handle_load_memo_result(
        &mut self,
        id: MemoId,
        result: std::result::Result<MemoPayload, String>,
    ) {
        match result {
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
        }
    }

    pub(crate) fn handle_delete_memo_result(
        &mut self,
        id: MemoId,
        result: std::result::Result<MemoId, String>,
    ) {
        match result {
            Ok(_) => {
                if self
                    .state
                    .main
                    .memo
                    .as_ref()
                    .is_some_and(|memo| memo.id == id)
                {
                    self.state.main.memo = None;
                }
                self.enqueue(Effect::RefreshAll);
            }
            Err(e) => self.set_status_err("删除失败", e),
        }
    }

    pub(crate) fn select_tag(&mut self) -> AnyResult<()> {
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

    fn apply_loaded_page(&mut self, page: MemoSearchPagePayload, desired_select: usize) {
        let MemoSearchPagePayload {
            items,
            next_cursor,
            has_more,
            total_count,
        } = page;
        let memos: Vec<Memo> = items.into_iter().map(Into::into).collect();
        let ids = memos.iter().map(|memo| memo.id).collect::<Vec<_>>();
        let entries = build_memo_list_entries(&ids, &memos);
        for memo in memos {
            self.state.main.memo_cache.insert(memo.id, memo);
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

    pub(crate) fn open_selected_memo(&mut self) -> AnyResult<()> {
        self.sync_selected_memo_with_selected_row();
        Ok(())
    }

    pub(crate) fn prompt_delete_selected(&mut self) {
        let id = self
            .state
            .main
            .memo
            .as_ref()
            .map(|memo| memo.id)
            .or_else(|| {
                self.state
                    .main
                    .selected_memo_row
                    .and_then(|i| self.state.main.memos.get(i).map(|memo| memo.id))
            });
        let Some(id) = id else {
            return;
        };
        self.state
            .global
            .overlays
            .push_confirm(super::Confirm::DeleteMemo { id });
    }

    pub(crate) fn delete_memo_by_id(&mut self, id: MemoId) -> AnyResult<()> {
        self.enqueue(Effect::DeleteMemo { id });
        Ok(())
    }
}
