use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use ratatui_command_palette::Command;
use ratatui_vi::ViMode;

use crate::config::KeymapConfig;

use super::{Action, AppState, Screen};

pub const ALL_COMMANDS: &[Command] = &[
    Command {
        id: "quit",
        name: "退出",
        description: Some("退出 weimo-tui"),
        category: Some("全局"),
        shortcut: Some("Ctrl+C"),
    },
    Command {
        id: "open_palette",
        name: "命令面板",
        description: Some("打开命令面板"),
        category: Some("全局"),
        shortcut: Some("Ctrl+P"),
    },
    Command {
        id: "toggle_help",
        name: "帮助",
        description: Some("打开/关闭帮助"),
        category: Some("帮助"),
        shortcut: Some("? / F1"),
    },
    Command {
        id: "refresh_all",
        name: "刷新",
        description: Some("刷新标签与笔记"),
        category: Some("同步"),
        shortcut: Some("r"),
    },
    Command {
        id: "new_memo",
        name: "新建笔记",
        description: Some("进入编辑器创建笔记"),
        category: Some("笔记"),
        shortcut: Some("n"),
    },
    Command {
        id: "edit_memo",
        name: "编辑笔记",
        description: Some("进入编辑器编辑当前笔记"),
        category: Some("笔记"),
        shortcut: Some("e"),
    },
    Command {
        id: "delete_memo",
        name: "删除笔记",
        description: Some("删除当前笔记（需确认）"),
        category: Some("笔记"),
        shortcut: Some("d"),
    },
    Command {
        id: "logout",
        name: "退出登录",
        description: Some("清除本地登录信息并回到登录界面"),
        category: Some("账号"),
        shortcut: Some("L"),
    },
    Command {
        id: "focus_tags",
        name: "聚焦标签",
        description: Some("切换到标签面板"),
        category: Some("焦点"),
        shortcut: Some("t"),
    },
    Command {
        id: "select_tag",
        name: "选择标签",
        description: Some("选择标签；隐藏侧栏时弹出标签浮层"),
        category: Some("焦点"),
        shortcut: Some("Ctrl+G"),
    },
    Command {
        id: "toggle_sidebar",
        name: "显示/隐藏左侧边栏",
        description: Some("显示或隐藏左侧边栏（统计面板 + 标签树）"),
        category: Some("布局"),
        shortcut: Some("Ctrl+T"),
    },
    Command {
        id: "focus_memos",
        name: "聚焦笔记",
        description: Some("切换到笔记列表"),
        category: Some("焦点"),
        shortcut: Some("m"),
    },
    Command {
        id: "editor_save",
        name: "保存",
        description: Some("保存当前编辑内容"),
        category: Some("编辑器"),
        shortcut: Some(":w"),
    },
    Command {
        id: "editor_save_quit",
        name: "保存并退出",
        description: Some("保存并退出编辑器"),
        category: Some("编辑器"),
        shortcut: Some(":wq"),
    },
    Command {
        id: "editor_quit",
        name: "退出",
        description: Some("退出编辑器（如有未保存内容可能触发确认）"),
        category: Some("编辑器"),
        shortcut: Some(":q / Esc (Normal)"),
    },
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
        "open_palette" => combos(&keymap.global.open_palette),
        "toggle_help" => combos(&keymap.global.toggle_help),
        "refresh_all" => combos(&keymap.screen.main.refresh),
        "new_memo" => combos(&keymap.screen.main.new_memo),
        "edit_memo" => combos(&keymap.screen.main.edit_memo),
        "delete_memo" => combos(&keymap.screen.main.delete_memo),
        "logout" => combos(&keymap.screen.main.logout),
        "toggle_sidebar" => combos(&keymap.screen.main.toggle_sidebar),
        "focus_tags" => combos(&keymap.screen.main.focus_tags),
        "select_tag" => combos(&keymap.screen.main.select_tag),
        "focus_memos" => combos(&keymap.screen.main.focus_memos),
        "editor_save" | "editor_save_quit" | "editor_quit" => ALL_COMMANDS
            .iter()
            .find(|c| c.id == id)
            .and_then(|c| c.shortcut)
            .map(|s| s.split(" / ").map(|p| p.to_string()).collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

pub fn shortcuts_text_for_command(id: &str, keymap: &KeymapConfig) -> String {
    shortcuts_for_command(id, keymap).join(" / ")
}

pub fn is_global_command(id: &str) -> bool {
    matches!(id, "quit" | "open_palette" | "toggle_help")
}

pub fn command_available_on(id: &str, screen: Screen) -> bool {
    match id {
        "quit" | "open_palette" | "toggle_help" => true,
        "refresh_all" | "new_memo" | "edit_memo" | "delete_memo" | "logout" | "toggle_sidebar"
        | "focus_tags" | "select_tag" | "focus_memos" => screen == Screen::Main,
        "editor_save" | "editor_save_quit" | "editor_quit" => screen == Screen::Editor,
        _ => false,
    }
}

pub fn command_available(id: &str, state: &AppState) -> bool {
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
        "focus_tags" => vec![Action::SetFocus(super::Focus::Tags)],
        "select_tag" => vec![Action::SelectTag],
        "focus_memos" => vec![Action::SetFocus(super::Focus::Memos)],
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
        assert_eq!(got, vec!["?".to_string(), "F1".to_string()]);
        let got = shortcuts_for_command("toggle_sidebar", &cfg.keymap);
        assert_eq!(got, vec!["Ctrl+t".to_string()]);
        let got = shortcuts_for_command("select_tag", &cfg.keymap);
        assert_eq!(got, vec!["Ctrl+g".to_string()]);
    }

    #[test]
    fn command_available_on_main_screen() {
        assert!(command_available_on("quit", Screen::Main));
        assert!(command_available_on("new_memo", Screen::Main));
        assert!(command_available_on("toggle_sidebar", Screen::Main));
        assert!(command_available_on("select_tag", Screen::Main));
        assert!(!command_available_on("editor_save", Screen::Main));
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

    #[test]
    fn is_global_command_check() {
        assert!(is_global_command("quit"));
        assert!(is_global_command("open_palette"));
        assert!(is_global_command("toggle_help"));
        assert!(!is_global_command("new_memo"));
    }
}
