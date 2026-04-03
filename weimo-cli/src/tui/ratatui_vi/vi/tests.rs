use super::*;
use crate::tui::ratatui_vi::register::RegisterKind;
use serial_test::serial;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvVarGuard {
    key: &'static str,
    old: Option<OsString>,
}

impl EnvVarGuard {
    fn set(key: &'static str, value: impl AsRef<std::ffi::OsStr>) -> Self {
        let old = std::env::var_os(key);
        unsafe {
            std::env::set_var(key, value);
        }
        Self { key, old }
    }
}

impl Drop for EnvVarGuard {
    fn drop(&mut self) {
        unsafe {
            match &self.old {
                Some(v) => std::env::set_var(self.key, v),
                None => std::env::remove_var(self.key),
            }
        }
    }
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), nanos))
}

fn key(code: ViKeyCode) -> ViKey {
    ViKey::plain(code)
}

fn ctrl(code: ViKeyCode) -> ViKey {
    ViKey {
        code,
        modifiers: Modifiers {
            ctrl: true,
            alt: false,
            meta: false,
        },
    }
}

fn meta(code: ViKeyCode) -> ViKey {
    ViKey {
        code,
        modifiers: Modifiers {
            ctrl: false,
            alt: false,
            meta: true,
        },
    }
}

fn save_shortcut(code: ViKeyCode) -> ViKey {
    if cfg!(target_os = "macos") {
        meta(code)
    } else {
        ctrl(code)
    }
}

fn run_cmdline(vim: &mut ViEditor, cmd: &str) -> Vec<ViEffect> {
    vim.handle_key(key(ViKeyCode::Char(':')));
    for c in cmd.chars() {
        vim.handle_key(key(ViKeyCode::Char(c)));
    }
    vim.handle_key(key(ViKeyCode::Enter))
}

#[test]
fn dd_deletes_line_and_creates_undo_checkpoint() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    assert_eq!(vim.buffer.text(), "a\nc");
    assert!(vim.dirty());

    vim.handle_key(key(ViKeyCode::Char('u')));
    assert_eq!(vim.buffer.text(), "a\nb\nc");
}

#[test]
fn replace_text_creates_undo_checkpoint_and_preserves_cursor() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(1, 0);

    vim.replace_text("a\nB\nc");
    assert_eq!(vim.buffer.text(), "a\nB\nc");
    assert!(vim.dirty());
    assert_eq!(vim.buffer.cursor(), (1, 0));

    vim.handle_key(key(ViKeyCode::Char('u')));
    assert_eq!(vim.buffer.text(), "a\nb\nc");
}

#[test]
fn count_dd_deletes_multiple_lines_and_creates_single_undo_checkpoint() {
    let mut vim = ViEditor::from_text("a\nb\nc\nd");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    assert_eq!(vim.buffer.text(), "a");

    vim.handle_key(key(ViKeyCode::Char('u')));
    assert_eq!(vim.buffer.text(), "a\nb\nc\nd");
}

#[test]
fn count_hjkl_moves_cursor() {
    let mut vim = ViEditor::from_text("abcd");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('l')));
    assert_eq!(vim.buffer.cursor(), (0, 3));

    vim.handle_key(key(ViKeyCode::Char('2')));
    vim.handle_key(key(ViKeyCode::Char('h')));
    assert_eq!(vim.buffer.cursor(), (0, 1));
}

#[test]
fn dl_and_dh_delete_single_character() {
    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('l')));
    assert_eq!(vim.buffer.text(), "bc");

    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 1);
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('h')));
    assert_eq!(vim.buffer.text(), "bc");
}

#[test]
fn d2j_deletes_linewise() {
    let mut vim = ViEditor::from_text("a\nb\nc\nd");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('2')));
    vim.handle_key(key(ViKeyCode::Char('j')));
    assert_eq!(vim.buffer.text(), "a");
}

#[test]
fn count_x_deletes_multiple_characters() {
    let mut vim = ViEditor::from_text("abcdef");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.buffer.text(), "def");
}

#[test]
fn count_x_uppercase_deletes_before_cursor() {
    let mut vim = ViEditor::from_text("abcd");
    vim.buffer_mut().set_cursor(0, 2);
    vim.handle_key(key(ViKeyCode::Char('X')));
    assert_eq!(vim.buffer.text(), "acd");
}

#[test]
fn s_deletes_and_enters_insert_mode() {
    let mut vim = ViEditor::from_text("abcd");
    vim.buffer_mut().set_cursor(0, 1);
    vim.handle_key(key(ViKeyCode::Char('s')));
    assert_eq!(vim.mode(), ViMode::Insert);
    vim.handle_key(key(ViKeyCode::Char('X')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.buffer.text(), "aXcd");
}

#[test]
fn count_s_deletes_multiple_and_enters_insert_mode() {
    let mut vim = ViEditor::from_text("abcdef");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('s')));
    vim.handle_key(key(ViKeyCode::Char('X')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.buffer.text(), "Xdef");
}

#[test]
fn count_r_replaces_multiple_characters() {
    let mut vim = ViEditor::from_text("abcdef");
    vim.buffer_mut().set_cursor(0, 1);
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('r')));
    vim.handle_key(key(ViKeyCode::Char('_')));
    assert_eq!(vim.buffer.text(), "a___ef");
}

#[test]
fn ctrl_r_redoes_in_normal_mode() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('u')));
    vim.handle_key(ctrl(ViKeyCode::Char('r')));
    assert_eq!(vim.buffer.text(), "a\nc");
}

#[test]
fn ctrl_f_formats_when_hook_set() {
    let mut vim = ViEditor::from_text("a\nb\nc").with_format_hook(|text| text.replace('b', "B"));
    let effects = vim.handle_key(ctrl(ViKeyCode::Char('f')));
    assert_eq!(effects, vec![ViEffect::Status(String::from("已格式化"))]);
    assert_eq!(vim.buffer.text(), "a\nB\nc");

    vim.handle_key(key(ViKeyCode::Char('u')));
    assert_eq!(vim.buffer.text(), "a\nb\nc");
}

#[test]
fn ctrl_f_without_hook_returns_status() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    let effects = vim.handle_key(ctrl(ViKeyCode::Char('f')));
    assert_eq!(
        effects,
        vec![ViEffect::Status(String::from("未配置格式化"))]
    );
    assert_eq!(vim.buffer.text(), "a\nb\nc");
}

#[test]
fn ctrl_f_in_insert_mode_does_not_format() {
    let mut vim = ViEditor::from_text("b").with_format_hook(|text| text.replace('b', "B"));
    vim.handle_key(key(ViKeyCode::Char('i')));

    let effects = vim.handle_key(ctrl(ViKeyCode::Char('f')));
    assert_eq!(effects, Vec::new());
    assert_eq!(vim.buffer.text(), "b");
}

#[test]
fn config_default_toml_roundtrip() {
    let cfg = crate::tui::ratatui_vi::config::test_config::Config::default();
    let s = cfg.to_toml_pretty().unwrap();
    let cfg2: crate::tui::ratatui_vi::config::test_config::Config = toml::from_str(&s).unwrap();
    assert_eq!(cfg2, cfg);
}

#[test]
fn keychord_meta_roundtrip() {
    let chord = crate::tui::ratatui_vi::config::KeyChord::meta_char('s');
    let s: String = chord.into();
    assert_eq!(s, "<D-s>");

    let chord2 = crate::tui::ratatui_vi::config::KeyChord::try_from(s).unwrap();
    assert_eq!(chord2, chord);
}

#[test]
fn config_deserialize_platform_shortcuts() {
    let s = r#"
[editor.shortcuts]
save = { default = "<C-s>", macos = "<D-s>" }
format = { default = "<C-f>", macos = "<D-f>" }
"#;
    let cfg: crate::tui::ratatui_vi::config::test_config::Config = toml::from_str(s).unwrap();
    assert_eq!(
        cfg.editor.shortcuts.save.default,
        crate::tui::ratatui_vi::config::KeyChord::ctrl_char('s')
    );
    assert_eq!(
        cfg.editor.shortcuts.save.macos,
        Some(crate::tui::ratatui_vi::config::KeyChord::meta_char('s'))
    );
}

#[test]
#[serial]
fn default_config_is_created_in_xdg_config_home_when_missing() {
    let _guard = ENV_LOCK.lock().unwrap();
    let dir = unique_temp_dir("ratatui_vi_cfg_create");
    fs::create_dir_all(&dir).unwrap();
    let _xdg = EnvVarGuard::set("XDG_CONFIG_HOME", dir.as_os_str());

    let path = crate::tui::ratatui_vi::config::test_config::Config::ensure_default_file().unwrap();
    assert!(path.exists());

    let content = fs::read_to_string(&path).unwrap();
    let expected = include_str!("../config.toml");
    assert_eq!(content, expected);

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[serial]
fn default_config_is_not_overwritten_if_present() {
    let _guard = ENV_LOCK.lock().unwrap();
    let dir = unique_temp_dir("ratatui_vi_cfg_no_overwrite");
    fs::create_dir_all(&dir).unwrap();
    let _xdg = EnvVarGuard::set("XDG_CONFIG_HOME", dir.as_os_str());

    let path = crate::tui::ratatui_vi::config::test_config::Config::default_path().unwrap();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&path, "broken = true\n").unwrap();

    crate::tui::ratatui_vi::config::test_config::Config::ensure_default_file().unwrap();
    let content = fs::read_to_string(&path).unwrap();
    assert_eq!(content, "broken = true\n");

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[serial]
fn load_default_returns_invalid_data_for_bad_toml_and_does_not_overwrite() {
    let _guard = ENV_LOCK.lock().unwrap();
    let dir = unique_temp_dir("ratatui_vi_cfg_bad_toml");
    fs::create_dir_all(&dir).unwrap();
    let _xdg = EnvVarGuard::set("XDG_CONFIG_HOME", dir.as_os_str());

    let path = crate::tui::ratatui_vi::config::test_config::Config::default_path().unwrap();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&path, "not a toml").unwrap();

    let err = crate::tui::ratatui_vi::config::test_config::Config::load_default().unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    let content = fs::read_to_string(&path).unwrap();
    assert_eq!(content, "not a toml");

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn custom_format_shortcut_works() {
    let mut vim = ViEditor::from_text("a\nb\nc").with_format_hook(|text| text.replace('b', "B"));
    let mut editor_cfg = crate::tui::ratatui_vi::config::EditorConfig::default();
    editor_cfg.shortcuts.format = crate::tui::ratatui_vi::config::KeyChordByPlatform {
        default: crate::tui::ratatui_vi::config::KeyChord::ctrl_char('g'),
        macos: None,
        windows: None,
        linux: None,
    };
    vim.set_editor_config(editor_cfg);

    let effects = vim.handle_key(ctrl(ViKeyCode::Char('f')));
    assert_eq!(effects, Vec::new());
    assert_eq!(vim.buffer.text(), "a\nb\nc");

    let effects = vim.handle_key(ctrl(ViKeyCode::Char('g')));
    assert_eq!(effects, vec![ViEffect::Status(String::from("已格式化"))]);
    assert_eq!(vim.buffer.text(), "a\nB\nc");
}

#[test]
fn cmdline_q_when_dirty_requests_confirm_discard() {
    let mut vim = ViEditor::from_text("hello");
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    vim.handle_key(key(ViKeyCode::Esc));

    let effects = run_cmdline(&mut vim, "q");
    assert_eq!(effects, vec![ViEffect::OpenConfirmDiscard]);
}

#[test]
fn ex_substitute_global_and_undo() {
    let mut vim = ViEditor::from_text("re re\nxx re");
    let effects = run_cmdline(&mut vim, "%s/re/RE/g");
    assert_eq!(vim.buffer.text(), "RE RE\nxx RE");
    assert_eq!(effects, vec![ViEffect::Status("替换 3 处".to_string())]);

    vim.handle_key(key(ViKeyCode::Char('u')));
    assert_eq!(vim.buffer.text(), "re re\nxx re");
}

#[test]
fn ex_substitute_once_per_line_without_g() {
    let mut vim = ViEditor::from_text("re re\nre re");
    let effects = run_cmdline(&mut vim, "%s/re/RE/");
    assert_eq!(vim.buffer.text(), "RE re\nRE re");
    assert_eq!(effects, vec![ViEffect::Status("替换 2 处".to_string())]);
}

#[test]
fn ex_substitute_accepts_missing_final_delimiter() {
    let mut vim = ViEditor::from_text("re re\nre re");
    let effects = run_cmdline(&mut vim, "%s/re/RE");
    assert_eq!(vim.buffer.text(), "RE re\nRE re");
    assert_eq!(effects, vec![ViEffect::Status("替换 2 处".to_string())]);
}

#[test]
fn ex_substitute_with_hash_delimiter() {
    let mut vim = ViEditor::from_text("re re");
    let effects = run_cmdline(&mut vim, "%s#re#RE#g");
    assert_eq!(vim.buffer.text(), "RE RE");
    assert_eq!(effects, vec![ViEffect::Status("替换 2 处".to_string())]);
}

#[test]
fn ex_substitute_uses_last_search_pattern() {
    let mut vim = ViEditor::from_text("re re\nre");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('/')));
    vim.handle_key(key(ViKeyCode::Char('r')));
    vim.handle_key(key(ViKeyCode::Char('e')));
    vim.handle_key(key(ViKeyCode::Enter));

    let effects = run_cmdline(&mut vim, "s//RE/g");
    assert_eq!(vim.buffer.text(), "RE RE\nre");
    assert_eq!(effects, vec![ViEffect::Status("替换 2 处".to_string())]);
}

#[test]
fn ex_substitute_no_match_does_not_create_undo_checkpoint() {
    let mut vim = ViEditor::from_text("abc\nabc");
    let undo_before = vim.session.undo_stack.len();
    let effects = run_cmdline(&mut vim, "%s/re/RE/g");
    assert_eq!(vim.buffer.text(), "abc\nabc");
    assert_eq!(effects, vec![ViEffect::Status("未找到匹配".to_string())]);
    assert_eq!(vim.session.undo_stack.len(), undo_before);
}

#[test]
fn ex_substitute_same_replacement_does_not_create_undo_checkpoint() {
    let mut vim = ViEditor::from_text("re re");
    let undo_before = vim.session.undo_stack.len();
    let effects = run_cmdline(&mut vim, "%s/re/re/g");
    assert_eq!(vim.buffer.text(), "re re");
    assert_eq!(effects, vec![ViEffect::Status("替换 2 处".to_string())]);
    assert_eq!(vim.session.undo_stack.len(), undo_before);
}

#[test]
fn ctrl_s_requests_save_from_any_mode() {
    let mut vim = ViEditor::from_text("hello");
    vim.handle_key(key(ViKeyCode::Char('i')));
    let effects = vim.handle_key(save_shortcut(ViKeyCode::Char('s')));
    assert_eq!(effects, vec![ViEffect::RequestSave { exit_after: false }]);
}

#[test]
fn insert_mode_only_pushes_undo_on_esc_if_changed() {
    let mut vim = ViEditor::from_text("hello");
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.session.undo_stack.len(), 0);

    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Char('!')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.session.undo_stack.len(), 1);

    vim.handle_key(key(ViKeyCode::Char('u')));
    assert_eq!(vim.buffer.text(), "hello");
}

#[test]
fn esc_from_insert_moves_cursor_left_in_line() {
    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 1);
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Char('X')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.buffer().text(), "aXbc");
    assert_eq!(vim.buffer().cursor_pos_bytes(), (0, 1));
}

#[test]
fn esc_from_insert_respects_unicode_char_boundaries() {
    let mut vim = ViEditor::from_text("");
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Char('你')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.buffer().text(), "你");
    assert_eq!(vim.buffer().cursor_pos_bytes(), (0, 0));
}

#[test]
fn esc_from_insert_does_not_cross_lines() {
    let mut vim = ViEditor::from_text("a\nb");
    vim.buffer_mut().set_cursor(1, 0);
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.buffer().cursor_pos_bytes(), (1, 0));
}

#[test]
fn dg_deletes_to_last_line_linewise() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('G')));
    assert_eq!(vim.buffer.text(), "a");
}

#[test]
fn dgg_deletes_to_first_line_linewise() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('g')));
    vim.handle_key(key(ViKeyCode::Char('g')));
    assert_eq!(vim.buffer.text(), "c");
}

#[test]
fn d2w_deletes_two_words() {
    let mut vim = ViEditor::from_text("aa bb cc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('2')));
    vim.handle_key(key(ViKeyCode::Char('w')));
    assert_eq!(vim.buffer.text(), "cc");
}

#[test]
fn dfx_deletes_through_found_char() {
    let mut vim = ViEditor::from_text("abcxdef");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('f')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.buffer.text(), "def");
}

#[test]
fn dtx_deletes_until_before_found_char() {
    let mut vim = ViEditor::from_text("abcxdef");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('t')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.buffer.text(), "xdef");
}

#[test]
fn yg_yanks_multiple_lines_and_p_pastes_them() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('y')));
    vim.handle_key(key(ViKeyCode::Char('G')));
    vim.handle_key(key(ViKeyCode::Char('g')));
    vim.handle_key(key(ViKeyCode::Char('g')));
    vim.handle_key(key(ViKeyCode::Char('p')));
    assert_eq!(vim.buffer.text(), "a\nb\nc\nb\nc");
}

#[test]
fn count_gg_moves_to_target_line() {
    let mut vim = ViEditor::from_text("a\nb\nc\nd");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('g')));
    vim.handle_key(key(ViKeyCode::Char('g')));
    assert_eq!(vim.buffer.cursor(), (2, 0));
}

#[test]
fn v_enters_visual_line_and_esc_exits() {
    let mut vim = ViEditor::from_text("a\nb");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('V')));
    assert_eq!(vim.mode(), ViMode::VisualLine);
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.mode(), ViMode::Normal);
}

#[test]
fn vj_d_deletes_visual_line_selection() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('V')));
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.buffer.text(), "c");
}

#[test]
fn vj_x_deletes_visual_line_selection() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('V')));
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.buffer.text(), "c");
}

#[test]
fn vj_y_yanks_linewise_to_register() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('V')));
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('y')));
    assert_eq!(vim.mode(), ViMode::Normal);
    let (text, kind) = vim.session.registers.read_active().unwrap();
    assert_eq!(kind, RegisterKind::Linewise);
    assert_eq!(text, "a\nb");
}

#[test]
fn vj_c_changes_linewise_and_enters_insert() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('V')));
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('c')));
    assert_eq!(vim.mode(), ViMode::Insert);
    assert_eq!(vim.buffer.text(), "c");
}

#[test]
fn v_enters_visual_char_and_v_exits() {
    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('v')));
    assert_eq!(vim.mode(), ViMode::VisualChar);
    vim.handle_key(key(ViKeyCode::Char('v')));
    assert_eq!(vim.mode(), ViMode::Normal);
}

#[test]
fn vl_d_deletes_visual_char_selection() {
    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('v')));
    vim.handle_key(key(ViKeyCode::Char('l')));
    vim.handle_key(key(ViKeyCode::Char('d')));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.buffer.text(), "c");
}

#[test]
fn vl_x_deletes_visual_char_selection() {
    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('v')));
    vim.handle_key(key(ViKeyCode::Char('l')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.buffer.text(), "c");
}

#[test]
fn vl_y_yanks_charwise_to_register() {
    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('v')));
    vim.handle_key(key(ViKeyCode::Char('l')));
    vim.handle_key(key(ViKeyCode::Char('y')));
    assert_eq!(vim.mode(), ViMode::Normal);
    let (text, kind) = vim.session.registers.read_active().unwrap();
    assert_eq!(kind, RegisterKind::Charwise);
    assert_eq!(text, "ab");
}

#[test]
fn vl_c_changes_charwise_and_enters_insert() {
    let mut vim = ViEditor::from_text("abc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('v')));
    vim.handle_key(key(ViKeyCode::Char('l')));
    vim.handle_key(key(ViKeyCode::Char('c')));
    assert_eq!(vim.mode(), ViMode::Insert);
    assert_eq!(vim.buffer.text(), "c");
}

#[test]
fn normal_f_t_and_semicolon_comma_repeat_last_find() {
    let mut vim = ViEditor::from_text("abxcxdxex");
    vim.buffer_mut().set_cursor(0, 0);

    vim.handle_key(key(ViKeyCode::Char('f')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.buffer.cursor(), (0, 2));

    vim.handle_key(key(ViKeyCode::Char(';')));
    assert_eq!(vim.buffer.cursor(), (0, 4));

    vim.handle_key(key(ViKeyCode::Char('2')));
    vim.handle_key(key(ViKeyCode::Char(';')));
    assert_eq!(vim.buffer.cursor(), (0, 8));

    vim.handle_key(key(ViKeyCode::Char(',')));
    assert_eq!(vim.buffer.cursor(), (0, 6));

    vim.handle_key(key(ViKeyCode::Char('t')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.buffer.cursor(), (0, 7));
}

#[test]
fn d_and_y_shortcuts_work() {
    let mut vim = ViEditor::from_text("hello world");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('D')));
    assert_eq!(vim.buffer.text(), "");

    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('j')));
    vim.handle_key(key(ViKeyCode::Char('Y')));
    vim.handle_key(key(ViKeyCode::Char('p')));
    assert_eq!(vim.buffer.text(), "a\nb\nb\nc");
}

#[test]
fn count_p_repeats_paste() {
    let mut vim = ViEditor::from_text("a");
    vim.buffer_mut().set_cursor(0, 0);
    vim.session
        .registers
        .write_active("x".to_string(), RegisterKind::Charwise);

    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('p')));
    assert_eq!(vim.buffer.text(), "axxx");
}

#[test]
fn j_joins_lines_and_respects_count() {
    let mut vim = ViEditor::from_text("a\n  b\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('J')));
    assert_eq!(vim.buffer.text(), "a b\nc");

    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('2')));
    vim.handle_key(key(ViKeyCode::Char('J')));
    assert_eq!(vim.buffer.text(), "a b c");
}

#[test]
fn paste_in_insert_is_single_undo_checkpoint_and_normalizes_crlf() {
    let mut vim = ViEditor::from_text("");
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_paste("a\r\nb");
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.buffer.text(), "a\nb");

    vim.handle_key(key(ViKeyCode::Char('u')));
    assert_eq!(vim.buffer.text(), "");
}

#[test]
fn register_select_yanks_into_named_register_and_pastes() {
    let mut vim = ViEditor::from_text("a\nb\nc");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('"')));
    vim.handle_key(key(ViKeyCode::Char('a')));
    vim.handle_key(key(ViKeyCode::Char('y')));
    vim.handle_key(key(ViKeyCode::Char('y')));
    vim.handle_key(key(ViKeyCode::Char('p')));
    assert_eq!(vim.buffer.text(), "a\na\nb\nc");
}

#[test]
fn search_slash_and_n_n_repeat() {
    let mut vim = ViEditor::from_text("foo bar foo");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('/')));
    vim.handle_key(key(ViKeyCode::Char('f')));
    vim.handle_key(key(ViKeyCode::Char('o')));
    vim.handle_key(key(ViKeyCode::Char('o')));
    vim.handle_key(key(ViKeyCode::Enter));
    assert_eq!(vim.buffer.cursor(), (0, 8));

    vim.handle_key(key(ViKeyCode::Char('N')));
    assert_eq!(vim.buffer.cursor(), (0, 0));
}

#[test]
fn search_highlight_uses_cmdline_pattern_while_typing() {
    let mut vim = ViEditor::from_text("foo bar foo");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('/')));
    vim.handle_key(key(ViKeyCode::Char('f')));
    vim.handle_key(key(ViKeyCode::Char('o')));
    assert_eq!(vim.mode(), ViMode::Cmdline);
    assert_eq!(vim.last_search_pattern(), None);
    assert_eq!(vim.search_pattern_for_highlight(), Some("fo"));
}

#[test]
fn search_highlight_cmdline_cancel_does_not_change_last_highlight_state() {
    let mut vim = ViEditor::from_text("foo bar foo");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('/')));
    vim.handle_key(key(ViKeyCode::Char('f')));
    vim.handle_key(key(ViKeyCode::Char('o')));
    vim.handle_key(key(ViKeyCode::Char('o')));
    vim.handle_key(key(ViKeyCode::Enter));
    assert_eq!(vim.last_search_pattern(), Some("foo"));

    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.last_search_pattern(), None);

    vim.handle_key(key(ViKeyCode::Char('/')));
    vim.handle_key(key(ViKeyCode::Char('f')));
    assert_eq!(vim.search_pattern_for_highlight(), Some("f"));

    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.search_pattern_for_highlight(), None);
}

#[test]
fn search_highlight_does_not_use_ex_cmdline_input() {
    let mut vim = ViEditor::from_text("foo bar foo");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char(':')));
    vim.handle_key(key(ViKeyCode::Char('f')));
    assert_eq!(vim.mode(), ViMode::Cmdline);
    assert_eq!(vim.search_pattern_for_highlight(), None);
}

#[test]
fn esc_in_normal_hides_search_highlight_until_next_search() {
    let mut vim = ViEditor::from_text("foo bar foo");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('/')));
    vim.handle_key(key(ViKeyCode::Char('f')));
    vim.handle_key(key(ViKeyCode::Char('o')));
    vim.handle_key(key(ViKeyCode::Char('o')));
    vim.handle_key(key(ViKeyCode::Enter));
    assert_eq!(vim.last_search_pattern(), Some("foo"));

    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.last_search_pattern(), None);

    vim.handle_key(key(ViKeyCode::Char('N')));
    assert_eq!(vim.last_search_pattern(), Some("foo"));
}

#[test]
fn esc_in_normal_hides_find_highlight_until_next_find() {
    let mut vim = ViEditor::from_text("abxcxdxex");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('f')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.buffer.cursor(), (0, 2));
    assert_eq!(vim.last_find_target(), Some('x'));

    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.mode(), ViMode::Normal);
    assert_eq!(vim.last_find_target(), None);

    vim.handle_key(key(ViKeyCode::Char(';')));
    assert_eq!(vim.buffer.cursor(), (0, 4));
    assert_eq!(vim.last_find_target(), Some('x'));
}

#[test]
fn ciw_changes_inner_word() {
    let mut vim = ViEditor::from_text("hello world");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('c')));
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Char('w')));
    assert_eq!(vim.mode(), ViMode::Insert);
    vim.handle_key(key(ViKeyCode::Char('X')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.buffer.text(), "X world");
}

#[test]
fn d_l_deletes_motion_selection() {
    let mut vim = ViEditor::from_text("abcd");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('l')));
    assert_eq!(vim.buffer.text(), "bcd");
}

#[test]
fn dot_repeats_simple_change_and_insert_change() {
    let mut vim = ViEditor::from_text("abcd");
    vim.buffer_mut().set_cursor(0, 1);
    vim.handle_key(key(ViKeyCode::Char('x')));
    vim.handle_key(key(ViKeyCode::Char('.')));
    assert_eq!(vim.buffer.text(), "ad");

    let mut vim = ViEditor::from_text("a b");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_key(key(ViKeyCode::Char('X')));
    vim.handle_key(key(ViKeyCode::Esc));
    vim.handle_key(key(ViKeyCode::Char('w')));
    vim.handle_key(key(ViKeyCode::Char('.')));
    assert_eq!(vim.buffer.text(), "Xa Xb");
}

#[test]
fn dot_repeats_substitute_with_count() {
    let mut vim = ViEditor::from_text("abcdef");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('s')));
    vim.handle_key(key(ViKeyCode::Char('X')));
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.buffer.text(), "Xdef");

    vim.handle_key(key(ViKeyCode::Char('l')));
    vim.handle_key(key(ViKeyCode::Char('.')));
    assert_eq!(vim.buffer.text(), "XX");
}

#[test]
fn dot_repeats_insert_paste() {
    let mut vim = ViEditor::from_text("");
    vim.handle_key(key(ViKeyCode::Char('i')));
    vim.handle_paste("a\r\nb");
    vim.handle_key(key(ViKeyCode::Esc));
    assert_eq!(vim.buffer.text(), "a\nb");

    vim.buffer_mut().set_cursor_end();
    vim.handle_key(key(ViKeyCode::Char('.')));
    assert_eq!(vim.buffer.text(), "a\nba\nb");
}

#[test]
fn count_before_dot_repeats_change_multiple_times() {
    let mut vim = ViEditor::from_text("abcdefghiJ");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('3')));
    vim.handle_key(key(ViKeyCode::Char('x')));
    assert_eq!(vim.buffer.text(), "defghiJ");

    vim.handle_key(key(ViKeyCode::Char('2')));
    vim.handle_key(key(ViKeyCode::Char('.')));
    assert_eq!(vim.buffer.text(), "J");
}

#[test]
fn paragraph_motions_move_to_paragraph_start() {
    let mut vim = ViEditor::from_text("aa\nbb\n\ncc\n\n\ndd");
    vim.buffer_mut().set_cursor(0, 1);
    vim.handle_key(key(ViKeyCode::Char('}')));
    assert_eq!(vim.buffer.cursor(), (3, 0));

    vim.handle_key(key(ViKeyCode::Char('2')));
    vim.handle_key(key(ViKeyCode::Char('}')));
    assert_eq!(vim.buffer.cursor(), (6, 0));

    vim.handle_key(key(ViKeyCode::Char('{')));
    assert_eq!(vim.buffer.cursor(), (3, 0));
}

#[test]
fn percent_motion_jumps_to_matching_pair() {
    let mut vim = ViEditor::from_text("((a))");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('%')));
    assert_eq!(vim.buffer.cursor(), (0, 4));
    vim.handle_key(key(ViKeyCode::Char('%')));
    assert_eq!(vim.buffer.cursor(), (0, 0));
}

#[test]
fn d_percent_deletes_including_matching_pair() {
    let mut vim = ViEditor::from_text("(a)");
    vim.buffer_mut().set_cursor(0, 0);
    vim.handle_key(key(ViKeyCode::Char('d')));
    vim.handle_key(key(ViKeyCode::Char('%')));
    assert_eq!(vim.buffer.text(), "");
}
