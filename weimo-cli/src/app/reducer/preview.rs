use crate::application::Effect;
use crate::model::MemoId;

use super::super::{App, Focus, PreviewPresentation};

impl App {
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
            self.enqueue(Effect::LoadMemo { id });
        }
    }

    pub(super) fn close_memo_preview_overlay(&mut self) {
        self.state.main.preview.presentation = PreviewPresentation::Hidden;
        self.state.main.preview.scroll = 0;
        self.state.main.preview.max_scroll = 0;
        self.state.main.preview.pending_load = None;
        self.state.main.preview.pending_open_after_page_load = None;
        self.state.main.pending_open_overlay_preview = None;
        self.state.main.pending_open_overlay_preview_after_page_load = None;
        if self.state.main.focus == Focus::Preview {
            self.focus_memo_list();
        }
    }

    pub(super) fn toggle_memo_preview_fullscreen(&mut self) {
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

    pub(super) fn scroll_memo_preview_by(&mut self, delta: i32) {
        let max = if self.state.main.preview.max_scroll == 0 {
            u16::MAX
        } else {
            self.state.main.preview.max_scroll
        } as i32;
        let current = self.state.main.preview.scroll as i32;
        let next = (current + delta).clamp(0, max);
        self.state.main.preview.scroll = next as u16;
    }

    pub(super) fn scroll_memo_preview_to_top(&mut self) {
        self.state.main.preview.scroll = 0;
    }

    pub(super) fn scroll_memo_preview_to_bottom(&mut self) {
        self.state.main.preview.scroll = if self.state.main.preview.max_scroll == 0 {
            u16::MAX
        } else {
            self.state.main.preview.max_scroll
        };
    }

    pub(super) fn preview_prev_memo(&mut self) {
        self.memo_preview_jump_by(-1);
    }

    pub(super) fn preview_next_memo(&mut self) {
        self.memo_preview_jump_by(1);
    }

    pub(super) fn preview_jump_last_loaded(&mut self) {
        if !self.preview_is_visible() {
            return;
        }
        let len = self.state.main.memos.len();
        if len == 0 {
            return;
        }
        let Some(id) = self.select_loaded_memo_row(len - 1) else {
            return;
        };
        self.open_memo_preview_overlay(id);
    }

    fn preview_default_presentation(&self) -> PreviewPresentation {
        if self.layout.main.preview_dock_allowed_by_width {
            PreviewPresentation::Docked
        } else {
            PreviewPresentation::Overlay
        }
    }

    fn memo_preview_jump_by(&mut self, delta: i32) {
        let Some(current_id) = self.selected_memo_id() else {
            return;
        };
        let total = self.state.main.memo_ids_all.len();
        if total == 0 {
            return;
        }

        let current_index = self
            .state
            .main
            .memo_ids_all
            .iter()
            .position(|&id| id == current_id)
            .or_else(|| {
                self.state
                    .main
                    .memos
                    .iter()
                    .position(|memo| memo.id == current_id)
            })
            .or(self.state.main.selected_memo_row)
            .unwrap_or(0)
            .min(total.saturating_sub(1));

        let desired_index = if delta < 0 {
            current_index.saturating_sub(1)
        } else {
            (current_index + 1).min(total.saturating_sub(1))
        };
        if desired_index == current_index {
            return;
        }

        if desired_index < self.state.main.memos.len() {
            let _ = self.select_loaded_memo_row(desired_index);
            let id = self.state.main.memo_ids_all[desired_index];
            self.open_memo_preview_overlay(id);
            return;
        }

        if !self.state.main.has_more_memos {
            return;
        }
        self.state.main.preview.pending_open_after_page_load = Some(current_id);
        self.state.main.pending_open_overlay_preview_after_page_load = Some(current_id);
        self.enqueue(Effect::LoadNextPage {
            desired_select: desired_index,
        });
    }
}
