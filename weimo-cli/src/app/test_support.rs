use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use url::Url;

use crate::api::ApiClient;
use crate::app::{App, AppState, EditorPresentation, Screen};
use crate::config;

pub(crate) fn app_for_test() -> App {
    let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
    App::new_for_test(api, config::AppConfig::default(), AppState::default())
}

pub(crate) fn key(code: KeyCode) -> KeyEvent {
    key_with_modifiers(code, KeyModifiers::empty())
}

pub(crate) fn key_mod(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    key_with_modifiers(code, modifiers)
}

pub(crate) fn key_with_modifiers(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent {
        code,
        modifiers,
        kind: KeyEventKind::Press,
        state: KeyEventState::empty(),
    }
}

pub(crate) fn show_editor(app: &mut App) {
    app.state.global.screen = Screen::Workspace;
    app.state.editor.presentation = EditorPresentation::Overlay;
}
