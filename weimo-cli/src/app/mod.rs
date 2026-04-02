use anyhow::Result;
use std::collections::{HashMap, VecDeque};

use crate::api::ApiClient;
use crate::config;
use crate::domain::memo;
#[cfg(test)]
use crate::model::MemoCreate;
use crate::model::{Memo, MemoId};
use crate::persist::FsSessionStore;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
#[cfg(test)]
use crate::tui::ratatui_vi::ViEditor;

pub(crate) mod command;
mod editing;
mod layout;
mod main_focus;
pub(crate) mod overlay;
pub(crate) mod palette;
mod preview;
mod reducer;
mod results;
mod screens;
mod session;
#[cfg(test)]
pub(crate) mod test_support;
mod util;
mod workspace;

use crate::application::runtime::AppServices;
#[allow(unused_imports)]
pub use crate::application::{
    Action, AppEvent, AppState, Command, CommandToken, Effect, MarkdownHighlighter, MemoListEntry,
    MemoListFilter, MemoListLoadReason, SaveOnSuccess, StatusMessage,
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
                app.set_status_loading("自动登录中...");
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
                let cursor = self.state.main.next_memo_cursor.clone()?;
                Some(Command::LoadNextPage {
                    token,
                    filter: self.current_memo_filter(),
                    cursor,
                    page_size: self.memo_page_size(),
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

    fn current_memo_filter(&self) -> MemoListFilter {
        MemoListFilter {
            tag: (!self.state.main.selected_tag.is_empty())
                .then(|| self.state.main.selected_tag.clone()),
            text: self.state.main.memo_search.applied.clone(),
        }
    }

    pub(crate) fn palette_commands(&self) -> Vec<crate::tui::ratatui_command_palette::Command> {
        command::all_commands()
            .iter()
            .filter(|cmd| command::command_available(cmd.id.as_ref(), &self.state))
            .map(|cmd| {
                let shortcut =
                    command::shortcuts_text_for_command(cmd.id.as_ref(), &self.config.keymap);
                crate::tui::ratatui_command_palette::Command {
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

    fn enqueue(&mut self, effect: Effect) {
        self.effects.push_back(effect);
    }

    pub(crate) fn clear_status(&mut self) {
        self.state.global.status = StatusMessage::default();
    }

    pub(crate) fn set_status_loading(&mut self, text: impl Into<String>) {
        self.state.global.status = StatusMessage::loading(text);
    }

    pub(crate) fn set_status_error(&mut self, text: impl Into<String>) {
        self.state.global.status = StatusMessage::error(text);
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
mod tests;
