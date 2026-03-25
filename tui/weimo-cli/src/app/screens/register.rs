use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::Effect;
use crate::model::UserCreate;

use super::super::App;
use super::super::Screen;

pub(crate) fn on_key(app: &mut App, key: KeyEvent) -> Result<()> {
    let km = &app.config.keymap.screen.register;
    if km.back_to_login.matches_any_chord(key) {
        app.state.global.screen = Screen::Login;
        app.state.global.status = "返回登录".to_string();
    } else if km.focus_next.matches_any_chord(key) {
        app.state.register.focus = (app.state.register.focus + 1) % 3;
    } else if km.focus_prev.matches_any_chord(key) {
        app.state.register.focus = (app.state.register.focus + 3 - 1) % 3;
    } else if km.submit.matches_any_chord(key) {
        let info = UserCreate {
            username: app.state.register.username.trim().to_string(),
            password: app.state.register.password.clone(),
            nickname: if app.state.register.nickname.trim().is_empty() {
                None
            } else {
                Some(app.state.register.nickname.trim().to_string())
            },
        };
        app.state.global.status = "注册中...".to_string();
        app.enqueue(Effect::Register(info));
    } else {
        match key.code {
            KeyCode::Backspace => match app.state.register.focus {
                0 => {
                    app.state.register.username.pop();
                }
                1 => {
                    app.state.register.password.pop();
                }
                _ => {
                    app.state.register.nickname.pop();
                }
            },
            KeyCode::Char(ch) => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    return Ok(());
                }
                match app.state.register.focus {
                    0 => app.state.register.username.push(ch),
                    1 => app.state.register.password.push(ch),
                    _ => app.state.register.nickname.push(ch),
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
    fn esc_returns_to_login() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Register;
        on_key(&mut app, key(KeyCode::Esc, KeyModifiers::empty())).unwrap();
        assert_eq!(app.state.global.screen, Screen::Login);
        assert!(app.state.global.status.contains("返回"));
    }

    #[test]
    fn enter_enqueues_register_and_omits_empty_nickname() {
        let mut app = app_for_test();
        app.state.register.username = " bob ".to_string();
        app.state.register.password = "pw".to_string();
        app.state.register.nickname = "   ".to_string();

        on_key(&mut app, key(KeyCode::Enter, KeyModifiers::empty())).unwrap();

        let effect = app.effects.pop_front().unwrap();
        match effect {
            Effect::Register(info) => {
                assert_eq!(info.username, "bob");
                assert_eq!(info.password, "pw");
                assert!(info.nickname.is_none());
            }
            other => panic!("unexpected cmd: {:?}", other),
        }
    }

    #[test]
    fn tab_cycles_focus_across_three_fields() {
        let mut app = app_for_test();
        app.state.register.focus = 0;
        on_key(&mut app, key(KeyCode::Tab, KeyModifiers::empty())).unwrap();
        assert_eq!(app.state.register.focus, 1);
        on_key(&mut app, key(KeyCode::Tab, KeyModifiers::empty())).unwrap();
        assert_eq!(app.state.register.focus, 2);
        on_key(&mut app, key(KeyCode::Tab, KeyModifiers::empty())).unwrap();
        assert_eq!(app.state.register.focus, 0);

        on_key(&mut app, key(KeyCode::BackTab, KeyModifiers::empty())).unwrap();
        assert_eq!(app.state.register.focus, 2);
    }
}
