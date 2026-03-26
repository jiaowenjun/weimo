use std::time::{Duration, Instant};

use crate::app::Effect;
use crate::domain::memo;
use crate::model::{Memo, MemoId};

use super::App;

impl App {
    pub(crate) fn clear_pending_g(&mut self) {
        self.state.main.pending_g_at = None;
    }

    pub(crate) fn select_loaded_memo_row(&mut self, row: usize) -> Option<MemoId> {
        let len = self.state.main.memos.len();
        if len == 0 {
            self.state.main.selected_memo_row = None;
            self.ui.main.memos_state.select(None);
            self.sync_selected_memo_with_selected_row();
            return None;
        }

        let row = row.min(len - 1);
        self.state.main.selected_memo_row = Some(row);
        self.ui.main.memos_state.select(Some(row));
        self.sync_selected_memo_with_selected_row();
        self.selected_memo_id()
    }

    pub(crate) fn handle_double_g<F>(&mut self, now: Instant, timeout: Duration, on_double: F)
    where
        F: FnOnce(&mut Self),
    {
        if self.state.main.memos.is_empty() {
            self.state.main.pending_g_at = None;
            return;
        }

        if let Some(t0) = self.state.main.pending_g_at {
            if now.duration_since(t0) <= timeout {
                self.state.main.pending_g_at = None;
                on_double(self);
            } else {
                self.state.main.pending_g_at = Some(now);
            }
        } else {
            self.state.main.pending_g_at = Some(now);
        }
    }

    pub(crate) fn selected_memo_id(&self) -> Option<MemoId> {
        let i = self.state.main.selected_memo_row?;
        self.state.main.memos.get(i).map(|m| m.id)
    }

    pub(crate) fn sync_selected_memo_with_selected_row(&mut self) {
        let selected_id = self.selected_memo_id();
        let prev_id = self.state.main.memo.as_ref().map(|m| m.id);

        let Some(id) = selected_id else {
            self.state.main.memo = None;
            return;
        };

        if prev_id == Some(id) && self.state.main.memo.is_some() {
            return;
        }

        if self.preview_is_visible() {
            self.state.main.preview.scroll = 0;
        }

        if let Some(memo) = self.state.main.memo_cache.get(&id).cloned() {
            self.state.main.memo = Some(memo);
            self.state.main.preview.pending_load = None;
            return;
        }

        self.state.main.memo = None;
        if self.preview_is_visible() {
            self.state.main.preview.pending_load = Some(id);
        }
        self.enqueue(Effect::LoadMemo { id });
    }

    pub(crate) fn preview_markdown_source(m: &Memo) -> String {
        let mut sections = Vec::new();
        let content = m.content.trim();
        if !content.is_empty() {
            sections.push(content.to_string());
        }
        let tags = memo::tags_line(&m.tags);
        if !tags.is_empty() {
            sections.push(tags);
        }
        sections.join("\n\n")
    }
}
