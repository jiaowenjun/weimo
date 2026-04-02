use crate::app::{App, Overlay, Screen};

use super::components;

pub(super) fn command_dock_height(width: u16, app: &App) -> u16 {
    if app.command_dock_expanded() {
        if width <= app.config.ui.command_dock.compact_max_width {
            app.config.ui.command_dock.compact_expanded_height
        } else {
            app.config.ui.command_dock.expanded_height
        }
    } else {
        app.config.ui.command_dock.collapsed_height
    }
}

pub(super) fn command_dock_collapsed_text(app: &App) -> (String, String) {
    let current = current_interface_label(app);
    let mut parts = vec![format!(
        "{} 帮助",
        app.config.keymap.global.toggle_help.display()
    )];
    if let Some(exit) = exit_hint(app) {
        parts.push(exit);
    }
    if let Some(nav) = nav_hint(app) {
        parts.push(nav);
    }
    let right = parts.join("  ");
    (current, right)
}

pub(super) fn command_dock_expanded_hint(app: &App) -> String {
    let km = &app.config.keymap.overlay.palette;
    let nav = combine_keys([Some(km.down.display()), Some(km.up.display())]);
    format!(
        "{} 执行 · {} 返回 · {} 切换命令",
        km.accept.display(),
        km.close.display(),
        nav
    )
}

fn current_interface_label(app: &App) -> String {
    match app.state.global.overlays.top() {
        Some(Overlay::Help(_)) => "帮助".to_string(),
        Some(Overlay::Confirm(_)) => "确认".to_string(),
        Some(Overlay::TagPicker(_)) => {
            if app.ui.main.tag_state.is_search_active() {
                "标签搜索".to_string()
            } else {
                "标签选择".to_string()
            }
        }
        None => match app.state.global.screen {
            Screen::Login => "登录".to_string(),
            Screen::Register => "注册".to_string(),
            Screen::Workspace => {
                if app.editor_visible() {
                    editor_dock_label(app)
                } else if app.preview_focus_active() {
                    "预览".to_string()
                } else if app.state.main.focus == crate::app::Focus::Sidebar {
                    if app.ui.main.tag_state.is_search_active() {
                        "标签搜索".to_string()
                    } else {
                        "标签".to_string()
                    }
                } else if app.state.main.memo_search.editing {
                    memo_search_label(app.state.main.memo_search.draft.as_str())
                } else {
                    "笔记".to_string()
                }
            }
        },
    }
}

fn memo_search_label(query: &str) -> String {
    if query.is_empty() {
        "笔记搜索 /".to_string()
    } else {
        format!("笔记搜索 / {}", query)
    }
}

fn editor_dock_label(app: &App) -> String {
    format!(
        "编辑器 · {}",
        components::editor::status_bar_left_text(&app.state.editor.vim)
    )
}

fn exit_hint(app: &App) -> Option<String> {
    match app.state.global.overlays.top() {
        Some(Overlay::Help(_)) => Some(format!(
            "{} 关闭",
            app.config.keymap.overlay.help.close.display()
        )),
        Some(Overlay::Confirm(_)) => Some(format!(
            "{} 取消",
            app.config.keymap.overlay.confirm.no.display()
        )),
        Some(Overlay::TagPicker(_)) => Some("Esc 关闭".to_string()),
        None => match app.state.global.screen {
            Screen::Login => Some(format!(
                "{} 退出",
                app.config.keymap.screen.login.quit.display()
            )),
            Screen::Register => Some(format!(
                "{} 返回",
                app.config.keymap.screen.register.back_to_login.display()
            )),
            Screen::Workspace => {
                if app.editor_visible() {
                    Some(editor_exit_hint(app))
                } else if app.preview_focus_active() {
                    Some(format!(
                        "{} 返回",
                        app.config.keymap.overlay.memo_preview.close.display()
                    ))
                } else if app.state.main.focus == crate::app::Focus::Sidebar {
                    Some(format!(
                        "{} 返回",
                        app.config.keymap.screen.main.focus_memos.display()
                    ))
                } else if app.state.main.memo_search.editing {
                    Some("Esc 取消".to_string())
                } else if app.state.main.memo_search.applied.is_some() {
                    Some("Esc 清除".to_string())
                } else {
                    Some(format!(
                        "{} 退出",
                        app.config.keymap.screen.main.quit.display()
                    ))
                }
            }
        },
    }
}

fn editor_exit_hint(app: &App) -> String {
    match app.state.editor.vim.mode() {
        crate::tui::ratatui_vi::ViMode::Normal => format!(
            "{} 退出",
            app.config.keymap.screen.editor.exit_editor_normal.display()
        ),
        crate::tui::ratatui_vi::ViMode::Insert => "Esc 退出插入".to_string(),
        crate::tui::ratatui_vi::ViMode::Cmdline => "Esc 退出命令模式".to_string(),
        crate::tui::ratatui_vi::ViMode::VisualLine | crate::tui::ratatui_vi::ViMode::VisualChar => {
            "Esc 退出可视".to_string()
        }
    }
}

fn nav_hint(app: &App) -> Option<String> {
    match app.state.global.overlays.top() {
        Some(Overlay::Help(_)) => labeled_keys(
            [
                Some(app.config.keymap.overlay.help.scroll_down.display()),
                Some(app.config.keymap.overlay.help.scroll_up.display()),
            ],
            "上下滚动",
        ),
        Some(Overlay::Confirm(_)) => Some(format!(
            "{} 确认",
            app.config.keymap.overlay.confirm.yes.display()
        )),
        Some(Overlay::TagPicker(_)) => {
            labeled_keys([Some("j".to_string()), Some("k".to_string())], "上下移动")
        }
        None => match app.state.global.screen {
            Screen::Login | Screen::Register => Some("Tab 切换焦点".to_string()),
            Screen::Workspace => {
                if app.editor_visible() {
                    match app.state.editor.vim.mode() {
                        crate::tui::ratatui_vi::ViMode::Normal => labeled_keys(
                            [
                                Some("h".to_string()),
                                Some("j".to_string()),
                                Some("k".to_string()),
                                Some("l".to_string()),
                            ],
                            "移动光标",
                        ),
                        crate::tui::ratatui_vi::ViMode::VisualLine | crate::tui::ratatui_vi::ViMode::VisualChar => {
                            labeled_keys(
                                [
                                    Some("h".to_string()),
                                    Some("j".to_string()),
                                    Some("k".to_string()),
                                    Some("l".to_string()),
                                ],
                                "调整选区",
                            )
                        }
                        crate::tui::ratatui_vi::ViMode::Insert | crate::tui::ratatui_vi::ViMode::Cmdline => None,
                    }
                } else if app.preview_focus_active() {
                    labeled_keys(
                        [
                            Some(app.config.keymap.overlay.memo_preview.prev_memo.display()),
                            Some(app.config.keymap.overlay.memo_preview.next_memo.display()),
                        ],
                        "切换笔记",
                    )
                } else if app.state.main.focus == crate::app::Focus::Sidebar {
                    labeled_keys([Some("j".to_string()), Some("k".to_string())], "上下移动")
                } else if app.state.main.memo_search.editing {
                    Some("Enter 应用".to_string())
                } else {
                    let memo_nav = labeled_keys(
                        [
                            Some(app.config.keymap.main.memos.down.display()),
                            Some(app.config.keymap.main.memos.up.display()),
                        ],
                        "上下移动",
                    );
                    if app.state.main.memo_search.applied.is_some() {
                        match memo_nav {
                            Some(nav) => Some(format!("/ 修改  {}", nav)),
                            None => Some("/ 修改".to_string()),
                        }
                    } else {
                        memo_nav
                    }
                }
            }
        },
    }
}

fn labeled_keys<const N: usize>(keys: [Option<String>; N], label: &str) -> Option<String> {
    let keys = combine_keys(keys);
    if keys.is_empty() {
        None
    } else {
        Some(format!("{} {}", keys, label))
    }
}

fn combine_keys<const N: usize>(keys: [Option<String>; N]) -> String {
    let mut unique = Vec::new();
    for key in keys.into_iter().flatten() {
        let key = key.trim().to_string();
        if !key.is_empty() && !unique.contains(&key) {
            unique.push(key);
        }
    }
    unique.join("/")
}

#[cfg(test)]
mod tests {
    use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
    use url::Url;

    use crate::api::ApiClient;
    use crate::app::{App, AppState, EditorPresentation, PreviewPresentation, Screen};
    use crate::config;

    use super::{command_dock_collapsed_text, command_dock_expanded_hint};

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

    #[test]
    fn login_dock_shows_screen_and_minimal_shortcuts() {
        let app = app_for_test();

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "登录");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains(&format!(
            "{} 退出",
            app.config.keymap.screen.login.quit.display()
        )));
        assert!(right.contains("Tab 切换焦点"));
    }

    #[test]
    fn memo_list_dock_shows_focus_and_navigation() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "笔记");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains(&format!(
            "{} 退出",
            app.config.keymap.screen.main.quit.display()
        )));
        assert!(right.contains("j/k 上下移动"));
    }

    #[test]
    fn memo_search_dock_shows_query_in_status_bar() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_search.editing = true;
        app.state.main.memo_search.draft = "rust".to_string();

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "笔记搜索 / rust");
        assert!(right.contains("Enter 应用"));
        assert!(right.contains("Esc 取消"));
        assert!(!right.contains("输入 搜索"));
    }

    #[test]
    fn applied_memo_search_dock_shows_clear_and_edit_hints() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.memo_search.applied = Some("rust".to_string());

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "笔记");
        assert!(right.contains("Esc 清除"));
        assert!(right.contains("/ 修改"));
        assert!(right.contains("j/k 上下移动"));
    }

    #[test]
    fn preview_dock_shows_h_l_navigation() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.preview.presentation = PreviewPresentation::Overlay;

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "预览");
        assert!(right.contains("h/l 切换笔记"));
        assert!(!right.contains("j/k 上下移动"));
    }

    #[test]
    fn docked_preview_with_focus_uses_preview_hints() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.main.preview.presentation = PreviewPresentation::Docked;
        app.state.main.focus = crate::app::Focus::Preview;

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "预览");
        assert!(right.contains("Esc 返回"));
        assert!(right.contains("h/l 切换笔记"));
        assert!(!right.contains("j/k 上下移动"));
    }

    #[test]
    fn editor_dock_shows_current_ex_command() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.editor.presentation = EditorPresentation::Overlay;
        let _ = app
            .state
            .editor
            .vim
            .handle_key(key(KeyCode::Char(':')).into());
        let _ = app
            .state
            .editor
            .vim
            .handle_key(key(KeyCode::Char('w')).into());

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "编辑器 · 命令模式 · 行 1, 列 1 · :w");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains("Esc 退出命令模式"));
        assert!(!right.contains("移动光标"));
    }

    #[test]
    fn editor_dock_in_insert_mode_shows_mode_and_exit_only() {
        let mut app = app_for_test();
        app.state.global.screen = Screen::Workspace;
        app.state.editor.presentation = EditorPresentation::Overlay;
        app.state.editor.vim = crate::tui::ratatui_vi::ViEditor::from_text("hello\nworld");
        let _ = app
            .state
            .editor
            .vim
            .handle_key(key(KeyCode::Char('i')).into());
        app.state.editor.vim.buffer_mut().set_cursor(1, 2);

        let (left, right) = command_dock_collapsed_text(&app);

        assert_eq!(left, "编辑器 · 插入模式 · 行 2, 列 3");
        assert!(right.contains(&format!(
            "{} 帮助",
            app.config.keymap.global.toggle_help.display()
        )));
        assert!(right.contains("Esc 退出插入"));
        assert!(!right.contains("移动光标"));
    }

    #[test]
    fn expanded_command_dock_hint_uses_j_k_navigation() {
        let app = app_for_test();

        let hint = command_dock_expanded_hint(&app);

        assert!(hint.contains("j/k 切换命令"));
        assert!(!hint.contains("Up"));
        assert!(!hint.contains("Down"));
    }
}
