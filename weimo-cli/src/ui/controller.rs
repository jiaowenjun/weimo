use crossterm::event::KeyEvent;

use crate::app::{Action, App, Overlay};

pub(crate) fn handle_key(app: &mut App, key: KeyEvent) -> anyhow::Result<()> {
    if app.config.keymap.global.quit.matches_any_chord(key) {
        return app.dispatch([Action::Quit]);
    }

    if matches!(app.state.global.overlays.top(), Some(Overlay::TagPicker(_))) {
        return handle_tag_picker_key(app, key);
    }

    let actions = actions_for_key(app, key);
    app.dispatch(actions)
}

fn actions_for_key(app: &App, key: KeyEvent) -> Vec<Action> {
    match app.state.global.overlays.top() {
        Some(Overlay::Confirm(_)) => return actions_for_confirm_key(app, key),
        Some(Overlay::Help(_)) => {
            if app.command_dock_binding().matches_any_chord(key) {
                return vec![Action::ToggleCommandDock];
            }
            if app.config.keymap.global.toggle_help.matches_any_chord(key) {
                return vec![Action::ToggleHelp];
            }
            let km = &app.config.keymap.overlay.help;
            if km.close.matches_any_chord(key) {
                return vec![Action::CloseHelp];
            }
            if km.scroll_up.matches_any_chord(key) {
                return vec![Action::HelpScrollBy(-1)];
            }
            if km.scroll_down.matches_any_chord(key) {
                return vec![Action::HelpScrollBy(1)];
            }
            if km.page_up.matches_any_chord(key) {
                return vec![Action::HelpScrollBy(-10)];
            }
            if km.page_down.matches_any_chord(key) {
                return vec![Action::HelpScrollBy(10)];
            }
            if km.scroll_top.matches_any_chord(key) {
                return vec![Action::HelpScrollTop];
            }
            if km.scroll_bottom.matches_any_chord(key) {
                return vec![Action::HelpScrollBottom];
            }
            return Vec::new();
        }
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
        return actions_for_memo_preview_key(app, key);
    }

    if app.state.main.preview.presentation == crate::app::PreviewPresentation::Docked
        && matches!(key.code, crossterm::event::KeyCode::Esc)
    {
        return vec![Action::CloseMemoPreview];
    }

    vec![Action::ScreenKey(key)]
}

fn handle_tag_picker_key(app: &mut App, key: KeyEvent) -> anyhow::Result<()> {
    if is_blocked_vertical_arrow(key) {
        return Ok(());
    }

    if app.command_dock_binding().matches_any_chord(key) {
        return app.dispatch([Action::ToggleCommandDock]);
    }
    if app.config.keymap.global.toggle_help.matches_any_chord(key) {
        return app.dispatch([Action::ToggleHelp]);
    }

    if matches!(key.code, crossterm::event::KeyCode::Esc)
        && !app.ui.main.tag_state.is_search_active()
    {
        return app.dispatch([Action::CloseTagPicker]);
    }

    let Some(ev) = app.ui.main.tag_state.handle_default_key(key) else {
        return Ok(());
    };
    if matches!(ev, crate::tui::ratatui_tree::TreeEvent::Activated { .. }) {
        app.dispatch([Action::ActivateSelectedTag])?;
    }
    Ok(())
}

fn is_blocked_vertical_arrow(key: KeyEvent) -> bool {
    key.kind == crossterm::event::KeyEventKind::Press
        && key.modifiers.is_empty()
        && matches!(
            key.code,
            crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Down
        )
}

fn actions_for_confirm_key(app: &App, key: KeyEvent) -> Vec<Action> {
    let km = &app.config.keymap.overlay.confirm;
    if km.yes.matches_any_chord(key) {
        return vec![Action::ConfirmYes];
    }
    if km.no.matches_any_chord(key) {
        return vec![Action::ConfirmNo];
    }
    Vec::new()
}

fn actions_for_memo_preview_key(app: &App, key: KeyEvent) -> Vec<Action> {
    if app.command_dock_binding().matches_any_chord(key) {
        return vec![Action::ToggleCommandDock];
    }
    if app.config.keymap.global.toggle_help.matches_any_chord(key) {
        return vec![Action::ToggleHelp];
    }
    let km = &app.config.keymap.overlay.memo_preview;
    if km.close.matches_any_chord(key) {
        return vec![Action::CloseMemoPreview];
    }
    if km.fullscreen.matches_any_chord(key) {
        return vec![Action::ToggleMemoPreviewFullscreen];
    }
    if km.new_memo.matches_any_chord(key) {
        return vec![Action::StartCreateMemo];
    }
    if km.edit_memo.matches_any_chord(key) {
        return vec![Action::StartEditMemo];
    }
    if km.delete_memo.matches_any_chord(key) {
        return vec![Action::PromptDeleteSelected];
    }
    if km.refresh.matches_any_chord(key) {
        return vec![Action::RefreshAll];
    }
    if km.logout.matches_any_chord(key) {
        return vec![Action::Logout];
    }
    if km.prev_memo.matches_any_chord(key) {
        return vec![Action::MemoPreviewPrevMemo];
    }
    if km.next_memo.matches_any_chord(key) {
        return vec![Action::MemoPreviewNextMemo];
    }
    if km.scroll_up.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(-1)];
    }
    if km.scroll_down.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(1)];
    }
    if km.page_up.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(-10)];
    }
    if km.page_down.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBy(10)];
    }
    if km.scroll_top.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollTop];
    }
    if km.scroll_bottom.matches_any_chord(key) {
        return vec![Action::MemoPreviewScrollBottom];
    }
    if km.jump_last_loaded.matches_any_chord(key) {
        return vec![Action::MemoPreviewJumpLastLoaded];
    }
    if let Some(ch) = km.jump_top.repeated_double_press_chord()
        && ch.matches(key)
    {
        use std::time::Instant;
        return vec![Action::MemoPreviewGPressed(Instant::now())];
    }
    Vec::new()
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
