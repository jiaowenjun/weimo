use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::app::{AppState, Focus, Overlay, Screen};
use crate::config::KeymapConfig;
use ratatui_vi::ViMode;

use crate::config::UiConfig;

pub(crate) struct StatusBarProps<'a> {
    pub user_display: &'a str,
    pub status: &'a str,
    pub tag_search_active: bool,
}

pub(crate) fn draw(
    f: &mut Frame<'_>,
    state: &AppState,
    area: Rect,
    ui: &UiConfig,
    keymap: &KeymapConfig,
    props: StatusBarProps<'_>,
) {
    let title = status_title(state);
    let help_hint = help_hint(state, keymap, props.tag_search_active);
    let style = Style::default().fg(Color::Black).bg(Color::LightCyan);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(ui.status_bar.left_percent),
            Constraint::Percentage(ui.status_bar.right_percent),
        ])
        .split(area);

    if state.global.overlays.is_active() {
        let left_line = Line::from(vec![Span::styled(
            title,
            Style::default().add_modifier(Modifier::BOLD),
        )]);
        f.render_widget(
            Paragraph::new(left_line)
                .style(style)
                .alignment(Alignment::Left),
            chunks[0],
        );
        f.render_widget(
            Paragraph::new(help_hint.as_str())
                .style(style)
                .alignment(Alignment::Right),
            chunks[1],
        );
        return;
    }

    let left_line = match state.global.screen {
        Screen::Main => {
            let ctx = format!("{} | {}", props.user_display, props.status);
            Line::from(vec![
                Span::styled(title, Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" | "),
                Span::raw(ctx),
            ])
        }
        Screen::Editor => {
            let (row, col) = state.editor.vim.buffer().cursor();
            let mode = match state.editor.vim.mode() {
                ViMode::Insert => "-- INSERT --",
                ViMode::Normal => "-- NORMAL --",
                ViMode::Cmdline => "-- COMMAND --",
                ViMode::VisualLine | ViMode::VisualChar => "-- VISUAL --",
            };
            let right = if state.editor.vim.mode() == ViMode::Cmdline {
                format!(":{}", state.editor.vim.cmdline())
            } else {
                props.status.to_string()
            };
            Line::from(vec![
                Span::styled(title, Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" | "),
                Span::raw(props.user_display),
                Span::raw(" | "),
                Span::raw(format!("Ln {} Col {}", row + 1, col + 1)),
                Span::raw(" | "),
                Span::styled(mode, Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" | "),
                Span::raw(right),
            ])
        }
        _ => Line::from(vec![
            Span::styled(title, Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" | "),
            Span::raw(props.status.to_string()),
        ]),
    };

    f.render_widget(
        Paragraph::new(left_line)
            .style(style)
            .alignment(Alignment::Left),
        chunks[0],
    );
    f.render_widget(
        Paragraph::new(help_hint.as_str())
            .style(style)
            .alignment(Alignment::Right),
        chunks[1],
    );
}

fn help_hint(state: &AppState, keymap: &KeymapConfig, tag_search_active: bool) -> String {
    if let Some(overlay) = state.global.overlays.top() {
        return match overlay {
            Overlay::Confirm(_) => {
                let yes = keymap.overlay.confirm.yes.display();
                let no = keymap.overlay.confirm.no.display();
                format!("{yes} 确认 · {no} 取消")
            }
            Overlay::TagPicker(_) => {
                if tag_search_active {
                    "Enter 选中 · Esc 取消搜索 · ↑↓ 切换".to_string()
                } else {
                    "Ctrl+F 搜索 · Enter 选择 · Esc 关闭".to_string()
                }
            }
            Overlay::MemoPreview(_) => {
                let km = &keymap.overlay.memo_preview;
                let fullscreen = km.fullscreen.display();
                let close = km.close.display();
                let scroll_up = km.scroll_up.display();
                let scroll_down = km.scroll_down.display();
                let page_up = km.page_up.display();
                let page_down = km.page_down.display();
                let jump_top = km.jump_top.display();
                let jump_last_loaded = km.jump_last_loaded.display();
                format!(
                    "{fullscreen} 全屏 · {close} 关闭 · ({scroll_up})/({scroll_down}) 滚动 · ({page_up})/({page_down}) 翻页 · ({jump_top})/({jump_last_loaded}) 顶/底"
                )
            }
            Overlay::Palette(_) => {
                let close = keymap.overlay.palette.close.display();
                format!("{close} 关闭命令")
            }
            Overlay::Help(_) => {
                let close = keymap.overlay.help.close.display();
                format!("{close} 关闭帮助")
            }
        };
    }

    if state.global.screen == Screen::Editor {
        let cmd = keymap.global.open_palette.display();
        let help = keymap.global.toggle_help.display();
        if state.editor.vim.mode() == ViMode::Normal {
            let exit = keymap.screen.editor.exit_editor_normal.display();
            return format!("{exit} 退出编辑 | {cmd} 命令 | {help} 帮助");
        }
        return format!("{cmd} 命令 | {help} 帮助");
    }

    let cmd = keymap.global.open_palette.display();
    let help = keymap.global.toggle_help.display();
    if state.global.screen == Screen::Main && state.main.focus == Focus::Tags {
        if tag_search_active {
            return "Enter 选中 · Esc 取消搜索 · ↑↓ 切换".to_string();
        }
        return format!("Ctrl+F 搜索 | {cmd} 命令 | {help} 帮助");
    }
    format!("{cmd} 命令 | {help} 帮助")
}

fn status_title(state: &AppState) -> String {
    if let Some(overlay) = state.global.overlays.top() {
        return match overlay {
            Overlay::Confirm(_) => "确认".to_string(),
            Overlay::TagPicker(_) => "选择标签".to_string(),
            Overlay::MemoPreview(_) => "预览".to_string(),
            Overlay::Palette(_) => "命令".to_string(),
            Overlay::Help(_) => "帮助".to_string(),
        };
    }
    match state.global.screen {
        Screen::Login => {
            let focus = match state.login.focus {
                0 => "用户名",
                _ => "密码",
            };
            format!("登录·{}", focus)
        }
        Screen::Register => {
            let focus = match state.register.focus {
                0 => "用户名",
                1 => "密码",
                _ => "昵称",
            };
            format!("注册·{}", focus)
        }
        Screen::Main => match state.main.focus {
            Focus::Tags => "主界面·标签".to_string(),
            Focus::Memos => "主界面·笔记".to_string(),
        },
        Screen::Editor => "编辑器".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Confirm;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui_vi::ViEditor;

    #[test]
    fn status_bar_hint_uses_configured_global_shortcuts() {
        let state = AppState::default();
        let mut keymap = KeymapConfig::default();
        keymap.global.open_palette = "Alt+P".parse().unwrap();
        keymap.global.toggle_help = "Ctrl+H".parse().unwrap();

        let hint = help_hint(&state, &keymap, false);
        let open_palette = keymap.global.open_palette.display();
        let toggle_help = keymap.global.toggle_help.display();
        assert!(hint.contains(&open_palette));
        assert!(hint.contains(&toggle_help));
    }

    #[test]
    fn status_bar_hint_uses_configured_confirm_shortcuts() {
        let mut state = AppState::default();
        state.global.overlays.push_confirm(Confirm::DiscardEditor);
        let mut keymap = KeymapConfig::default();
        keymap.overlay.confirm.yes = "Ctrl+Y".parse().unwrap();
        keymap.overlay.confirm.no = "Ctrl+N".parse().unwrap();

        let hint = help_hint(&state, &keymap, false);
        let yes = keymap.overlay.confirm.yes.display();
        let no = keymap.overlay.confirm.no.display();
        assert!(hint.contains(&yes));
        assert!(hint.contains(&no));
    }

    #[test]
    fn status_bar_hint_in_editor_insert_mode_uses_global_shortcuts_only() {
        let mut state = AppState::default();
        state.global.screen = Screen::Editor;
        state.editor.vim = ViEditor::from_text("a");
        state
            .editor
            .vim
            .handle_key(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE).into());
        assert_eq!(state.editor.vim.mode(), ViMode::Insert);

        let mut keymap = KeymapConfig::default();
        keymap.global.open_palette = "Ctrl+P".parse().unwrap();
        keymap.global.toggle_help = "F1".parse().unwrap();
        let hint = help_hint(&state, &keymap, false);
        assert!(hint.contains(&keymap.global.open_palette.display()));
        assert!(hint.contains(&keymap.global.toggle_help.display()));
        assert!(!hint.contains("预览"));
    }

    #[test]
    fn status_bar_uses_tag_picker_overlay_title_and_hint() {
        let mut state = AppState::default();
        state.global.overlays.open_tag_picker();

        assert_eq!(status_title(&state), "选择标签");
        assert_eq!(
            help_hint(&state, &KeymapConfig::default(), false),
            "Ctrl+F 搜索 · Enter 选择 · Esc 关闭"
        );
    }

    #[test]
    fn status_bar_hint_switches_when_tag_search_is_active() {
        let mut state = AppState::default();
        state.global.screen = Screen::Main;
        state.main.focus = Focus::Tags;

        assert_eq!(
            help_hint(&state, &KeymapConfig::default(), true),
            "Enter 选中 · Esc 取消搜索 · ↑↓ 切换"
        );
    }
}
