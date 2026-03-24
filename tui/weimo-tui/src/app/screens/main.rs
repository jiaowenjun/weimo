use anyhow::Result;
use crossterm::event::KeyEvent;

use super::super::{App, Focus};

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    if app.state.main.focus == Focus::Memos {
        let keep = app
            .config
            .keymap
            .main
            .memos
            .jump_top
            .repeated_double_press_chord()
            .map(|ch| ch.matches(key))
            .unwrap_or(false);
        if !keep {
            app.state.main.pending_g_at = None;
        }
    }
    let km = &app.config.keymap.screen.main;
    if km.quit.matches_any_chord(key) {
        app.state.global.should_quit = true;
    } else if km.toggle_sidebar.matches_any_chord(key) {
        app.dispatch([crate::app::Action::ToggleSidebar])?;
    } else if km.select_tag.matches_any_chord(key) {
        app.dispatch([crate::app::Action::SelectTag])?;
    } else if km.focus_tags.matches_any_chord(key) {
        if app.state.main.sidebar_visible {
            app.state.main.focus = Focus::Tags;
        }
    } else if km.focus_memos.matches_any_chord(key) {
        app.state.main.focus = Focus::Memos;
    } else if km.toggle_focus.matches_any_chord(key) || km.toggle_focus_back.matches_any_chord(key)
    {
        if app.state.main.sidebar_visible {
            app.state.main.focus = match app.state.main.focus {
                Focus::Tags => Focus::Memos,
                Focus::Memos => Focus::Tags,
            };
        }
    } else if km.refresh.matches_any_chord(key) {
        app.refresh_all()?;
    } else if km.new_memo.matches_any_chord(key) {
        app.start_create_memo();
    } else if km.edit_memo.matches_any_chord(key) {
        if app.state.main.memo.is_none() {
            let _ = app.open_selected_memo();
        }
        app.start_edit_memo();
    } else if km.delete_memo.matches_any_chord(key) {
        app.prompt_delete_selected();
    } else if km.logout.matches_any_chord(key) {
        app.logout();
    } else {
        match app.state.main.focus {
            Focus::Tags => app.on_key_tags(key)?,
            Focus::Memos => app.on_key_memos(key)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEventKind, KeyEventState, KeyModifiers};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::Effect;
    use crate::config;

    use super::*;

    fn app_for_test() -> App {
        let api = ApiClient::new(Url::parse("http://localhost:8000/").unwrap()).unwrap();
        App::new_for_test(
            api,
            config::AppConfig::default(),
            crate::app::AppState::default(),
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

    #[test]
    fn tab_cycles_focus_forward_and_backward() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::Tags;

        on_key(&mut app, key(KeyCode::Tab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::Memos);
        on_key(&mut app, key(KeyCode::Tab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::Tags);

        on_key(&mut app, key(KeyCode::BackTab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::Memos);
    }

    #[test]
    fn r_enqueues_refresh_all() {
        let mut app = app_for_test();
        on_key(&mut app, key(KeyCode::Char('r'))).unwrap();
        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::RefreshAll => {}
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn l_logs_out_to_login_screen() {
        let mut app = app_for_test();
        app.state.global.screen = crate::app::Screen::Main;
        on_key(&mut app, key(KeyCode::Char('L'))).unwrap();
        assert_eq!(app.state.global.screen, crate::app::Screen::Login);
        assert!(app.state.global.status.contains("退出"));
    }

    #[test]
    fn ctrl_t_toggles_sidebar_visibility() {
        let mut app = app_for_test();

        on_key(
            &mut app,
            KeyEvent {
                code: KeyCode::Char('t'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                state: KeyEventState::empty(),
            },
        )
        .unwrap();
        assert!(!app.state.main.sidebar_visible);

        on_key(
            &mut app,
            KeyEvent {
                code: KeyCode::Char('t'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                state: KeyEventState::empty(),
            },
        )
        .unwrap();
        assert!(app.state.main.sidebar_visible);
        assert_eq!(app.state.main.focus, Focus::Tags);
    }

    #[test]
    fn hidden_sidebar_ignores_focus_tags_and_tab_toggle() {
        let mut app = app_for_test();
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::Memos;

        on_key(&mut app, key(KeyCode::Char('t'))).unwrap();
        assert_eq!(app.state.main.focus, Focus::Memos);

        on_key(&mut app, key(KeyCode::Tab)).unwrap();
        assert_eq!(app.state.main.focus, Focus::Memos);
    }

    #[test]
    fn ctrl_g_focuses_tags_when_sidebar_is_visible() {
        let mut app = app_for_test();
        app.state.main.focus = Focus::Memos;

        on_key(
            &mut app,
            KeyEvent {
                code: KeyCode::Char('g'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                state: KeyEventState::empty(),
            },
        )
        .unwrap();

        assert_eq!(app.state.main.focus, Focus::Tags);
        assert!(!app.state.global.overlays.has_tag_picker());
    }

    #[test]
    fn ctrl_g_opens_tag_picker_when_sidebar_is_hidden() {
        let mut app = app_for_test();
        app.state.main.sidebar_visible = false;
        app.state.main.focus = Focus::Memos;

        on_key(
            &mut app,
            KeyEvent {
                code: KeyCode::Char('g'),
                modifiers: KeyModifiers::CONTROL,
                kind: KeyEventKind::Press,
                state: KeyEventState::empty(),
            },
        )
        .unwrap();

        assert_eq!(app.state.main.focus, Focus::Memos);
        assert!(app.state.global.overlays.has_tag_picker());
    }
}
