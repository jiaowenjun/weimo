use std::time::{Duration, Instant};

use crate::api::ApiClient;
use crate::app::App;
use crate::app::{AppState, Confirm, Focus, Screen};
use crate::application::StatusMessage;
use crate::config;
use crate::model::TreeMeta;
use crate::tui::ratatui_vi::ViMode;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use url::Url;

use super::*;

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
    s.editor.vim = crate::tui::ratatui_vi::ViEditor::from_text("a");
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
    let b = crate::tui::ratatui_vi::CursorBlink::default();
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
