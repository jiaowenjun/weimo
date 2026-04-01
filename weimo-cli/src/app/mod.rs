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
use ratatui_vi::ViEditor;

pub(crate) mod command;
mod layout;
mod main_focus;
pub(crate) mod overlay;
pub(crate) mod palette;
mod preview;
mod reducer;
mod results;
mod screens;
mod util;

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
    fn apply_command_result_create_update_delete_do_not_emit_result_status() {
        let mut app = app_for_test();

        app.apply_command_result(CommandResult::CreateMemo {
            token: CommandToken {
                epoch: app.command_epoch,
                request_id: 1,
            },
            result: Ok(42),
        })
        .unwrap();
        assert!(app.state.global.status.is_empty());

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
        assert!(app.state.global.status.is_empty());

        app.apply_command_result(CommandResult::DeleteMemo {
            token: CommandToken {
                epoch: app.command_epoch,
                request_id: 3,
            },
            id: 42,
            result: Ok(42),
        })
        .unwrap();
        assert!(app.state.global.status.is_empty());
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
    fn toggle_sidebar_changes_focus_without_result_status() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::Sidebar;

        app.dispatch([Action::ToggleSidebar]).unwrap();

        assert!(!app.state.main.sidebar_visible);
        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert!(app.state.global.status.is_empty());

        app.dispatch([Action::ToggleSidebar]).unwrap();

        assert!(app.state.main.sidebar_visible);
        assert_eq!(app.state.main.focus, Focus::Sidebar);
        assert!(app.state.global.status.is_empty());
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
    fn select_tag_opens_picker_when_sidebar_is_hidden_without_status() {
        let mut app = app_for_test();
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::MemoList;

        app.dispatch([Action::SelectTag]).unwrap();

        assert_eq!(app.state.main.focus, Focus::MemoList);
        assert!(app.state.global.overlays.has_tag_picker());
        assert!(app.state.global.status.is_empty());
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
        move_command_selection_to(&mut app, "select_tag", key(KeyCode::Char('j')));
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
        move_command_selection_to(&mut app, "select_tag", key(KeyCode::Char('j')));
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
    fn docked_memo_preview_esc_closes_preview_and_returns_to_memos() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.layout.main.preview_dock_allowed_by_width = true;
        app.state.main.memos = vec![MemoListEntry {
            id: 1,
            date: "ct".to_string(),
            preview: "p1".to_string(),
        }];
        app.state.main.selected_memo_row = Some(0);
        app.ui.main.memos_state.select(Some(0));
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
            PreviewPresentation::Docked
        );
        assert_eq!(app.state.main.focus, Focus::Preview);

        app.on_key(key(KeyCode::Esc)).unwrap();

        assert_eq!(
            app.state.main.preview.presentation,
            PreviewPresentation::Hidden
        );
        assert_eq!(app.state.main.focus, Focus::MemoList);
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
        app.state.main.has_more_memos = true;
        app.state.main.next_memo_cursor = Some("cursor-1".to_string());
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
            Some(1)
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
        app.state.main.has_more_memos = true;
        app.state.main.next_memo_cursor = Some("cursor-1".to_string());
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
        assert!(app.state.global.status.is_empty());
        assert!(app.state.editor.vim.buffer().text().contains("\n\n#a #b"));
        match app.state.editor.edit_kind {
            EditKind::Update(7) => {}
            _ => panic!("unexpected edit_kind"),
        }
    }

    #[test]
    fn delete_memo_by_id_enqueues_effect_without_status() {
        let mut app = app_for_test();

        app.delete_memo_by_id(42).unwrap();

        assert!(app.state.global.status.is_empty());
        match app.effects.pop_front() {
            Some(Effect::DeleteMemo { id }) => assert_eq!(id, 42),
            other => panic!("unexpected effect: {:?}", other),
        }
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
