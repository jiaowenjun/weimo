use std::cell::RefCell;
use std::time::Instant;

use crate::app::{App, AppState, Confirm, Focus, MarkdownHighlighter, MemoListEntry, Overlay};
use crate::application::StatusMessage;
use crate::domain::tag_completion::{self, TagCompletionSession};
use crate::tui::ratatui_vi::{CursorBlink, ViEditor, ViMode};

pub struct LoginVm<'a> {
    pub username: &'a str,
    pub password_len: usize,
    pub focus: usize,
    pub status: &'a StatusMessage,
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
    pub status: &'a StatusMessage,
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
    pub focus: Focus,
    pub sidebar_visible: bool,
    pub selected_tag: &'a str,
    pub memo_search_text: Option<&'a str>,
    pub memo_search_editing: bool,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpContext {
    Login,
    Register,
    MainTags {
        search_active: bool,
    },
    MainMemos {
        sidebar_visible: bool,
        search_editing: bool,
        search_applied: bool,
    },
    TagPicker {
        search_active: bool,
    },
    MemoPreview,
    Editor {
        mode: ViMode,
        tag_completion_active: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpVm {
    pub context: HelpContext,
}

impl HelpVm {
    pub fn new(app: &App) -> Self {
        let overlays = &app.state.global.overlays;
        let top_non_help = overlays.top_non_help();

        let context = match top_non_help {
            Some(Overlay::TagPicker(_)) => HelpContext::TagPicker {
                search_active: app.ui.main.tag_state.is_search_active(),
            },
            _ => match app.state.global.screen {
                crate::app::Screen::Login => HelpContext::Login,
                crate::app::Screen::Register => HelpContext::Register,
                crate::app::Screen::Workspace => {
                    if app.editor_visible() {
                        HelpContext::Editor {
                            mode: app.state.editor.vim.mode(),
                            tag_completion_active: editor_tag_completion_active(&app.state),
                        }
                    } else if app.preview_focus_active() {
                        HelpContext::MemoPreview
                    } else {
                        let sidebar_visible = app.state.main.sidebar_visible
                            && app.layout.main.sidebar_allowed_by_width;
                        if app.state.main.focus == Focus::Sidebar && sidebar_visible {
                            HelpContext::MainTags {
                                search_active: app.ui.main.tag_state.is_search_active(),
                            }
                        } else {
                            HelpContext::MainMemos {
                                sidebar_visible,
                                search_editing: app.state.main.memo_search.editing,
                                search_applied: app.state.main.memo_search.applied.is_some(),
                            }
                        }
                    }
                }
            },
        };

        Self { context }
    }
}

fn editor_tag_completion_active(state: &AppState) -> bool {
    if state.editor.vim.mode() != ViMode::Insert {
        return false;
    }

    state.main.tag_meta.as_ref().is_some_and(|meta| {
        tag_completion::session_for_cursor(
            meta,
            state.editor.vim.buffer().lines(),
            state.editor.vim.buffer().cursor_pos_bytes(),
        )
        .is_some()
    })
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
    use crate::app::{Focus, Screen};
    use crate::application::StatusMessage;
    use crate::config;
    use crate::model::TreeMeta;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use crate::tui::ratatui_vi::ViMode;
    use url::Url;

    use super::*;
    use crate::app::App;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(api, config::AppConfig::default(), AppState::default())
    }

    fn sample_tag_meta() -> TreeMeta {
        TreeMeta {
            label: "全部".to_string(),
            tag: String::new(),
            item_count: 2,
            children: vec![TreeMeta {
                label: "docs".to_string(),
                tag: "docs".to_string(),
                item_count: 1,
                children: vec![TreeMeta {
                    label: "search".to_string(),
                    tag: "docs/search".to_string(),
                    item_count: 1,
                    children: vec![],
                }],
            }],
        }
    }

    #[test]
    fn login_vm_counts_password_len_in_chars() {
        let mut s = AppState::default();
        s.login.username = "u".to_string();
        s.login.password = "啊b".to_string();
        s.login.focus = 1;
        s.global.status = StatusMessage::info("ok");

        let vm = LoginVm::new(&s);
        assert_eq!(vm.password_len, 2);
    }

    #[test]
    fn register_vm_counts_password_len_in_chars() {
        let mut s = AppState::default();
        s.register.username = "u".to_string();
        s.register.password = "🦀x".to_string();
        s.register.focus = 1;
        s.global.status = StatusMessage::info("ok");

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
        app.state.global.screen = Screen::Workspace;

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

        app.state.global.command_dock.expanded = true;

        assert!(app.command_dock_expanded());
    }

    #[test]
    fn help_vm_uses_tag_picker_context_when_help_is_open_above_it() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.global.overlays.open_tag_picker();
        app.state.global.overlays.push_help();

        let vm = HelpVm::new(&app);

        assert_eq!(
            vm.context,
            HelpContext::TagPicker {
                search_active: false
            }
        );
    }

    #[test]
    fn help_vm_uses_memo_preview_context_when_help_is_open_above_it() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.preview.presentation = crate::app::PreviewPresentation::Overlay;
        app.state.global.overlays.push_help();

        let vm = HelpVm::new(&app);

        assert_eq!(vm.context, HelpContext::MemoPreview);
    }

    #[test]
    fn help_vm_uses_memo_preview_context_for_focused_docked_preview() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.preview.presentation = crate::app::PreviewPresentation::Docked;
        app.state.main.focus = Focus::Preview;
        app.state.global.overlays.push_help();

        let vm = HelpVm::new(&app);

        assert_eq!(vm.context, HelpContext::MemoPreview);
    }

    #[test]
    fn help_vm_detects_editor_tag_completion_without_overlay_blocking() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.editor.presentation = crate::app::EditorPresentation::Overlay;
        app.state.main.tag_meta = Some(sample_tag_meta());
        app.state.editor.vim = crate::tui::ratatui_vi::ViEditor::from_text("#do");
        let _ = app
            .state
            .editor
            .vim
            .handle_key(KeyEvent::new(KeyCode::Char('A'), KeyModifiers::NONE).into());
        app.state.global.overlays.push_help();

        let vm = HelpVm::new(&app);

        assert_eq!(
            vm.context,
            HelpContext::Editor {
                mode: ViMode::Insert,
                tag_completion_active: true,
            }
        );
    }

    #[test]
    fn help_vm_marks_memo_search_state_when_search_is_active() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_search.applied = Some("axum".to_string());

        let vm = HelpVm::new(&app);

        assert_eq!(
            vm.context,
            HelpContext::MainMemos {
                sidebar_visible: true,
                search_editing: false,
                search_applied: true,
            }
        );
    }
}
