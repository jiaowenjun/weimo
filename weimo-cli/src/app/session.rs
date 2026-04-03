use crate::tui::ratatui_vi::ViEditor;

use crate::application::{Effect, SaveOnSuccess};

use super::{App, EditKind, EditorPresentation, Focus, PreviewPresentation, Screen};

impl App {
    pub(crate) fn handle_auto_login_result(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => self.enter_main(),
            Err(e) => {
                self.enqueue(Effect::ClearSession);
                self.set_status_err("自动登录失败", e);
            }
        }
    }

    pub(crate) fn handle_login_result(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.state.login.password.clear();
                self.enter_main();
            }
            Err(e) => self.set_status_err("登录失败", e),
        }
    }

    pub(crate) fn handle_register_result(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.state.global.screen = Screen::Login;
                self.clear_status();
            }
            Err(e) => self.set_status_err("注册失败", e),
        }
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

        self.reset_workspace_after_logout();
        self.reset_editor_after_logout();

        self.close_command_dock();
        self.state.login.password.clear();
        self.clear_status();
    }

    fn reset_workspace_after_logout(&mut self) {
        self.state.main.tag_meta = None;
        self.state.main.selected_tag.clear();
        self.state.main.memo_search.editing = false;
        self.state.main.memo_search.draft.clear();
        self.state.main.memo_search.applied = None;
        self.ui.main.tag_state = crate::tui::ratatui_tree::TreeState::default();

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
        self.state.main.pending_open_overlay_preview = None;
        self.state.main.pending_open_overlay_preview_after_page_load = None;
        self.state.main.memo_ids_all.clear();
        self.state.main.memo_total_count = 0;
        self.state.main.has_more_memos = false;
        self.state.main.next_memo_cursor = None;
        self.state.main.memos_loaded = 0;
        self.state.main.pending_g_at = None;
    }

    fn reset_editor_after_logout(&mut self) {
        self.state.editor.edit_kind = EditKind::Create;
        self.state.editor.presentation = EditorPresentation::Hidden;
        self.state.editor.return_focus = Focus::MemoList;
        self.state.editor.restore_preview = None;
        self.state.editor.save_on_success = SaveOnSuccess::Stay;
        self.state.editor.vim = ViEditor::default();
        self.state.editor.tag_completion.reset();
        self.reset_editor_render_cache();
    }
}
