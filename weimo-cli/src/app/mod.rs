use anyhow::Result;
use std::collections::{HashMap, VecDeque};

use crate::api::ApiClient;
use crate::config;
use crate::domain::memo;
use crate::model::{Memo, MemoCreate, MemoId};
use crate::persist::FsSessionStore;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui_vi::ViEditor;

pub(crate) mod command;
mod layout;
mod main_focus;
pub(crate) mod overlay;
pub(crate) mod palette;
mod preview;
mod screens;
mod util;

use crate::application::runtime::AppServices;
pub use crate::application::{
    Action, AppEvent, AppState, Command, CommandResult, CommandToken, Effect, MarkdownHighlighter,
    MemoListEntry, MemoListFilter, MemoListLoadReason, RenderFeedback, SaveOnSuccess,
};
pub(crate) use overlay::Overlay;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Login,
    Register,
    Workspace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspacePane {
    Sidebar,
    MemoList,
    Preview,
}

pub type Focus = WorkspacePane;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewPresentation {
    Hidden,
    Docked,
    Overlay,
    Fullscreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorPresentation {
    Hidden,
    Overlay,
    Fullscreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKind {
    Create,
    Update(MemoId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirm {
    DeleteMemo { id: MemoId },
    DiscardEditor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PaletteAction {
    Close,
    Submit(String),
}

fn palette_input_char(key: KeyEvent) -> Option<char> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    match key.code {
        KeyCode::Char(ch)
            if !key.modifiers.contains(KeyModifiers::CONTROL)
                && !key.modifiers.contains(KeyModifiers::ALT)
                && !key.modifiers.contains(KeyModifiers::META) =>
        {
            Some(ch)
        }
        _ => None,
    }
}

pub struct App {
    pub config: config::AppConfig,
    pub state: AppState,
    pub(crate) ui: crate::ui::state::UiState,
    effects: VecDeque<Effect>,
    pub(crate) layout: layout::LayoutCache,
    next_request_id: u64,
    command_epoch: u64,
}

impl App {
    pub async fn new() -> Result<(Self, AppServices)> {
        let config = config::load_or_init_config()?;
        let base_url = config::resolved_base_url(&config)?;
        let base_url_str = base_url.to_string();
        let mut api = ApiClient::new(base_url)?;
        let session_store: Box<dyn crate::application::SessionStore + Send + Sync> =
            Box::new(FsSessionStore);

        let mut app = Self {
            config,
            state: AppState::default(),
            ui: crate::ui::state::UiState::default(),
            effects: VecDeque::new(),
            layout: layout::LayoutCache::default(),
            next_request_id: 1,
            command_epoch: 0,
        };

        match session_store.load().await {
            Ok(Some(session)) if session.version == 1 && session.base_url == base_url_str => {
                app.state.login.username = session.username;
                api.set_refresh_token(Some(session.refresh_token));
                app.state.global.status = "自动登录中...".to_string();
                app.enqueue(Effect::AutoLogin);
            }
            Ok(_) => {}
            Err(e) => {
                app.set_status_err("读取本地登录信息失败", e);
            }
        }

        Ok((
            app,
            AppServices {
                api: Box::new(api),
                session_store,
            },
        ))
    }

    #[cfg(test)]
    pub(crate) fn new_for_test<A>(_api: A, config: config::AppConfig, state: AppState) -> Self {
        Self {
            config,
            state,
            ui: crate::ui::state::UiState::default(),
            effects: VecDeque::new(),
            layout: layout::LayoutCache::default(),
            next_request_id: 1,
            command_epoch: 0,
        }
    }

    pub fn on_key(&mut self, key: crossterm::event::KeyEvent) -> Result<()> {
        crate::ui::controller::handle_key(self, key)
    }

    pub fn handle_event(&mut self, event: AppEvent) -> Result<()> {
        match event {
            AppEvent::Key(key) => self.on_key(key),
            AppEvent::Tick => Ok(()),
            AppEvent::Rendered(feedback) => self.apply_render_feedback(feedback),
            AppEvent::CommandFinished(result) => self.apply_command_result(*result),
        }
    }

    pub fn drain_commands(&mut self) -> Vec<Command> {
        let mut commands = Vec::new();
        while let Some(effect) = self.effects.pop_front() {
            if let Some(command) = self.command_from_effect(effect) {
                commands.push(command);
            }
        }
        commands
    }

    fn command_from_effect(&mut self, effect: Effect) -> Option<Command> {
        let token = self.next_command_token();
        match effect {
            Effect::AutoLogin => Some(Command::AutoLogin { token }),
            Effect::Login(info) => Some(Command::Login {
                token,
                username: info.username.clone(),
                info,
            }),
            Effect::Register(info) => Some(Command::Register { token, info }),
            Effect::RefreshAll => Some(Command::RefreshAll {
                token,
                keep_selected: self.selected_tag_in_list(),
                filter: self.current_memo_filter(),
                page_size: self.memo_page_size(),
            }),
            Effect::LoadMemoList { filter, reason } => Some(Command::LoadMemoList {
                token,
                filter,
                reason,
                page_size: self.memo_page_size(),
            }),
            Effect::LoadNextPage { desired_select } => {
                let total = self.state.main.memo_ids_all.len();
                let page_size = self.memo_page_size();
                let range = util::next_page_range(self.state.main.memos_loaded, total, page_size)?;
                let ids = self.state.main.memo_ids_all[range].to_vec();
                Some(Command::LoadNextPage {
                    token,
                    ids,
                    desired_select,
                })
            }
            Effect::LoadMemo { id } => Some(Command::LoadMemo { token, id }),
            Effect::CreateMemo(info) => Some(Command::CreateMemo { token, info }),
            Effect::UpdateMemo { id, info } => Some(Command::UpdateMemo { token, id, info }),
            Effect::DeleteMemo { id } => Some(Command::DeleteMemo { token, id }),
            Effect::ClearSession => Some(Command::ClearSession { token }),
        }
    }

    fn next_command_token(&mut self) -> CommandToken {
        let token = CommandToken {
            epoch: self.command_epoch,
            request_id: self.next_request_id,
        };
        self.next_request_id = self.next_request_id.wrapping_add(1);
        token
    }

    fn bump_command_epoch(&mut self) {
        self.command_epoch = self.command_epoch.wrapping_add(1);
    }

    fn memo_page_size(&self) -> usize {
        util::memo_page_size(self.layout.main.memo_list_visible_rows)
    }

    pub(crate) fn memo_search_bar_visible(&self) -> bool {
        self.state.main.memo_search.editing || self.state.main.memo_search.applied.is_some()
    }

    fn current_memo_filter(&self) -> MemoListFilter {
        MemoListFilter {
            tag: (!self.state.main.selected_tag.is_empty())
                .then(|| self.state.main.selected_tag.clone()),
            text: self.state.main.memo_search.applied.clone(),
        }
    }

    fn apply_render_feedback(&mut self, feedback: RenderFeedback) -> Result<()> {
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

    pub(crate) fn palette_commands(&self) -> Vec<ratatui_command_palette::Command> {
        command::all_commands()
            .iter()
            .filter(|cmd| command::command_available(cmd.id.as_ref(), &self.state))
            .map(|cmd| {
                let shortcut =
                    command::shortcuts_text_for_command(cmd.id.as_ref(), &self.config.keymap);
                ratatui_command_palette::Command {
                    id: cmd.id.clone(),
                    name: cmd.name.clone(),
                    description: cmd.description.clone(),
                    category: cmd.category.clone(),
                    shortcut: Some(shortcut.into()),
                }
            })
            .collect()
    }

    fn run_palette_item(&mut self, item: &str) -> Vec<Action> {
        command::run_command(item, &self.state)
    }

    pub(crate) fn command_dock_binding(&self) -> &crate::keymap::KeyBindings {
        &self.config.keymap.global.focus_command_dock
    }

    pub(crate) fn command_dock_expanded(&self) -> bool {
        self.state.global.command_dock.expanded
    }

    pub(crate) fn editor_visible(&self) -> bool {
        self.state.editor.presentation != EditorPresentation::Hidden
    }

    pub(crate) fn preview_is_visible(&self) -> bool {
        self.state.main.preview.presentation != PreviewPresentation::Hidden
    }

    pub(crate) fn preview_focus_active(&self) -> bool {
        matches!(
            self.state.main.preview.presentation,
            PreviewPresentation::Overlay | PreviewPresentation::Fullscreen
        ) || (self.state.main.preview.presentation == PreviewPresentation::Docked
            && self.state.main.focus == Focus::Preview)
    }

    fn open_command_dock(&mut self) {
        self.state.global.command_dock.palette =
            palette::PaletteState::new(self.palette_commands());
        self.state.global.command_dock.expanded = true;
    }

    fn close_command_dock(&mut self) {
        self.state.global.command_dock.expanded = false;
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

    fn visible_panes(&self) -> Vec<Focus> {
        let mut panes = Vec::new();
        if self.sidebar_effective_visible() {
            panes.push(Focus::Sidebar);
        }
        panes.push(Focus::MemoList);
        if self.state.main.preview.presentation == PreviewPresentation::Docked {
            panes.push(Focus::Preview);
        }
        panes
    }

    fn reset_editor_render_cache(&mut self) {
        self.ui.editor.textarea_cache = ratatui_vi::TextareaCache::default();
    }

    fn toggle_sidebar(&mut self) {
        self.state.main.sidebar_visible = !self.state.main.sidebar_visible;
        if self.sidebar_effective_visible() {
            self.state.main.focus = Focus::Sidebar;
        } else if self.state.main.focus == Focus::Sidebar {
            self.state.main.focus = Focus::MemoList;
        }
        self.state.global.status =
            if self.state.main.sidebar_visible && !self.layout.main.sidebar_allowed_by_width {
                "屏幕过窄，已自动隐藏左侧边栏".to_string()
            } else if self.state.main.sidebar_visible {
                "已显示左侧边栏".to_string()
            } else {
                "已隐藏左侧边栏".to_string()
            };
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

    fn focus_next_pane(&mut self) {
        let panes = self.visible_panes();
        if panes.is_empty() {
            return;
        }
        let current_idx = panes
            .iter()
            .position(|pane| *pane == self.state.main.focus)
            .unwrap_or(0);
        let next = panes[(current_idx + 1) % panes.len()];
        self.state.main.focus = next;
    }

    fn focus_prev_pane(&mut self) {
        let panes = self.visible_panes();
        if panes.is_empty() {
            return;
        }
        let current_idx = panes
            .iter()
            .position(|pane| *pane == self.state.main.focus)
            .unwrap_or(0);
        let prev = if current_idx == 0 {
            panes[panes.len() - 1]
        } else {
            panes[current_idx - 1]
        };
        self.state.main.focus = prev;
    }

    pub fn dispatch<I: IntoIterator<Item = Action>>(&mut self, actions: I) -> Result<()> {
        for action in actions {
            self.dispatch_one(action)?;
        }
        Ok(())
    }

    fn open_memo_preview_overlay(&mut self, id: MemoId) {
        if self.state.main.preview.presentation == PreviewPresentation::Hidden {
            self.state.main.preview.presentation = self.preview_default_presentation();
        }
        self.state.main.preview.pending_open_after_page_load = None;
        self.state.main.pending_open_overlay_preview_after_page_load = None;

        if self.state.main.memo_cache.contains_key(&id) {
            self.state.main.preview.pending_load = None;
            self.state.main.pending_open_overlay_preview = None;
            self.state.global.status = "已打开预览".to_string();
        } else {
            self.state.main.preview.pending_load = Some(id);
            self.state.main.pending_open_overlay_preview = Some(id);
            self.state.global.status = "加载中...".to_string();
            self.enqueue(Effect::LoadMemo { id });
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

        let Some(id) = self.state.main.memo_ids_all.get(desired_idx).copied() else {
            return;
        };
        self.state.main.preview.pending_open_after_page_load = Some(id);
        self.state.main.pending_open_overlay_preview_after_page_load = Some(id);
        self.state.global.status = "加载中...".to_string();
        self.enqueue(Effect::LoadNextPage {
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
                self.state.global.status = "选择标签".to_string();
            }
            Action::CloseTagPicker => {
                self.clear_pending_g();
                self.state.global.overlays.close_tag_picker();
                self.state.global.status = "已取消".to_string();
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
                    Confirm::DeleteMemo { id } => self.delete_memo_by_id(id)?,
                    Confirm::DiscardEditor => {
                        self.state.editor.presentation = EditorPresentation::Hidden;
                        self.state.main.focus = self.state.editor.return_focus;
                        if let Some(presentation) = self.state.editor.restore_preview.take() {
                            self.state.main.preview.presentation = presentation;
                        }
                        self.state.editor.vim = ViEditor::default();
                        self.state.editor.tag_completion.reset();
                        self.reset_editor_render_cache();
                        self.state.global.status = "已取消".to_string();
                    }
                }
            }
            Action::ConfirmNo => {
                self.state.global.overlays.clear_confirm();
                self.state.global.status = "已取消".to_string();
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
            Action::FocusNextPane => self.focus_next_pane(),
            Action::FocusPrevPane => self.focus_prev_pane(),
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

    fn enqueue(&mut self, effect: Effect) {
        self.effects.push_back(effect);
    }

    fn apply_command_result(&mut self, result: CommandResult) -> Result<()> {
        if result.token().epoch != self.command_epoch {
            return Ok(());
        }

        match result {
            CommandResult::AutoLogin { result, .. } => match result {
                Ok(()) => {
                    self.state.global.status = "自动登录成功".to_string();
                    self.enter_main();
                }
                Err(e) => {
                    self.enqueue(Effect::ClearSession);
                    self.set_status_err("自动登录失败", e);
                }
            },
            CommandResult::Login { result, .. } => match result {
                Ok(()) => {
                    self.state.global.status = "登录成功".to_string();
                    self.state.login.password.clear();
                    self.enter_main();
                }
                Err(e) => {
                    self.set_status_err("登录失败", e);
                }
            },
            CommandResult::Register { result, .. } => match result {
                Ok(()) => {
                    self.state.global.status = "注册成功，返回登录".to_string();
                    self.state.global.screen = Screen::Login;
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
                    self.state.main.stats = data.stats;
                    self.state.main.tag_meta = data.tag_meta;
                    self.rebuild_tag_tree(keep_selected);
                    self.reset_memos(data.memo_ids);
                    let loaded_until = data.first_page_ids.len();
                    self.apply_loaded_page(
                        data.first_page_ids,
                        data.first_page_memos,
                        loaded_until,
                        0,
                    );
                    self.sync_selected_memo_with_selected_row();
                    self.state.global.status = "已刷新".to_string();
                }
                Err(e) => self.set_status_err("刷新失败", e),
            },
            CommandResult::LoadMemoList { result, reason, .. } => match result {
                Ok(data) => {
                    self.reset_memos(data.memo_ids);
                    let loaded_until = data.first_page_ids.len();
                    self.apply_loaded_page(
                        data.first_page_ids,
                        data.first_page_memos,
                        loaded_until,
                        0,
                    );
                    self.sync_selected_memo_with_selected_row();
                    self.state.global.status = match reason {
                        MemoListLoadReason::TagChanged => "已切换标签".to_string(),
                        MemoListLoadReason::SearchApplied => "已应用搜索".to_string(),
                        MemoListLoadReason::SearchCleared => "已清除搜索".to_string(),
                    };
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
                    self.apply_loaded_page(
                        data.ids,
                        data.memos,
                        data.loaded_until,
                        data.desired_select,
                    );
                    self.sync_selected_memo_with_selected_row();
                    if self.preview_is_visible() {
                        if let Some(id) =
                            self.state.main.preview.pending_open_after_page_load.take()
                        {
                            self.open_memo_preview_overlay(id);
                        }
                    } else {
                        self.state.main.preview.pending_open_after_page_load = None;
                    }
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
                        self.state.global.status = "已打开预览".to_string();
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
                    self.state.global.status = "已创建笔记".to_string();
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
                    self.state.global.status = "已更新笔记".to_string();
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
                    self.state.global.status = "已删除笔记".to_string();
                }
                Err(e) => self.set_status_err("删除失败", e),
            },
            CommandResult::ClearSession { .. } => {}
        }
        Ok(())
    }

    pub fn refresh_all(&mut self) -> Result<()> {
        self.bump_command_epoch();
        self.state.global.status = "刷新中...".to_string();
        self.enqueue(Effect::RefreshAll);
        Ok(())
    }

    fn enter_main(&mut self) {
        self.state.global.screen = Screen::Workspace;
        self.state.main.focus = Focus::MemoList;
        self.bump_command_epoch();
        self.enqueue(Effect::RefreshAll);
        self.state.global.status = "已进入主界面".to_string();
    }

    fn logout(&mut self) {
        self.bump_command_epoch();
        self.enqueue(Effect::ClearSession);
        self.state.global.screen = Screen::Login;
        self.state.global.overlays = Default::default();
        self.state.global.status = "已退出登录".to_string();

        self.state.global.me = None;
        self.state.main.stats = None;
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
    }

    fn select_tag(&mut self) -> Result<()> {
        let Some(tag) = self.ui.main.tag_state.selected_id().cloned() else {
            return Ok(());
        };
        self.state.main.selected_tag = tag;
        self.state.global.status = "切换标签中...".to_string();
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
        self.state.global.status = "搜索笔记".to_string();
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
        self.state.global.status = "已取消搜索输入".to_string();
    }

    pub(crate) fn apply_memo_search(&mut self) {
        let query = self.state.main.memo_search.draft.trim().to_string();
        self.state.main.memo_search.editing = false;
        self.state.main.memo_search.draft = query.clone();
        let reason = if query.is_empty() {
            self.state.main.memo_search.applied = None;
            self.state.global.status = "清除搜索中...".to_string();
            MemoListLoadReason::SearchCleared
        } else {
            self.state.main.memo_search.applied = Some(query);
            self.state.global.status = "搜索中...".to_string();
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
        self.state.global.status = "清除搜索中...".to_string();
        self.bump_command_epoch();
        self.enqueue(Effect::LoadMemoList {
            filter: self.current_memo_filter(),
            reason: MemoListLoadReason::SearchCleared,
        });
    }

    fn selected_tag_in_list(&self) -> Option<String> {
        crate::ui::adapter::tag_tree::selected_tag_id(&self.ui)
    }

    fn rebuild_tag_tree(&mut self, keep_selected: Option<String>) {
        crate::ui::adapter::tag_tree::rebuild_from_meta(
            &mut self.ui,
            self.state.main.tag_meta.as_ref(),
            keep_selected,
        );
    }

    fn reset_memos(&mut self, ids: Vec<MemoId>) {
        self.state.main.memo_ids_all = ids;
        self.state.main.memos_loaded = 0;
        self.state.main.memos.clear();
        self.state.main.selected_memo_row = None;
        self.ui.main.memos_state.select(None);
        self.state.main.memo_cache.clear();
        self.state.main.memo = None;
    }

    fn apply_loaded_page(
        &mut self,
        ids: Vec<MemoId>,
        memos: Vec<crate::application::command::MemoPayload>,
        loaded_until: usize,
        desired_select: usize,
    ) {
        let memos: Vec<Memo> = memos.into_iter().map(Into::into).collect();
        let entries = build_memo_list_entries(&ids, &memos);
        for m in memos {
            self.state.main.memo_cache.insert(m.id, m);
        }
        let prev_len = self.state.main.memos.len();
        self.state.main.memos.extend(entries);
        self.state.main.memos_loaded = loaded_until;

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

    fn memos_prev(&mut self) {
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

    fn memos_next(&mut self) {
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

        if self.state.main.memos_loaded < self.state.main.memo_ids_all.len() {
            self.enqueue(Effect::LoadNextPage {
                desired_select: cur + 1,
            });
        } else {
            self.state.main.selected_memo_row = Some(cur);
            self.ui.main.memos_state.select(Some(cur));
        }
    }

    fn open_selected_memo(&mut self) -> Result<()> {
        self.sync_selected_memo_with_selected_row();
        if self.state.main.memo.is_some() {
            self.state.global.status = "已加载笔记".to_string();
        } else {
            let has_selection = self.state.main.selected_memo_row.is_some();
            self.state.global.status = if has_selection {
                "加载中...".to_string()
            } else {
                "未选中笔记".to_string()
            };
        }
        Ok(())
    }

    fn start_create_memo(&mut self) {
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
        self.state.global.status = "新建笔记".to_string();
    }

    fn start_edit_memo(&mut self) {
        let Some(memo) = self.state.main.memo.as_ref() else {
            self.state.global.status = "未选中笔记".to_string();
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
        self.state.global.status = "编辑笔记".to_string();
    }

    fn save_editor(&mut self) -> Result<()> {
        let text = self.state.editor.vim.buffer().text();
        let info = memo::parse_content_with_tags(&text);
        self.state.global.status = "保存中...".to_string();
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

    fn prompt_delete_selected(&mut self) {
        let id = self.state.main.memo.as_ref().map(|m| m.id).or_else(|| {
            self.state
                .main
                .selected_memo_row
                .and_then(|i| self.state.main.memos.get(i).map(|m| m.id))
        });
        let Some(id) = id else {
            self.state.global.status = "未选中笔记".to_string();
            return;
        };
        self.state
            .global
            .overlays
            .push_confirm(Confirm::DeleteMemo { id });
    }

    fn delete_memo_by_id(&mut self, id: MemoId) -> Result<()> {
        self.state.global.status = "删除笔记...".to_string();
        self.enqueue(Effect::DeleteMemo { id });
        Ok(())
    }

    fn set_status_err<E: std::fmt::Display>(&mut self, ctx: &str, e: E) {
        self.state.global.status = format!("{}: {}", ctx, e);
    }

    fn apply_saved_memo_to_local_state(&mut self, id: MemoId, info: &MemoCreate) {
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

fn build_memo_list_entries(ids: &[MemoId], memos: &[Memo]) -> Vec<MemoListEntry> {
    let map: HashMap<MemoId, &Memo> = memos.iter().map(|m| (m.id, m)).collect();
    ids.iter()
        .map(|id| {
            let m = map.get(id).copied();
            let date = m.map(|m| memo::memo_date(&m.mt)).unwrap_or_default();
            let preview = m
                .map(|m| memo::memo_preview(&m.content))
                .unwrap_or_default();
            MemoListEntry {
                id: *id,
                date,
                preview,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
    use url::Url;

    use crate::application::command::MemoPayload;
    use crate::application::{CommandResult, CommandToken};
    use crate::model::TreeMeta;

    use super::*;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(
            api,
            crate::config::AppConfig::default(),
            AppState::default(),
        )
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    fn key_mod(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    fn show_editor(app: &mut App) {
        app.state.global.screen = Screen::Workspace;
        app.state.editor.presentation = EditorPresentation::Overlay;
    }

    fn move_command_selection_to(app: &mut App, target: &str, next_key: KeyEvent) {
        let steps = app
            .state
            .global
            .command_dock
            .palette
            .filtered_indices()
            .len()
            .max(1);
        for _ in 0..steps {
            if app
                .state
                .global
                .command_dock
                .palette
                .selected_id()
                .is_some_and(|id| id == target)
            {
                return;
            }
            app.dispatch([Action::CommandDockHandle(next_key)]).unwrap();
        }
        panic!("command not found in dock: {target}");
    }

    #[test]
    fn apply_saved_memo_to_local_state_updates_cache_memo_and_list_preview() {
        let mut app = app_for_test();
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec!["old".to_string()],
                content: "old content".to_string(),
            },
        );
        app.state.main.memo = Some(Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec!["old".to_string()],
            content: "old content".to_string(),
        });
        app.state.main.memos = vec![MemoListEntry {
            id: 1,
            date: "2026-01-01".to_string(),
            preview: "old".to_string(),
        }];

        let info = MemoCreate {
            content: "new content".to_string(),
            tags: vec!["new".to_string()],
        };
        app.apply_saved_memo_to_local_state(1, &info);

        let cached = app.state.main.memo_cache.get(&1).unwrap();
        assert_eq!(cached.content, "new content");
        assert_eq!(cached.tags, vec!["new".to_string()]);
        let selected = app.state.main.memo.as_ref().unwrap();
        assert_eq!(selected.content, "new content");
        assert_eq!(selected.tags, vec!["new".to_string()]);
        assert_eq!(
            app.state.main.memos[0].preview,
            memo::memo_preview("new content")
        );
    }

    #[test]
    fn help_key_matches_ctrl_h_only() {
        let cfg = crate::config::AppConfig::default();
        assert!(
            cfg.keymap
                .global
                .toggle_help
                .matches_any_chord(key_mod(KeyCode::Char('h'), KeyModifiers::CONTROL))
        );
        assert!(
            !cfg.keymap
                .global
                .toggle_help
                .matches_any_chord(key(KeyCode::Char('?')))
        );
        assert!(
            !cfg.keymap
                .global
                .toggle_help
                .matches_any_chord(key(KeyCode::F(1)))
        );
    }

    #[test]
    fn preview_markdown_source_moves_tags_to_final_editor_style_line() {
        let m = Memo {
            id: 42,
            ct: "2026-01-01".to_string(),
            mt: "2026-01-02".to_string(),
            tags: vec!["a".to_string(), "b".to_string()],
            content: "hello".to_string(),
        };
        let s = App::preview_markdown_source(&m);
        assert!(!s.contains("42"));
        assert!(!s.contains("2026-01-01"));
        assert!(!s.contains("2026-01-02"));
        assert!(s.contains("hello"));
        assert!(!s.contains("标签:"));
        assert!(s.ends_with("#a #b"));
    }

    #[test]
    fn preview_markdown_source_supports_slash_tags_and_omits_empty_tag_placeholder() {
        let m = Memo {
            id: 42,
            ct: "2026-01-01".to_string(),
            mt: "2026-01-02".to_string(),
            tags: vec!["tag/name".to_string()],
            content: "hello".to_string(),
        };
        let s = App::preview_markdown_source(&m);
        assert!(s.ends_with("#tag/name"));
        assert!(!s.contains("(无)"));
        assert!(!s.contains("标签:"));
    }

    #[test]
    fn preview_markdown_source_omits_tag_line_when_no_tags() {
        let m = Memo {
            id: 42,
            ct: "2026-01-01".to_string(),
            mt: "2026-01-02".to_string(),
            tags: vec![],
            content: "hello".to_string(),
        };
        let s = App::preview_markdown_source(&m);
        assert!(s.contains("hello"));
        assert!(!s.contains("(无)"));
        assert!(!s.contains("标签:"));
        assert!(!s.ends_with('#'));
    }

    #[test]
    fn preview_markdown_source_keeps_final_tag_line_when_content_is_empty() {
        let m = Memo {
            id: 42,
            ct: "2026-01-01".to_string(),
            mt: "2026-01-02".to_string(),
            tags: vec!["tag/name".to_string()],
            content: "".to_string(),
        };
        let s = App::preview_markdown_source(&m);
        assert!(!s.contains("2026-01-01"));
        assert!(!s.contains("2026-01-02"));
        assert!(s.ends_with("#tag/name"));
        assert!(!s.contains("标签:"));
    }

    #[test]
    fn apply_command_result_create_update_delete_statuses_omit_id() {
        let mut app = app_for_test();

        app.apply_command_result(CommandResult::CreateMemo {
            token: CommandToken {
                epoch: app.command_epoch,
                request_id: 1,
            },
            result: Ok(42),
        })
        .unwrap();
        assert_eq!(app.state.global.status, "已创建笔记");

        app.apply_command_result(CommandResult::UpdateMemo {
            token: CommandToken {
                epoch: app.command_epoch,
                request_id: 2,
            },
            id: 42,
            info: MemoCreate {
                content: "world".to_string(),
                tags: vec![],
            },
            result: Ok(42),
        })
        .unwrap();
        assert_eq!(app.state.global.status, "已更新笔记");

        app.apply_command_result(CommandResult::DeleteMemo {
            token: CommandToken {
                epoch: app.command_epoch,
                request_id: 3,
            },
            id: 42,
            result: Ok(42),
        })
        .unwrap();
        assert_eq!(app.state.global.status, "已删除笔记");
    }

    #[test]
    fn stale_command_result_is_ignored_after_logout_bumps_epoch() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.selected_memo_row = Some(0);
        app.state.main.memos = vec![MemoListEntry {
            id: 42,
            date: String::new(),
            preview: String::new(),
        }];
        app.ui.main.memos_state.select(Some(0));

        app.dispatch([Action::OpenMemoPreview(42)]).unwrap();
        let stale_epoch = app.command_epoch;

        app.logout();
        assert_eq!(app.state.global.screen, Screen::Login);

        app.apply_command_result(CommandResult::LoadMemo {
            token: CommandToken {
                epoch: stale_epoch,
                request_id: 99,
            },
            id: 42,
            result: Ok(MemoPayload {
                id: 42,
                ct: "2026-01-01".to_string(),
                mt: "2026-01-01".to_string(),
                tags: vec!["x".to_string()],
                content: "stale".to_string(),
            }),
        })
        .unwrap();

        assert!(app.state.main.memo_cache.is_empty());
        assert!(app.state.main.memo.is_none());
        assert_eq!(app.state.global.screen, Screen::Login);
    }

    #[test]
    fn toggle_sidebar_hides_sidebar_and_returns_focus_to_memos() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::Sidebar;

        app.dispatch([Action::ToggleSidebar]).unwrap();

        assert!(!app.state.main.sidebar_visible);
        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert_eq!(app.state.global.status, "已隐藏左侧边栏");

        app.dispatch([Action::ToggleSidebar]).unwrap();

        assert!(app.state.main.sidebar_visible);
        assert_eq!(app.state.main.focus, Focus::Sidebar);
        assert_eq!(app.state.global.status, "已显示左侧边栏");
    }

    #[test]
    fn set_focus_tags_is_ignored_when_sidebar_is_hidden() {
        let mut app = app_for_test();
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::MemoList;

        app.dispatch([Action::SetFocus(Focus::Sidebar)]).unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
    }

    #[test]
    fn open_memo_preview_opens_preview_and_toggles_fullscreen() {
        let mut app = app_for_test();
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: "hello".to_string(),
            },
        );

        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert_eq!(
            app.state.main.preview.presentation,
            PreviewPresentation::Overlay
        );
        assert_eq!(app.state.main.preview.pending_load, None);

        app.dispatch([Action::ToggleMemoPreviewFullscreen]).unwrap();
        assert_eq!(
            app.state.main.preview.presentation,
            PreviewPresentation::Fullscreen
        );
    }

    #[test]
    fn memo_preview_ctrl_p_opens_command_dock() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: "hello".to_string(),
            },
        );
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.on_key(key_mod(KeyCode::Char('p'), KeyModifiers::CONTROL))
            .unwrap();
        assert!(app.command_dock_expanded());
        assert!(app.preview_is_visible());
    }

    #[test]
    fn select_tag_focuses_tags_when_sidebar_is_visible() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::MemoList;

        app.dispatch([Action::SelectTag]).unwrap();

        assert_eq!(app.state.main.focus, Focus::Sidebar);
        assert!(!app.state.global.overlays.has_tag_picker());
    }

    #[test]
    fn select_tag_opens_picker_when_sidebar_is_hidden() {
        let mut app = app_for_test();
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::MemoList;

        app.dispatch([Action::SelectTag]).unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert!(app.state.global.overlays.has_tag_picker());
        assert_eq!(app.state.global.status, "选择标签");
    }

    #[test]
    fn activate_selected_tag_closes_picker_and_switches_to_memos() {
        let mut app = app_for_test();
        setup_simple_tag_tree(&mut app);
        app.state.main.focus = Focus::Sidebar;
        app.dispatch([Action::OpenTagPicker]).unwrap();

        app.dispatch([Action::ActivateSelectedTag]).unwrap();

        assert!(!app.state.global.overlays.has_tag_picker());
        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert_eq!(app.state.main.selected_tag, "a");
        match app.effects.pop_front() {
            Some(Effect::LoadMemoList { filter, reason }) => {
                assert_eq!(filter.tag.as_deref(), Some("a"));
                assert_eq!(reason, MemoListLoadReason::TagChanged);
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn activating_selected_tag_preserves_applied_search_filter() {
        let mut app = app_for_test();
        setup_simple_tag_tree(&mut app);
        app.state.main.memo_search.applied = Some("axum".to_string());

        app.dispatch([Action::ActivateSelectedTag]).unwrap();

        match app.effects.pop_front() {
            Some(Effect::LoadMemoList { filter, reason }) => {
                assert_eq!(filter.tag.as_deref(), Some("a"));
                assert_eq!(filter.text.as_deref(), Some("axum"));
                assert_eq!(reason, MemoListLoadReason::TagChanged);
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn command_dock_select_tag_closes_preview_and_focuses_tags_when_sidebar_is_visible() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: "hello".to_string(),
            },
        );
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.dispatch([Action::ToggleCommandDock]).unwrap();
        move_command_selection_to(&mut app, "select_tag", key(KeyCode::Down));
        app.dispatch([Action::CommandDockHandle(key(KeyCode::Enter))])
            .unwrap();

        assert_eq!(app.state.main.focus, Focus::Sidebar);
        assert!(!app.command_dock_expanded());
        assert!(!app.preview_is_visible());
        assert!(!app.state.global.overlays.has_tag_picker());
    }

    #[test]
    fn command_dock_select_tag_closes_preview_and_opens_picker_when_sidebar_is_hidden() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.sidebar_visible = false;
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: "hello".to_string(),
            },
        );
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.dispatch([Action::ToggleCommandDock]).unwrap();
        move_command_selection_to(&mut app, "select_tag", key(KeyCode::Down));
        app.dispatch([Action::CommandDockHandle(key(KeyCode::Enter))])
            .unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert!(!app.command_dock_expanded());
        assert!(!app.preview_is_visible());
        assert!(app.state.global.overlays.has_tag_picker());
    }

    #[test]
    fn command_dock_uses_configured_keymap() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.config.keymap.overlay.palette.accept = "Ctrl+O".parse().unwrap();
        app.config.keymap.overlay.palette.close = "Ctrl+W".parse().unwrap();
        app.config.keymap.overlay.palette.up = "k".parse().unwrap();
        app.config.keymap.overlay.palette.down = "j".parse().unwrap();
        app.config.keymap.overlay.palette.backspace = "Ctrl+H".parse().unwrap();

        app.dispatch([Action::ToggleCommandDock]).unwrap();
        move_command_selection_to(&mut app, "toggle_help", key(KeyCode::Char('j')));
        app.dispatch([Action::CommandDockHandle(key_mod(
            KeyCode::Char('o'),
            KeyModifiers::CONTROL,
        ))])
        .unwrap();

        assert!(!app.command_dock_expanded());
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Help(_))
        ));

        app.dispatch([Action::ToggleCommandDock]).unwrap();
        app.dispatch([Action::CommandDockHandle(key_mod(
            KeyCode::Char('w'),
            KeyModifiers::CONTROL,
        ))])
        .unwrap();

        assert!(!app.command_dock_expanded());
    }

    #[test]
    fn memo_preview_h_l_jumps_and_syncs_selection() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_ids_all = vec![1, 2, 3];
        app.state.main.memos_loaded = 3;
        app.state.main.memos = vec![
            MemoListEntry {
                id: 1,
                date: "ct".to_string(),
                preview: "p1".to_string(),
            },
            MemoListEntry {
                id: 2,
                date: "ct".to_string(),
                preview: "p2".to_string(),
            },
            MemoListEntry {
                id: 3,
                date: "ct".to_string(),
                preview: "p3".to_string(),
            },
        ];
        for id in [1, 2, 3] {
            app.state.main.memo_cache.insert(
                id,
                Memo {
                    id,
                    ct: "ct".to_string(),
                    mt: "mt".to_string(),
                    tags: vec![],
                    content: format!("memo {}", id),
                },
            );
        }

        app.state.main.selected_memo_row = Some(0);
        app.ui.main.memos_state.select(Some(0));
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();

        app.on_key(key(KeyCode::Char('l'))).unwrap();
        assert_eq!(app.state.main.selected_memo_row, Some(1));
        assert_eq!(
            app.state.main.preview.presentation,
            PreviewPresentation::Overlay
        );
        assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(2));

        app.on_key(key(KeyCode::Char('h'))).unwrap();
        assert_eq!(app.state.main.selected_memo_row, Some(0));
        assert_eq!(
            app.state.main.preview.presentation,
            PreviewPresentation::Overlay
        );
        assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(1));
    }

    #[test]
    fn memo_preview_h_l_keeps_fullscreen() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_ids_all = vec![1, 2, 3];
        app.state.main.memos_loaded = 3;
        app.state.main.memos = vec![
            MemoListEntry {
                id: 1,
                date: "ct".to_string(),
                preview: "p1".to_string(),
            },
            MemoListEntry {
                id: 2,
                date: "ct".to_string(),
                preview: "p2".to_string(),
            },
            MemoListEntry {
                id: 3,
                date: "ct".to_string(),
                preview: "p3".to_string(),
            },
        ];
        for id in [1, 2, 3] {
            app.state.main.memo_cache.insert(
                id,
                Memo {
                    id,
                    ct: "ct".to_string(),
                    mt: "mt".to_string(),
                    tags: vec![],
                    content: format!("memo {}", id),
                },
            );
        }

        app.state.main.selected_memo_row = Some(0);
        app.ui.main.memos_state.select(Some(0));
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        app.dispatch([Action::ToggleMemoPreviewFullscreen]).unwrap();

        app.on_key(key(KeyCode::Char('l'))).unwrap();
        assert_eq!(
            app.state.main.preview.presentation,
            PreviewPresentation::Fullscreen
        );
        assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(2));

        app.on_key(key(KeyCode::Char('h'))).unwrap();
        assert_eq!(
            app.state.main.preview.presentation,
            PreviewPresentation::Fullscreen
        );
        assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(1));
    }

    #[test]
    fn memo_preview_overlay_l_enqueues_load_next_page_when_not_loaded() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_ids_all = vec![1, 2];
        app.state.main.memos_loaded = 1;
        app.state.main.memos = vec![MemoListEntry {
            id: 1,
            date: "ct".to_string(),
            preview: "p1".to_string(),
        }];
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: "memo 1".to_string(),
            },
        );
        app.state.main.selected_memo_row = Some(0);
        app.ui.main.memos_state.select(Some(0));
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();

        app.on_key(key(KeyCode::Char('l'))).unwrap();
        assert_eq!(
            app.state.main.pending_open_overlay_preview_after_page_load,
            Some(2)
        );
        match app.effects.pop_front() {
            Some(Effect::LoadNextPage { desired_select }) => assert_eq!(desired_select, 1),
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn memo_preview_e_enters_editor_and_closes_preview() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        let memo = Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec![],
            content: "hello".to_string(),
        };
        app.state.main.memo = Some(memo.clone());
        app.state.main.memo_cache.insert(1, memo);
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.on_key(key(KeyCode::Char('e'))).unwrap();
        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert!(!app.preview_is_visible());
    }

    #[test]
    fn memo_preview_d_prompts_delete_above_preview() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        let memo = Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec![],
            content: "hello".to_string(),
        };
        app.state.main.memo = Some(memo.clone());
        app.state.main.memo_cache.insert(1, memo);
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.on_key(key(KeyCode::Char('d'))).unwrap();
        assert!(app.preview_is_visible());
        assert!(app.state.global.overlays.has_confirm());
    }

    #[test]
    fn start_edit_memo_closes_preview() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        let memo = Memo {
            id: 1,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec![],
            content: "hello".to_string(),
        };
        app.state.main.memo = Some(memo.clone());
        app.state.main.memo_cache.insert(1, memo);
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.dispatch([Action::StartEditMemo]).unwrap();
        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert!(!app.preview_is_visible());
    }

    #[test]
    fn refresh_all_keeps_preview_visible_and_enqueues_cmd() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: "hello".to_string(),
            },
        );
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.dispatch([Action::RefreshAll]).unwrap();
        assert!(app.preview_is_visible());
        match app.effects.pop_front() {
            Some(Effect::RefreshAll) => {}
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn logout_closes_preview() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_cache.insert(
            1,
            Memo {
                id: 1,
                ct: "ct".to_string(),
                mt: "mt".to_string(),
                tags: vec![],
                content: "hello".to_string(),
            },
        );
        app.dispatch([Action::OpenMemoPreview(1)]).unwrap();
        assert!(app.preview_is_visible());

        app.dispatch([Action::Logout]).unwrap();
        assert!(!app.preview_is_visible());
        assert_eq!(app.state.global.screen, Screen::Login);
    }

    #[test]
    fn build_memo_list_entries_matches_by_id_and_fills_missing_as_empty() {
        let ids = vec![2, 1];
        let memos = vec![Memo {
            id: 1,
            ct: "2026-01-20".to_string(),
            mt: "2026-01-20 12:34".to_string(),
            tags: vec![],
            content: "hello".to_string(),
        }];
        let out = build_memo_list_entries(&ids, &memos);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].id, 2);
        assert_eq!(out[0].date, "");
        assert_eq!(out[0].preview, "");
        assert_eq!(out[1].id, 1);
        assert_eq!(out[1].date, "2026-01-20");
        assert_eq!(out[1].preview, "hello");
    }

    fn setup_simple_tag_tree(app: &mut App) {
        let meta = TreeMeta {
            label: "A".to_string(),
            tag: "a".to_string(),
            item_count: 1,
            children: vec![TreeMeta {
                label: "B".to_string(),
                tag: "b".to_string(),
                item_count: 1,
                children: vec![],
            }],
        };
        app.state.main.tag_meta = Some(meta);
        app.rebuild_tag_tree(Some("a".to_string()));
    }

    #[test]
    fn tags_left_collapses_when_expanded() {
        let mut app = app_for_test();
        setup_simple_tag_tree(&mut app);

        app.ui.main.tag_state.left();

        assert!(!app.ui.main.tag_state.is_expanded(&"a".to_string()));
        assert_eq!(app.ui.main.tag_state.rows_count(), 1);
        assert_eq!(app.selected_tag_in_list().as_deref(), Some("a"));
    }

    #[test]
    fn tags_left_selects_parent_when_not_collapsing() {
        let mut app = app_for_test();
        setup_simple_tag_tree(&mut app);
        app.ui.main.tag_state.right();

        app.ui.main.tag_state.left();

        assert_eq!(app.selected_tag_in_list().as_deref(), Some("a"));
    }

    #[test]
    fn tags_right_expands_when_collapsed() {
        let mut app = app_for_test();
        setup_simple_tag_tree(&mut app);
        app.ui.main.tag_state.left();

        app.ui.main.tag_state.right();

        assert!(app.ui.main.tag_state.is_expanded(&"a".to_string()));
        assert_eq!(app.ui.main.tag_state.rows_count(), 2);
        assert_eq!(app.selected_tag_in_list().as_deref(), Some("a"));
    }

    #[test]
    fn tags_right_selects_first_child_when_already_expanded() {
        let mut app = app_for_test();
        setup_simple_tag_tree(&mut app);

        app.ui.main.tag_state.right();

        assert_eq!(app.selected_tag_in_list().as_deref(), Some("b"));
    }

    #[test]
    fn memos_next_enqueues_load_next_page_when_more_ids_exist() {
        let mut app = app_for_test();
        app.state.main.memo_ids_all = vec![10, 9];
        app.state.main.memos_loaded = 1;
        app.state.main.memos = vec![MemoListEntry {
            id: 10,
            date: "2026-01-20".to_string(),
            preview: "p".to_string(),
        }];
        app.state.main.selected_memo_row = Some(0);
        app.ui.main.memos_state.select(Some(0));

        app.memos_next();

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::LoadNextPage { desired_select } => assert_eq!(desired_select, 1),
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    fn fill_loaded_memos(app: &mut App, ids: &[MemoId]) {
        app.state.main.memo_ids_all = ids.to_vec();
        app.state.main.memos_loaded = ids.len();
        app.state.main.memos = ids
            .iter()
            .map(|&id| MemoListEntry {
                id,
                date: String::new(),
                preview: String::new(),
            })
            .collect();
        for &id in ids {
            app.state.main.memo_cache.insert(
                id,
                Memo {
                    id,
                    ct: String::new(),
                    mt: String::new(),
                    tags: vec![],
                    content: format!("memo {}", id),
                },
            );
        }
        app.state.main.selected_memo_row = Some(0);
        app.ui.main.memos_state.select(Some(0));
        app.sync_selected_memo_with_selected_row();
    }

    #[test]
    fn memo_preview_gg_jumps_to_first_loaded_memo() {
        use std::time::{Duration, Instant};

        let mut app = app_for_test();
        fill_loaded_memos(&mut app, &[1, 2, 3, 4, 5]);
        app.state.main.selected_memo_row = Some(3);
        app.ui.main.memos_state.select(Some(3));
        app.sync_selected_memo_with_selected_row();
        app.dispatch([Action::OpenMemoPreview(4)]).unwrap();

        let t0 = Instant::now();
        app.dispatch([Action::MemoPreviewGPressed(t0)]).unwrap();
        assert_eq!(app.state.main.selected_memo_row, Some(3));

        app.dispatch([Action::MemoPreviewGPressed(t0 + Duration::from_millis(100))])
            .unwrap();
        assert_eq!(app.state.main.selected_memo_row, Some(0));
        assert!(app.state.main.pending_g_at.is_none());
        assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(1));
        assert!(app.preview_is_visible());
    }

    #[test]
    fn memo_preview_g_jumps_to_last_loaded_memo() {
        let mut app = app_for_test();
        fill_loaded_memos(&mut app, &[10, 9, 8]);
        app.dispatch([Action::OpenMemoPreview(10)]).unwrap();

        app.dispatch([Action::MemoPreviewJumpLastLoaded]).unwrap();

        assert_eq!(app.state.main.selected_memo_row, Some(2));
        assert_eq!(app.state.main.memo.as_ref().map(|m| m.id), Some(8));
        assert!(app.preview_is_visible());
    }

    #[test]
    fn memo_preview_pending_g_is_cleared_by_other_preview_actions() {
        use std::time::Instant;

        let mut app = app_for_test();
        fill_loaded_memos(&mut app, &[1, 2, 3]);
        app.dispatch([Action::OpenMemoPreview(2)]).unwrap();

        app.dispatch([Action::MemoPreviewGPressed(Instant::now())])
            .unwrap();
        assert!(app.state.main.pending_g_at.is_some());

        app.dispatch([Action::MemoPreviewScrollBy(1)]).unwrap();
        assert!(app.state.main.pending_g_at.is_none());
    }

    #[test]
    fn start_create_memo_includes_selected_tag() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.selected_tag = "t".to_string();

        app.start_create_memo();

        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert!(app.state.editor.vim.buffer().text().contains("#t"));
        assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 0));
        assert!(!app.state.editor.vim.dirty());
        match app.state.editor.edit_kind {
            EditKind::Create => {}
            _ => panic!("unexpected edit_kind"),
        }
    }

    #[test]
    fn start_edit_memo_appends_tags_on_last_paragraph() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo = Some(Memo {
            id: 7,
            ct: "ct".to_string(),
            mt: "mt".to_string(),
            tags: vec!["a".to_string(), "b".to_string()],
            content: "hello".to_string(),
        });

        app.start_edit_memo();

        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert_eq!(app.state.global.status, "编辑笔记");
        assert!(app.state.editor.vim.buffer().text().contains("\n\n#a #b"));
        match app.state.editor.edit_kind {
            EditKind::Update(7) => {}
            _ => panic!("unexpected edit_kind"),
        }
    }

    #[test]
    fn delete_memo_by_id_status_omits_id() {
        let mut app = app_for_test();

        app.delete_memo_by_id(42).unwrap();

        assert_eq!(app.state.global.status, "删除笔记...");
    }

    #[test]
    fn editor_esc_does_not_exit_only_switches_mode() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("a");
        app.on_key(key(KeyCode::Char('i'))).unwrap();
        app.on_key(key(KeyCode::Char('x'))).unwrap();

        app.on_key(key(KeyCode::Esc)).unwrap();

        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert_eq!(app.state.editor.vim.mode(), ratatui_vi::ViMode::Normal);
        assert!(!app.state.global.overlays.has_confirm());
    }

    #[test]
    fn editor_esc_exits_in_normal_when_not_dirty() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Esc)).unwrap();

        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
    }

    #[test]
    fn editor_esc_in_normal_opens_discard_confirm_when_dirty() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("a");

        app.on_key(key(KeyCode::Char('i'))).unwrap();
        app.on_key(key(KeyCode::Char('x'))).unwrap();
        app.on_key(key(KeyCode::Esc)).unwrap();
        assert!(app.state.editor.vim.dirty());
        assert_eq!(app.state.editor.vim.mode(), ratatui_vi::ViMode::Normal);

        app.on_key(key(KeyCode::Esc)).unwrap();

        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Confirm(Confirm::DiscardEditor))
        ));
    }

    #[test]
    fn confirm_overlay_y_and_n_no_longer_trigger_default_actions() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("a");

        app.on_key(key(KeyCode::Char('i'))).unwrap();
        app.on_key(key(KeyCode::Char('x'))).unwrap();
        app.on_key(key(KeyCode::Esc)).unwrap();
        app.on_key(key(KeyCode::Esc)).unwrap();
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Confirm(Confirm::DiscardEditor))
        ));

        app.on_key(key(KeyCode::Char('y'))).unwrap();
        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Confirm(Confirm::DiscardEditor))
        ));

        app.on_key(key(KeyCode::Char('n'))).unwrap();
        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Confirm(Confirm::DiscardEditor))
        ));
    }

    #[test]
    fn confirm_overlay_enter_and_esc_remain_default_actions() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("a");

        app.on_key(key(KeyCode::Char('i'))).unwrap();
        app.on_key(key(KeyCode::Char('x'))).unwrap();
        app.on_key(key(KeyCode::Esc)).unwrap();
        app.on_key(key(KeyCode::Esc)).unwrap();
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Confirm(Confirm::DiscardEditor))
        ));

        app.on_key(key(KeyCode::Esc)).unwrap();
        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Overlay);
        assert!(!app.state.global.overlays.has_confirm());

        app.on_key(key(KeyCode::Esc)).unwrap();
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Confirm(Confirm::DiscardEditor))
        ));

        app.on_key(key(KeyCode::Enter)).unwrap();
        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
        assert!(!app.state.global.overlays.has_confirm());
    }

    #[test]
    fn editor_dd_deletes_current_line_and_sets_dirty() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("a\nb\nc");
        app.state.editor.vim.buffer_mut().set_cursor(1, 0);

        app.on_key(key(KeyCode::Char('d'))).unwrap();
        app.on_key(key(KeyCode::Char('d'))).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "a\nc");
        assert!(app.state.editor.vim.dirty());
    }

    #[test]
    fn editor_gg_and_g_jump_to_first_and_last_line() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("a\nb\nc");
        app.state.editor.vim.buffer_mut().set_cursor(2, 0);

        app.on_key(key(KeyCode::Char('g'))).unwrap();
        app.on_key(key(KeyCode::Char('g'))).unwrap();
        assert_eq!(app.state.editor.vim.buffer().cursor().0, 0);

        app.on_key(key(KeyCode::Char('G'))).unwrap();
        assert_eq!(app.state.editor.vim.buffer().cursor().0, 2);
    }

    #[test]
    fn editor_o_inserts_line_below_and_enters_insert() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("a\nc");
        app.state.editor.vim.buffer_mut().set_cursor(0, 0);

        app.on_key(key(KeyCode::Char('o'))).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "a\n\nc");
        assert_eq!(app.state.editor.vim.buffer().cursor(), (1, 0));
        assert_eq!(app.state.editor.vim.mode(), ratatui_vi::ViMode::Insert);
        assert!(app.state.editor.vim.dirty());
    }

    #[test]
    fn editor_cmdline_q_exits_when_not_dirty() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Char(':'))).unwrap();
        app.on_key(key(KeyCode::Char('q'))).unwrap();
        app.on_key(key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
    }

    #[test]
    fn editor_cmdline_wq_enqueues_save() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.edit_kind = EditKind::Create;
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Char(':'))).unwrap();
        app.on_key(key(KeyCode::Char('w'))).unwrap();
        app.on_key(key(KeyCode::Char('q'))).unwrap();
        app.on_key(key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.editor.save_on_success, SaveOnSuccess::Exit);

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::CreateMemo(info) => {
                assert_eq!(info.content, "hello");
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn editor_cmdline_w_enqueues_save_without_exit_intent() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.edit_kind = EditKind::Create;
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Char(':'))).unwrap();
        app.on_key(key(KeyCode::Char('w'))).unwrap();
        app.on_key(key(KeyCode::Enter)).unwrap();

        assert_eq!(app.state.editor.save_on_success, SaveOnSuccess::Stay);

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::CreateMemo(info) => {
                assert_eq!(info.content, "hello");
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn editor_command_save_from_insert_does_not_insert_cmdline() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.edit_kind = EditKind::Create;
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Char('i'))).unwrap();
        assert_eq!(app.state.editor.vim.mode(), ratatui_vi::ViMode::Insert);
        assert!(!app.state.editor.vim.dirty());

        let actions = crate::app::command::run_command("editor_save", &app.state);
        app.dispatch(actions).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "hello");

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::CreateMemo(info) => {
                assert_eq!(info.content, "hello");
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn editor_command_save_quit_from_insert_does_not_insert_cmdline() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.edit_kind = EditKind::Create;
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Char('i'))).unwrap();
        assert_eq!(app.state.editor.vim.mode(), ratatui_vi::ViMode::Insert);
        assert!(!app.state.editor.vim.dirty());

        let actions = crate::app::command::run_command("editor_save_quit", &app.state);
        app.dispatch(actions).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "hello");
        assert_eq!(app.state.editor.save_on_success, SaveOnSuccess::Exit);

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::CreateMemo(info) => {
                assert_eq!(info.content, "hello");
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn editor_command_quit_from_insert_exits_when_not_dirty() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Char('i'))).unwrap();
        assert_eq!(app.state.editor.vim.mode(), ratatui_vi::ViMode::Insert);
        assert!(!app.state.editor.vim.dirty());

        let actions = crate::app::command::run_command("editor_quit", &app.state);
        app.dispatch(actions).unwrap();

        assert_eq!(app.state.editor.vim.buffer().text(), "hello");
        assert_eq!(app.state.global.screen, Screen::Workspace);
        assert_eq!(app.state.editor.presentation, EditorPresentation::Hidden);
    }

    #[test]
    fn editor_insert_mode_inserts_question_mark_and_ctrl_h_opens_help() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("hello");

        app.on_key(key(KeyCode::Char('A'))).unwrap();
        assert_eq!(app.state.editor.vim.mode(), ratatui_vi::ViMode::Insert);

        app.on_key(key(KeyCode::Char('?'))).unwrap();
        assert_eq!(app.state.editor.vim.buffer().text(), "hello?");

        app.on_key(key_mod(KeyCode::Char('h'), KeyModifiers::CONTROL))
            .unwrap();
        assert!(matches!(
            app.state.global.overlays.top(),
            Some(Overlay::Help(_))
        ));
    }

    #[test]
    fn editor_word_motions_w_and_e_move_within_line() {
        let mut app = app_for_test();
        show_editor(&mut app);
        app.state.editor.vim = ViEditor::from_text("hi there you");
        app.state.editor.vim.buffer_mut().set_cursor(0, 0);

        app.on_key(key(KeyCode::Char('w'))).unwrap();
        assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 3));

        app.on_key(key(KeyCode::Char('e'))).unwrap();
        assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 7));

        app.on_key(key(KeyCode::Char('e'))).unwrap();
        assert_eq!(app.state.editor.vim.buffer().cursor(), (0, 11));
    }
}
