use crossterm::event::KeyEvent;
use serial_test::serial;
use tempfile::tempdir;

use super::*;

fn set_env(key: &str, value: Option<&str>) -> Option<String> {
    let prev = std::env::var(key).ok();
    match value {
        Some(v) => unsafe { std::env::set_var(key, v) },
        None => unsafe { std::env::remove_var(key) },
    }
    prev
}

fn restore_env(key: &str, prev: Option<String>) {
    match prev {
        Some(v) => unsafe { std::env::set_var(key, v) },
        None => unsafe { std::env::remove_var(key) },
    }
}

#[test]
#[serial]
fn config_file_prefers_xdg_config_home() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let got = super::paths::config_file().unwrap();

    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);

    assert_eq!(got, xdg.path().join(APP_DIR_NAME).join("config.toml"));
}

#[test]
#[serial]
fn load_or_init_creates_default_config_when_missing() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
    assert!(!path.exists());

    let cfg = load_or_init_config().unwrap();

    assert!(path.exists());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), DEFAULT_CONFIG_TOML);
    assert_eq!(cfg.ui.main.sidebar_width, 30);
    assert_eq!(cfg.ui.overlay.tag_picker.percent_x, 62);
    assert_eq!(cfg.ui.command_dock.compact_max_width, 79);
    assert_eq!(cfg.ui.memo_preview.centered.max_height, 30);
    assert_eq!(cfg.ui.markdown_preview.padding, 2);

    let text = std::fs::read_to_string(&path).unwrap();
    let v: toml::Value = toml::from_str(&text).unwrap();
    assert_eq!(
        v["ui"]["overlay"]["tag_picker"]["percent_x"].as_integer(),
        Some(62)
    );
    assert_eq!(
        v["ui"]["overlay"]["tag_picker"]["percent_y"].as_integer(),
        Some(78)
    );
    assert_eq!(
        v["keymap"]["screen"]["main"]["select_tag"]["default"].as_str(),
        Some("t")
    );
    assert_eq!(
        v["keymap"]["screen"]["main"]["toggle_sidebar"]["default"].as_str(),
        Some("p")
    );
    assert_eq!(
        v["keymap"]["overlay"]["confirm"]["yes"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["Enter"]
    );
    assert_eq!(
        v["keymap"]["overlay"]["confirm"]["no"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["Esc"]
    );
    assert_eq!(
        v["keymap"]["overlay"]["help"]["scroll_up"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["k"]
    );
    assert_eq!(
        v["keymap"]["overlay"]["help"]["scroll_top"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["g"]
    );
    assert_eq!(
        v["keymap"]["main"]["memos"]["up"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["k"]
    );
    assert_eq!(
        v["keymap"]["main"]["memos"]["jump_top"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["g g"]
    );
    assert_eq!(
        v["keymap"]["main"]["memos"]["open_preview"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str)
            .collect::<Vec<_>>(),
        vec!["Space"]
    );
    assert_eq!(
        v["ui"]["memo_preview"]["centered"]["max_width_ratio"]["num"].as_integer(),
        Some(2)
    );
    assert_eq!(
        v["ui"]["memo_preview"]["centered"]["max_width_ratio"]["den"].as_integer(),
        Some(3)
    );
    assert_eq!(
        v["ui"]["memo_preview"]["centered"]["max_height_ratio"]["num"].as_integer(),
        Some(2)
    );
    assert_eq!(
        v["ui"]["memo_preview"]["centered"]["max_height_ratio"]["den"].as_integer(),
        Some(3)
    );
    let cfg2: AppConfig = toml::from_str(&text).unwrap();
    assert_eq!(cfg2.ui.main.sidebar_width, 30);

    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);
}

#[test]
#[serial]
fn default_keymap_prefers_vi_navigation_bindings() {
    let cfg = AppConfig::default();

    assert!(
        cfg.keymap
            .overlay
            .confirm
            .yes
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Enter,
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .overlay
            .confirm
            .yes
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char('y'),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        cfg.keymap
            .overlay
            .confirm
            .no
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Esc,
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .overlay
            .confirm
            .no
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char('n'),
                crossterm::event::KeyModifiers::NONE,
            ))
    );

    assert!(
        cfg.keymap
            .overlay
            .help
            .scroll_up
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char('k'),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .overlay
            .help
            .scroll_up
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Up,
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        cfg.keymap
            .overlay
            .help
            .scroll_top
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char('g'),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .overlay
            .help
            .scroll_top
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Home,
                crossterm::event::KeyModifiers::NONE,
            ))
    );

    assert!(
        cfg.keymap
            .overlay
            .memo_preview
            .scroll_down
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char('j'),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .overlay
            .memo_preview
            .scroll_down
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Down,
                crossterm::event::KeyModifiers::NONE,
            ))
    );

    assert!(
        cfg.keymap
            .overlay
            .palette
            .down
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char('j'),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .overlay
            .palette
            .down
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Down,
                crossterm::event::KeyModifiers::NONE,
            ))
    );

    assert!(cfg.keymap.main.memos.down.matches_any_chord(KeyEvent::new(
        crossterm::event::KeyCode::Char('j'),
        crossterm::event::KeyModifiers::NONE,
    )));
    assert!(!cfg.keymap.main.memos.down.matches_any_chord(KeyEvent::new(
        crossterm::event::KeyCode::Down,
        crossterm::event::KeyModifiers::NONE,
    )));
    assert!(
        cfg.keymap
            .main
            .memos
            .jump_bottom
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char('G'),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .main
            .memos
            .jump_bottom
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::End,
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        cfg.keymap
            .main
            .memos
            .open_preview
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char(' '),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .main
            .memos
            .open_preview
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Enter,
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert_eq!(cfg.keymap.main.memos.jump_top.display(), "g g");
}

#[test]
#[serial]
fn load_or_init_merges_defaults_with_partial_file() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        r#"
[ui.main]
sidebar_width = 40
"#,
    )
    .unwrap();

    let cfg = load_or_init_config().unwrap();
    assert_eq!(cfg.ui.main.sidebar_width, 40);
    assert_eq!(cfg.ui.login.form_height, 9);

    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);
}

#[test]
#[serial]
fn load_or_init_migrates_legacy_open_preview_binding() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        format!(
            "# legacy config\n[keymap.main.memos]\n{legacy}\n",
            legacy = LEGACY_MEMO_OPEN_PREVIEW_BINDING
        ),
    )
    .unwrap();

    let cfg = load_or_init_config().unwrap();

    assert!(
        cfg.keymap
            .main
            .memos
            .open_preview
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char(' '),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .main
            .memos
            .open_preview
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Enter,
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(MEMO_OPEN_PREVIEW_BINDING));
    assert!(!text.contains(LEGACY_MEMO_OPEN_PREVIEW_BINDING));

    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);
}

#[test]
#[serial]
fn load_or_init_preserves_custom_open_preview_binding() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let path = xdg.path().join(APP_DIR_NAME).join("config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let custom = r#"[keymap.main.memos]
open_preview = { default = ["Enter"] }
"#;
    std::fs::write(&path, custom).unwrap();

    let cfg = load_or_init_config().unwrap();

    assert!(
        cfg.keymap
            .main
            .memos
            .open_preview
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Enter,
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert!(
        !cfg.keymap
            .main
            .memos
            .open_preview
            .matches_any_chord(KeyEvent::new(
                crossterm::event::KeyCode::Char(' '),
                crossterm::event::KeyModifiers::NONE,
            ))
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), custom);

    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);
}

#[test]
#[serial]
fn resolved_base_url_env_overrides_config_file_value() {
    let prev = set_env("WEIMO_API_BASE_URL", Some("http://env.example.com"));
    let cfg = AppConfig {
        api: ApiConfig {
            base_url: Some("http://file.example.com".to_string()),
        },
        ui: UiConfig::default(),
        keymap: KeymapConfig::default(),
    };
    let got = resolved_base_url(&cfg).unwrap().to_string();
    restore_env("WEIMO_API_BASE_URL", prev);
    assert_eq!(got, "http://env.example.com/");
}

#[test]
#[serial]
fn base_url_uses_default_when_env_missing() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let prev = set_env("WEIMO_API_BASE_URL", None);
    let cfg = load_or_init_config().unwrap();
    let got = resolved_base_url(&cfg).unwrap().to_string();
    restore_env("WEIMO_API_BASE_URL", prev);
    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);
    assert_eq!(got, "http://localhost:8000/");
    assert_eq!(
        std::fs::read_to_string(xdg.path().join(APP_DIR_NAME).join("config.toml")).unwrap(),
        DEFAULT_CONFIG_TOML
    );
}

#[test]
#[serial]
fn base_url_normalizes_trailing_slash() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let prev = set_env("WEIMO_API_BASE_URL", Some("http://example.com"));
    let cfg = load_or_init_config().unwrap();
    let got = resolved_base_url(&cfg).unwrap().to_string();
    restore_env("WEIMO_API_BASE_URL", prev);
    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);
    assert_eq!(got, "http://example.com/");
}

#[test]
#[serial]
fn base_url_rejects_invalid_url() {
    let xdg = tempdir().unwrap();
    let prev_xdg = set_env("XDG_CONFIG_HOME", Some(xdg.path().to_str().unwrap()));
    let prev_home = set_env("HOME", Some("/nope"));

    let prev = set_env("WEIMO_API_BASE_URL", Some("http://[::1"));
    let cfg = load_or_init_config().unwrap();
    let err = resolved_base_url(&cfg).unwrap_err().to_string();
    restore_env("WEIMO_API_BASE_URL", prev);
    restore_env("XDG_CONFIG_HOME", prev_xdg);
    restore_env("HOME", prev_home);
    assert!(err.contains("WEIMO_API_BASE_URL 不是合法 URL"));
}
