mod overlay;
mod preview;
mod tag_picker;

use crossterm::event::{KeyCode, KeyEvent};

use crate::app::{Action, App, Overlay, PreviewPresentation};

pub(crate) fn handle_key(app: &mut App, key: KeyEvent) -> anyhow::Result<()> {
    if app.config.keymap.global.quit.matches_any_chord(key) {
        return app.dispatch([Action::Quit]);
    }

    if matches!(app.state.global.overlays.top(), Some(Overlay::TagPicker(_))) {
        return tag_picker::handle_key(app, key);
    }

    let actions = actions_for_key(app, key);
    app.dispatch(actions)
}

fn actions_for_key(app: &App, key: KeyEvent) -> Vec<Action> {
    match app.state.global.overlays.top() {
        Some(Overlay::Confirm(_)) => return overlay::actions_for_confirm_key(app, key),
        Some(Overlay::Help(_)) => return overlay::actions_for_help_key(app, key),
        Some(Overlay::TagPicker(_)) => return Vec::new(),
        None => {}
    }

    if app.command_dock_expanded() {
        if app.config.keymap.global.toggle_help.matches_any_chord(key) {
            return vec![Action::ToggleHelp];
        }
        return vec![Action::CommandDockHandle(key)];
    }

    if app.command_dock_binding().matches_any_chord(key) {
        return vec![Action::ToggleCommandDock];
    }

    if app.config.keymap.global.toggle_help.matches_any_chord(key) {
        return vec![Action::ToggleHelp];
    }

    if app.preview_focus_active() {
        return preview::actions_for_memo_preview_key(app, key);
    }

    if app.state.main.preview.presentation == PreviewPresentation::Docked
        && matches!(key.code, KeyCode::Esc)
    {
        return vec![Action::CloseMemoPreview];
    }

    vec![Action::ScreenKey(key)]
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::{App, AppState, Screen};
    use crate::config;
    use crate::model::TreeMeta;

    use super::*;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(api, config::AppConfig::default(), AppState::default())
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    fn setup_tag_picker(app: &mut App) {
        app.state.global.screen = Screen::Workspace;
        app.state.main.selected_tag = "a".to_string();
        app.state.main.tag_meta = Some(TreeMeta {
            label: "Root".to_string(),
            tag: String::new(),
            item_count: 2,
            children: vec![
                TreeMeta {
                    label: "A".to_string(),
                    tag: "a".to_string(),
                    item_count: 1,
                    children: vec![],
                },
                TreeMeta {
                    label: "B".to_string(),
                    tag: "b".to_string(),
                    item_count: 1,
                    children: vec![],
                },
            ],
        });
        crate::ui::adapter::tag_tree::rebuild_from_meta(
            &mut app.ui,
            app.state.main.tag_meta.as_ref(),
            Some("a".to_string()),
        );
        app.state.global.overlays.open_tag_picker();
    }

    #[test]
    fn tag_picker_ignores_up_down_arrows() {
        let mut app = app_for_test();
        setup_tag_picker(&mut app);

        handle_key(&mut app, key(KeyCode::Down)).unwrap();
        handle_key(&mut app, key(KeyCode::Up)).unwrap();

        assert_eq!(app.ui.main.tag_state.selected_id(), Some(&"a".to_string()));
    }

    #[test]
    fn esc_closes_tag_picker_and_restores_selected_highlight() {
        let mut app = app_for_test();
        setup_tag_picker(&mut app);
        assert!(app.ui.main.tag_state.select_id(&"b".to_string()));

        handle_key(&mut app, key(KeyCode::Esc)).unwrap();

        assert!(!app.state.global.overlays.has_tag_picker());
        assert_eq!(app.state.main.selected_tag, "a");
        assert_eq!(app.ui.main.tag_state.selected_id(), Some(&"a".to_string()));
        assert!(app.drain_commands().is_empty());
    }
}
