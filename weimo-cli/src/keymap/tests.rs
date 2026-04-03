use std::str::FromStr;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

use super::{KeyBindings, KeyChord, KeyCombo};

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent {
        code,
        modifiers,
        kind: KeyEventKind::Press,
        state: KeyEventState::empty(),
    }
}

#[test]
fn key_chord_parses_simple_chars() {
    assert_eq!(
        KeyChord::from_str("g").unwrap(),
        KeyChord {
            code: KeyCode::Char('g'),
            modifiers: KeyModifiers::empty()
        }
    );
    assert_eq!(
        KeyChord::from_str("G").unwrap(),
        KeyChord {
            code: KeyCode::Char('G'),
            modifiers: KeyModifiers::empty()
        }
    );
}

#[test]
fn key_chord_parses_ctrl_letter_case_insensitive() {
    assert_eq!(
        KeyChord::from_str("Ctrl+G").unwrap(),
        KeyChord {
            code: KeyCode::Char('g'),
            modifiers: KeyModifiers::CONTROL
        }
    );
    assert_eq!(
        KeyChord::from_str("ctrl+g").unwrap(),
        KeyChord {
            code: KeyCode::Char('g'),
            modifiers: KeyModifiers::CONTROL
        }
    );
}

#[test]
fn key_combo_parses_sequence() {
    let combo = KeyCombo::from_str("g g").unwrap();
    assert!(matches!(combo, KeyCombo::Sequence(_)));
    assert_eq!(combo.to_string(), "g g");
}

#[test]
fn key_bindings_matches_any_chord() {
    let bindings: KeyBindings = "Ctrl+P".parse().unwrap();
    assert!(bindings.matches_any_chord(key(KeyCode::Char('p'), KeyModifiers::CONTROL)));
    assert!(!bindings.matches_any_chord(key(KeyCode::Char('p'), KeyModifiers::empty())));
}

#[test]
fn key_bindings_deserializes_os_table_and_picks_platform() {
    #[derive(serde::Deserialize)]
    struct Wrap {
        focus_command_dock: KeyBindings,
    }

    let w: Wrap = toml::from_str(
        r#"
focus_command_dock = { default = "Ctrl+P", macos = "Cmd+P" }
"#,
    )
    .unwrap();

    let got = w.focus_command_dock.display();
    if cfg!(target_os = "macos") {
        assert_eq!(got, "Super+P");
    } else {
        assert_eq!(got, "Ctrl+p");
    }
}
