use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::Effect;
use crate::model::UserLogin;

use super::super::App;
use super::super::Screen;

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    let km = &app.config.keymap.screen.login;
    if km.quit.matches_any_chord(key) {
        app.state.global.should_quit = true;
    } else if km.focus_next.matches_any_chord(key) {
        app.state.login.focus = (app.state.login.focus + 1) % 2;
    } else if km.focus_prev.matches_any_chord(key) {
        app.state.login.focus = (app.state.login.focus + 2 - 1) % 2;
    } else if km.submit.matches_any_chord(key) {
        let info = UserLogin {
            username: app.state.login.username.trim().to_string(),
            password: app.state.login.password.clone(),
        };
        app.state.global.status = "登录中...".to_string();
        app.enqueue(Effect::Login(info));
    } else if km.clear_inputs.matches_any_chord(key) {
        app.state.login.username.clear();
        app.state.login.password.clear();
    } else if km.clear_session.matches_any_chord(key) {
        app.enqueue(Effect::ClearSession);
        app.api.set_refresh_token(None);
        app.state.login.username.clear();
        app.state.login.password.clear();
        app.state.global.status = "已清除本地登录信息".to_string();
    } else if km.go_register.matches_any_chord(key) {
        app.state.global.screen = Screen::Register;
        app.state.global.status = "注册新用户".to_string();
    } else {
        match key.code {
            KeyCode::Backspace => {
                if app.state.login.focus == 0 {
                    app.state.login.username.pop();
                } else {
                    app.state.login.password.pop();
                }
            }
            KeyCode::Char(ch) => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    return Ok(());
                }
                if app.state.login.focus == 0 {
                    app.state.login.username.push(ch);
                } else {
                    app.state.login.password.push(ch);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyEventKind, KeyEventState};
    use url::Url;

    use crate::api::ApiClient;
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

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    #[test]
    fn tab_and_backtab_cycle_focus() {
        let mut app = app_for_test();
        app.state.login.focus = 0;
        on_key(&mut app, key(KeyCode::Tab, KeyModifiers::empty())).unwrap();
        assert_eq!(app.state.login.focus, 1);
        on_key(&mut app, key(KeyCode::BackTab, KeyModifiers::empty())).unwrap();
        assert_eq!(app.state.login.focus, 0);
    }

    #[test]
    fn enter_enqueues_login_with_trimmed_username() {
        let mut app = app_for_test();
        app.state.login.username = " alice ".to_string();
        app.state.login.password = "pw".to_string();
        on_key(&mut app, key(KeyCode::Enter, KeyModifiers::empty())).unwrap();

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::Login(info) => {
                assert_eq!(info.username, "alice");
                assert_eq!(info.password, "pw");
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn ctrl_d_clears_local_session_and_inputs() {
        let mut app = app_for_test();
        app.api.set_refresh_token(Some("rt".to_string()));
        app.state.login.username = "u".to_string();
        app.state.login.password = "p".to_string();

        on_key(&mut app, key(KeyCode::Char('d'), KeyModifiers::CONTROL)).unwrap();

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::ClearSession => {}
            other => panic!("unexpected cmd: {:?}", other),
        }
        assert!(app.api.refresh_token().is_none());
        assert!(app.state.login.username.is_empty());
        assert!(app.state.login.password.is_empty());
        assert!(app.state.global.status.contains("已清除"));
    }

    #[test]
    fn ctrl_g_switches_to_register() {
        let mut app = app_for_test();
        on_key(&mut app, key(KeyCode::Char('g'), KeyModifiers::CONTROL)).unwrap();
        assert_eq!(app.state.global.screen, Screen::Register);
        assert!(app.state.global.status.contains("注册"));
    }
}
