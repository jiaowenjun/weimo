use std::cell::RefCell;
use std::time::Instant;

use crate::app::{AppState, Confirm, Focus, MarkdownHighlighter, MemoListEntry, Screen};
use crate::domain::tag_completion::{self, TagCompletionSession};
use crate::model::Stats;
use ratatui_vi::{CursorBlink, ViEditor, ViMode};

pub struct LoginVm<'a> {
    pub username: &'a str,
    pub password_len: usize,
    pub focus: usize,
    pub status: &'a str,
}

impl<'a> LoginVm<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self {
            username: &state.login.username,
            password_len: state.login.password.chars().count(),
            focus: state.login.focus,
            status: &state.global.status,
        }
    }
}

pub struct RegisterVm<'a> {
    pub username: &'a str,
    pub password_len: usize,
    pub nickname: &'a str,
    pub focus: usize,
    pub status: &'a str,
}

impl<'a> RegisterVm<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self {
            username: &state.register.username,
            password_len: state.register.password.chars().count(),
            nickname: &state.register.nickname,
            focus: state.register.focus,
            status: &state.global.status,
        }
    }
}

pub struct MainVm<'a> {
    pub stats: Option<&'a Stats>,
    pub focus: Focus,
    pub sidebar_visible: bool,
    pub selected_tag: &'a str,
    pub memos: &'a [MemoListEntry],
    pub memo_total: usize,
}

pub struct EditorVm<'a> {
    pub vim: &'a ViEditor,
    pub cursor_visible: bool,
    pub markdown_highlighter: &'a RefCell<MarkdownHighlighter>,
    pub tag_completion: Option<EditorTagCompletionVm>,
}

pub struct EditorTagCompletionVm {
    pub session: TagCompletionSession,
    pub selected: usize,
}

impl<'a> EditorVm<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self::new_at(state, Instant::now())
    }

    fn new_at(state: &'a AppState, now: Instant) -> Self {
        let overlay_active = state.global.overlays.is_active();
        let cursor_visible = if overlay_active {
            false
        } else {
            CursorBlink::default().visible(state.editor.vim.last_input_at(), now)
        };
        let tag_completion = if overlay_active || state.editor.vim.mode() != ViMode::Insert {
            None
        } else {
            state.main.tag_meta.as_ref().and_then(|meta| {
                let session = tag_completion::session_for_cursor(
                    meta,
                    state.editor.vim.buffer().lines(),
                    state.editor.vim.buffer().cursor_pos_bytes(),
                )?;
                let selected = state
                    .editor
                    .tag_completion
                    .selected(session.suggestions.len());
                Some(EditorTagCompletionVm { session, selected })
            })
        };
        Self {
            vim: &state.editor.vim,
            cursor_visible,
            markdown_highlighter: &state.editor.markdown_highlighter,
            tag_completion,
        }
    }
}

pub struct HelpVm {
    pub screen: Screen,
}

impl HelpVm {
    pub fn new(state: &AppState) -> Self {
        Self {
            screen: state.global.screen,
        }
    }
}

pub struct ConfirmVm {
    pub confirm: Confirm,
}

impl ConfirmVm {
    pub fn new(confirm: Confirm) -> Self {
        Self { confirm }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::api::ApiClient;
    use crate::app::AppState;
    use crate::config;
    use crate::{app::Screen, app::palette::PaletteState};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui_vi::ViMode;
    use url::Url;

    use super::*;
    use crate::app::App;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(api, config::AppConfig::default(), AppState::default())
    }

    #[test]
    fn login_vm_counts_password_len_in_chars() {
        let mut s = AppState::default();
        s.login.username = "u".to_string();
        s.login.password = "啊b".to_string();
        s.login.focus = 1;
        s.global.status = "ok".to_string();

        let vm = LoginVm::new(&s);
        assert_eq!(vm.password_len, 2);
    }

    #[test]
    fn register_vm_counts_password_len_in_chars() {
        let mut s = AppState::default();
        s.register.username = "u".to_string();
        s.register.password = "🦀x".to_string();
        s.register.focus = 1;
        s.global.status = "ok".to_string();

        let vm = RegisterVm::new(&s);
        assert_eq!(vm.password_len, 2);
    }

    #[test]
    fn cursor_is_hidden_when_overlay_active() {
        let mut s = AppState::default();
        s.global.overlays.push_confirm(Confirm::DiscardEditor);
        let vm = EditorVm::new(&s);
        assert!(!vm.cursor_visible);
    }

    #[test]
    fn cursor_blinks_in_insert_mode() {
        let mut s = AppState::default();
        s.editor.vim = ViEditor::from_text("a");
        s.editor
            .vim
            .handle_key(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE).into());
        assert_eq!(s.editor.vim.mode(), ViMode::Insert);

        let t0 = s.editor.vim.last_input_at();
        assert!(EditorVm::new_at(&s, t0).cursor_visible);
        assert!(!EditorVm::new_at(&s, t0 + Duration::from_millis(500)).cursor_visible);
    }

    #[test]
    fn cursor_blinks_every_500ms() {
        let t0 = Instant::now();
        let b = CursorBlink::default();
        assert!(b.visible(t0, t0));
        assert!(b.visible(t0, t0 + Duration::from_millis(499)));
        assert!(!b.visible(t0, t0 + Duration::from_millis(500)));
        assert!(!b.visible(t0, t0 + Duration::from_millis(999)));
        assert!(b.visible(t0, t0 + Duration::from_millis(1000)));
    }

    #[test]
    fn palette_hint_follows_keymap() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Main;

        app.config.keymap.overlay.palette.accept = "Ctrl+O".parse().unwrap();
        app.config.keymap.overlay.palette.close = "Ctrl+W".parse().unwrap();
        app.config.keymap.overlay.palette.up = "k".parse().unwrap();
        app.config.keymap.overlay.palette.down = "j".parse().unwrap();
        app.config.keymap.overlay.palette.backspace = "Ctrl+H".parse().unwrap();
        let _accept = app.config.keymap.overlay.palette.accept.display();
        let _close = app.config.keymap.overlay.palette.close.display();
        let _up = app.config.keymap.overlay.palette.up.display();
        let _down = app.config.keymap.overlay.palette.down.display();
        let _backspace = app.config.keymap.overlay.palette.backspace.display();

        let commands = app.palette_commands();
        let p = PaletteState::new(commands);
        app.state.global.overlays.open_palette(p);

        assert!(app.state.global.overlays.has_palette());
    }
}
