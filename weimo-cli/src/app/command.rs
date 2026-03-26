use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui_command_palette::Command;
use ratatui_vi::ViMode;

use crate::config::KeymapConfig;

use super::{Action, AppState, Screen};

pub const ALL_COMMANDS: &[Command] = &[
    Command::new_static(
        "quit",
        "退出",
        Some("退出 weimo-cli"),
        Some("全局"),
        Some("Ctrl+C"),
    ),
    Command::new_static(
        "open_palette",
        "命令栏",
        Some("聚焦并展开命令栏"),
        Some("全局"),
        Some("Ctrl+P"),
    ),
    Command::new_static(
        "toggle_help",
        "帮助",
        Some("打开/关闭帮助"),
        Some("帮助"),
        Some("Ctrl+H"),
    ),
    Command::new_static(
        "refresh_all",
        "刷新",
        Some("刷新标签与笔记"),
        Some("同步"),
        Some("r"),
    ),
    Command::new_static(
        "new_memo",
        "新建笔记",
        Some("进入编辑器创建笔记"),
        Some("笔记"),
        Some("n"),
    ),
    Command::new_static(
        "edit_memo",
        "编辑笔记",
        Some("进入编辑器编辑当前笔记"),
        Some("笔记"),
        Some("e"),
    ),
    Command::new_static(
        "delete_memo",
        "删除笔记",
        Some("删除当前笔记（需确认）"),
        Some("笔记"),
        Some("d"),
    ),
    Command::new_static(
        "logout",
        "退出登录",
        Some("清除本地登录信息并回到登录界面"),
        Some("账号"),
        Some("L"),
    ),
    Command::new_static(
        "select_tag",
        "选择标签",
        Some("选择标签；隐藏侧栏时弹出标签浮层"),
        Some("焦点"),
        Some("t"),
    ),
    Command::new_static(
        "toggle_sidebar",
        "显示/隐藏左侧边栏",
        Some("显示或隐藏左侧边栏（统计面板 + 标签树）"),
        Some("布局"),
        Some("p"),
    ),
    Command::new_static(
        "focus_memos",
        "聚焦笔记",
        Some("切换到笔记列表"),
        Some("焦点"),
        Some("Esc"),
    ),
    Command::new_static(
        "editor_save",
        "保存",
        Some("保存当前编辑内容"),
        Some("编辑器"),
        Some(":w"),
    ),
    Command::new_static(
        "editor_save_quit",
        "保存并退出",
        Some("保存并退出编辑器"),
        Some("编辑器"),
        Some(":wq"),
    ),
    Command::new_static(
        "editor_quit",
        "退出",
        Some("退出编辑器（如有未保存内容可能触发确认）"),
        Some("编辑器"),
        Some(":q / Esc (Normal)"),
    ),
    Command::new_static(
        "open_editor_fullscreen",
        "编辑器全屏",
        Some("将当前编辑器切换为全屏模式"),
        Some("编辑器"),
        None,
    ),
    Command::new_static(
        "restore_editor_overlay",
        "编辑器浮层",
        Some("将全屏编辑器恢复为浮层模式"),
        Some("编辑器"),
        None,
    ),
];

pub fn all_commands() -> &'static [Command] {
    ALL_COMMANDS
}

pub fn shortcuts_for_command(id: &str, keymap: &KeymapConfig) -> Vec<String> {
    fn combos(b: &crate::keymap::KeyBindings) -> Vec<String> {
        b.0.iter().map(|c| c.to_string()).collect()
    }

    match id {
        "quit" => combos(&keymap.global.quit),
        "open_palette" => {
            if !keymap.global.focus_command_dock.is_empty() {
                combos(&keymap.global.focus_command_dock)
            } else {
                combos(&keymap.global.open_palette)
            }
        }
        "toggle_help" => combos(&keymap.global.toggle_help),
        "refresh_all" => combos(&keymap.screen.main.refresh),
        "new_memo" => combos(&keymap.screen.main.new_memo),
        "edit_memo" => combos(&keymap.screen.main.edit_memo),
        "delete_memo" => combos(&keymap.screen.main.delete_memo),
        "logout" => combos(&keymap.screen.main.logout),
        "toggle_sidebar" => combos(&keymap.screen.main.toggle_sidebar),
        "select_tag" => combos(&keymap.screen.main.select_tag),
        "focus_memos" => combos(&keymap.screen.main.focus_memos),
        "editor_save"
        | "editor_save_quit"
        | "editor_quit"
        | "open_editor_fullscreen"
        | "restore_editor_overlay" => ALL_COMMANDS
            .iter()
            .find(|c| c.id == id)
            .and_then(|c| c.shortcut.as_deref())
            .map(|s| s.split(" / ").map(|p| p.to_string()).collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

pub fn shortcuts_text_for_command(id: &str, keymap: &KeymapConfig) -> String {
    shortcuts_for_command(id, keymap).join(" / ")
}

pub fn command_available_on(id: &str, screen: Screen) -> bool {
    match id {
        "quit" | "open_palette" | "toggle_help" => true,
        "refresh_all" | "new_memo" | "edit_memo" | "delete_memo" | "logout" | "toggle_sidebar"
        | "select_tag" | "focus_memos" => screen == Screen::Workspace,
        "editor_save"
        | "editor_save_quit"
        | "editor_quit"
        | "open_editor_fullscreen"
        | "restore_editor_overlay" => screen == Screen::Editor,
        _ => false,
    }
}

pub fn command_available(id: &str, state: &AppState) -> bool {
    if matches!(
        id,
        "editor_save"
            | "editor_save_quit"
            | "editor_quit"
            | "open_editor_fullscreen"
            | "restore_editor_overlay"
    ) {
        return state.editor.presentation != crate::app::EditorPresentation::Hidden;
    }
    command_available_on(id, state.global.screen)
}

pub fn run_command(id: &str, state: &AppState) -> Vec<Action> {
    let esc_if_needed = || {
        if state.editor.vim.mode() != ViMode::Normal {
            vec![Action::ScreenKey(key(KeyCode::Esc))]
        } else {
            Vec::new()
        }
    };

    match id {
        "quit" => vec![Action::Quit],
        "open_palette" => vec![Action::OpenPalette],
        "toggle_help" => vec![Action::ToggleHelp],
        "refresh_all" => vec![Action::RefreshAll],
        "new_memo" => vec![Action::StartCreateMemo],
        "edit_memo" => vec![Action::StartEditMemo],
        "delete_memo" => vec![Action::PromptDeleteSelected],
        "logout" => vec![Action::Logout],
        "toggle_sidebar" => vec![Action::ToggleSidebar],
        "select_tag" => vec![Action::SelectTag],
        "focus_memos" => vec![Action::SetFocus(super::Focus::MemoList)],
        "editor_save" => {
            let mut actions = esc_if_needed();
            actions.extend([
                Action::ScreenKey(key(KeyCode::Char(':'))),
                Action::ScreenKey(key(KeyCode::Char('w'))),
                Action::ScreenKey(key(KeyCode::Enter)),
            ]);
            actions
        }
        "editor_save_quit" => {
            let mut actions = esc_if_needed();
            actions.extend([
                Action::ScreenKey(key(KeyCode::Char(':'))),
                Action::ScreenKey(key(KeyCode::Char('w'))),
                Action::ScreenKey(key(KeyCode::Char('q'))),
                Action::ScreenKey(key(KeyCode::Enter)),
            ]);
            actions
        }
        "editor_quit" => {
            let mut actions = esc_if_needed();
            actions.extend([
                Action::ScreenKey(key(KeyCode::Char(':'))),
                Action::ScreenKey(key(KeyCode::Char('q'))),
                Action::ScreenKey(key(KeyCode::Enter)),
            ]);
            actions
        }
        "open_editor_fullscreen" => vec![Action::OpenEditorFullscreen],
        "restore_editor_overlay" => vec![Action::RestoreEditorOverlay],
        _ => Vec::new(),
    }
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: KeyModifiers::empty(),
        kind: KeyEventKind::Press,
        state: KeyEventState::empty(),
    }
}

#[cfg(test)]
mod tests {
    use crate::config::AppConfig;

    use super::*;

    #[test]
    fn shortcuts_for_command_uses_keymap() {
        let cfg = AppConfig::default();
        let got = shortcuts_for_command("toggle_help", &cfg.keymap);
        assert_eq!(got, vec!["Ctrl+h".to_string()]);
        let got = shortcuts_for_command("toggle_sidebar", &cfg.keymap);
        assert_eq!(got, vec!["p".to_string()]);
        let got = shortcuts_for_command("select_tag", &cfg.keymap);
        assert_eq!(got, vec!["t".to_string()]);
    }

    #[test]
    fn command_available_on_main_screen() {
        assert!(command_available_on("quit", Screen::Workspace));
        assert!(command_available_on("new_memo", Screen::Workspace));
        assert!(command_available_on("toggle_sidebar", Screen::Workspace));
        assert!(command_available_on("select_tag", Screen::Workspace));
        assert!(!command_available_on("editor_save", Screen::Workspace));
    }

    #[test]
    fn command_available_on_editor_screen() {
        assert!(command_available_on("quit", Screen::Editor));
        assert!(!command_available_on("new_memo", Screen::Editor));
        assert!(command_available_on("editor_save", Screen::Editor));
    }

    #[test]
    fn run_command_returns_correct_actions() {
        let state = AppState::default();
        assert_eq!(run_command("quit", &state), vec![Action::Quit]);
        assert_eq!(
            run_command("open_palette", &state),
            vec![Action::OpenPalette]
        );
        assert_eq!(run_command("refresh_all", &state), vec![Action::RefreshAll]);
        assert_eq!(
            run_command("toggle_sidebar", &state),
            vec![Action::ToggleSidebar]
        );
        assert_eq!(run_command("select_tag", &state), vec![Action::SelectTag]);
    }
}
