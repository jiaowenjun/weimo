use ratatui::{
    layout::{Alignment, Rect},
    prelude::Frame,
    style::{Color, Style},
    widgets::Paragraph,
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::{AppState, Focus, Screen};
use crate::config::{KeymapConfig, UiConfig, UiStatusBarConfig};
use ratatui_vi::ViMode;

pub(crate) struct StatusBarProps<'a> {
    pub status: &'a str,
    pub tag_search_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum StatusBarProfile {
    Compact,
    Medium,
    Wide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusBarLane {
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StatusBarSegment {
    text: String,
    lane: StatusBarLane,
    priority: u8,
    min_profile: StatusBarProfile,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct StatusBarText {
    left: String,
    right: String,
}

pub(crate) fn draw(
    f: &mut Frame<'_>,
    state: &AppState,
    area: Rect,
    ui: &UiConfig,
    keymap: &KeymapConfig,
    props: StatusBarProps<'_>,
) {
    let style = Style::default().fg(Color::Black).bg(Color::LightCyan);
    let text = status_bar_text(state, area.width, &ui.status_bar, keymap, props);
    f.render_widget(
        Paragraph::new("").style(style).alignment(Alignment::Left),
        area,
    );
    if text.left.is_empty() && text.right.is_empty() {
        return;
    }
    f.render_widget(
        Paragraph::new(text.left)
            .style(style)
            .alignment(Alignment::Left),
        area,
    );
    if !text.right.is_empty() {
        f.render_widget(
            Paragraph::new(text.right)
                .style(style)
                .alignment(Alignment::Right),
            area,
        );
    }
}

fn status_bar_text(
    state: &AppState,
    width: u16,
    cfg: &UiStatusBarConfig,
    keymap: &KeymapConfig,
    props: StatusBarProps<'_>,
) -> StatusBarText {
    if width == 0 || state.global.overlays.is_active() {
        return StatusBarText::default();
    }

    let profile = profile_for_width(width, cfg);
    let mut segments = segments_for_state(state, keymap, props);
    segments.retain(|segment| profile >= segment.min_profile);
    segments.sort_by_key(|segment| segment.priority);
    fit_segments(width as usize, cfg.min_gap as usize, segments)
}

fn profile_for_width(width: u16, cfg: &UiStatusBarConfig) -> StatusBarProfile {
    if width <= cfg.compact_max_width {
        StatusBarProfile::Compact
    } else if width <= cfg.medium_max_width {
        StatusBarProfile::Medium
    } else {
        StatusBarProfile::Wide
    }
}

fn segments_for_state(
    state: &AppState,
    keymap: &KeymapConfig,
    props: StatusBarProps<'_>,
) -> Vec<StatusBarSegment> {
    match state.global.screen {
        Screen::Login => login_segments(keymap),
        Screen::Register => register_segments(keymap),
        Screen::Main => main_segments(state, keymap, props),
        Screen::Editor => editor_segments(state, keymap, props),
    }
}

fn login_segments(keymap: &KeymapConfig) -> Vec<StatusBarSegment> {
    vec![
        segment(
            shortcut(&keymap.screen.login.submit, "提交"),
            StatusBarLane::Left,
            0,
            StatusBarProfile::Compact,
        ),
        segment(
            format!(
                "{}/{} 切换",
                keymap.screen.login.focus_next.display(),
                keymap.screen.login.focus_prev.display()
            ),
            StatusBarLane::Left,
            1,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.screen.login.go_register, "注册"),
            StatusBarLane::Left,
            2,
            StatusBarProfile::Medium,
        ),
        segment(
            shortcut(&keymap.screen.login.clear_session, "清会话"),
            StatusBarLane::Left,
            3,
            StatusBarProfile::Medium,
        ),
        segment(
            shortcut(&keymap.global.open_palette, "命令"),
            StatusBarLane::Left,
            4,
            StatusBarProfile::Medium,
        ),
        segment(
            shortcut(&keymap.global.toggle_help, "帮助"),
            StatusBarLane::Left,
            5,
            StatusBarProfile::Wide,
        ),
    ]
}

fn register_segments(keymap: &KeymapConfig) -> Vec<StatusBarSegment> {
    vec![
        segment(
            shortcut(&keymap.screen.register.submit, "提交"),
            StatusBarLane::Left,
            0,
            StatusBarProfile::Compact,
        ),
        segment(
            format!(
                "{}/{} 切换",
                keymap.screen.register.focus_next.display(),
                keymap.screen.register.focus_prev.display()
            ),
            StatusBarLane::Left,
            1,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.screen.register.back_to_login, "返回登录"),
            StatusBarLane::Left,
            2,
            StatusBarProfile::Medium,
        ),
        segment(
            shortcut(&keymap.global.open_palette, "命令"),
            StatusBarLane::Left,
            3,
            StatusBarProfile::Medium,
        ),
        segment(
            shortcut(&keymap.global.toggle_help, "帮助"),
            StatusBarLane::Left,
            4,
            StatusBarProfile::Wide,
        ),
    ]
}

fn main_segments(
    state: &AppState,
    keymap: &KeymapConfig,
    props: StatusBarProps<'_>,
) -> Vec<StatusBarSegment> {
    let mut segments = Vec::new();
    if !props.status.trim().is_empty() {
        segments.push(segment(
            props.status,
            StatusBarLane::Left,
            0,
            StatusBarProfile::Compact,
        ));
    }

    let right_segments = match state.main.focus {
        Focus::Tags if props.tag_search_active => vec![
            segment(
                "Enter 选中",
                StatusBarLane::Right,
                1,
                StatusBarProfile::Compact,
            ),
            segment(
                "Esc 取消搜索",
                StatusBarLane::Right,
                2,
                StatusBarProfile::Compact,
            ),
            segment("↑↓ 切换", StatusBarLane::Right, 3, StatusBarProfile::Medium),
        ],
        Focus::Tags => vec![
            segment(
                "Enter 选择标签",
                StatusBarLane::Right,
                1,
                StatusBarProfile::Compact,
            ),
            segment("/ 搜索", StatusBarLane::Right, 2, StatusBarProfile::Compact),
            segment(
                format!("{} 切到笔记", keymap.screen.main.toggle_focus.display()),
                StatusBarLane::Right,
                3,
                StatusBarProfile::Medium,
            ),
            segment(
                shortcut(&keymap.global.open_palette, "命令"),
                StatusBarLane::Right,
                4,
                StatusBarProfile::Medium,
            ),
            segment(
                shortcut(&keymap.global.toggle_help, "帮助"),
                StatusBarLane::Right,
                5,
                StatusBarProfile::Wide,
            ),
        ],
        Focus::Memos => vec![
            segment(
                shortcut(&keymap.main.memos.open_preview, "预览"),
                StatusBarLane::Right,
                1,
                StatusBarProfile::Compact,
            ),
            segment(
                shortcut(&keymap.screen.main.new_memo, "新建"),
                StatusBarLane::Right,
                2,
                StatusBarProfile::Compact,
            ),
            segment(
                shortcut(&keymap.screen.main.edit_memo, "编辑"),
                StatusBarLane::Right,
                3,
                StatusBarProfile::Medium,
            ),
            segment(
                shortcut(&keymap.screen.main.delete_memo, "删除"),
                StatusBarLane::Right,
                4,
                StatusBarProfile::Medium,
            ),
            segment(
                shortcut(&keymap.screen.main.select_tag, "标签"),
                StatusBarLane::Right,
                5,
                StatusBarProfile::Medium,
            ),
            segment(
                shortcut(&keymap.screen.main.refresh, "刷新"),
                StatusBarLane::Right,
                6,
                StatusBarProfile::Wide,
            ),
            segment(
                shortcut(&keymap.global.open_palette, "命令"),
                StatusBarLane::Right,
                7,
                StatusBarProfile::Wide,
            ),
            segment(
                shortcut(&keymap.global.toggle_help, "帮助"),
                StatusBarLane::Right,
                8,
                StatusBarProfile::Wide,
            ),
        ],
    };
    segments.extend(right_segments);
    segments
}

fn editor_segments(
    state: &AppState,
    keymap: &KeymapConfig,
    props: StatusBarProps<'_>,
) -> Vec<StatusBarSegment> {
    let mut segments = Vec::new();
    let (row, col) = state.editor.vim.buffer().cursor();
    segments.push(segment(
        vim_mode_label(state.editor.vim.mode()),
        StatusBarLane::Left,
        0,
        StatusBarProfile::Compact,
    ));
    if state.editor.vim.mode() == ViMode::Cmdline {
        segments.push(segment(
            format!(":{}", state.editor.vim.cmdline()),
            StatusBarLane::Left,
            1,
            StatusBarProfile::Compact,
        ));
    }
    segments.push(segment(
        format!("Ln {} Col {}", row + 1, col + 1),
        StatusBarLane::Left,
        2,
        StatusBarProfile::Compact,
    ));

    if should_emphasize_editor_status(props.status) {
        segments.push(segment(
            props.status,
            StatusBarLane::Right,
            0,
            StatusBarProfile::Compact,
        ));
        return segments;
    }

    if state.editor.vim.mode() == ViMode::Normal {
        segments.push(segment(
            shortcut(&keymap.screen.editor.exit_editor_normal, "退出编辑"),
            StatusBarLane::Right,
            1,
            StatusBarProfile::Compact,
        ));
    }
    segments.push(segment(
        shortcut(&keymap.global.open_palette, "命令"),
        StatusBarLane::Right,
        2,
        StatusBarProfile::Medium,
    ));
    segments.push(segment(
        shortcut(&keymap.global.toggle_help, "帮助"),
        StatusBarLane::Right,
        3,
        StatusBarProfile::Wide,
    ));
    segments
}

fn should_emphasize_editor_status(status: &str) -> bool {
    let trimmed = status.trim();
    !trimmed.is_empty() && !matches!(trimmed, "新建笔记" | "编辑笔记")
}

fn vim_mode_label(mode: ViMode) -> &'static str {
    match mode {
        ViMode::Insert => "INSERT",
        ViMode::Normal => "NORMAL",
        ViMode::Cmdline => "COMMAND",
        ViMode::VisualLine | ViMode::VisualChar => "VISUAL",
    }
}

fn segment(
    text: impl Into<String>,
    lane: StatusBarLane,
    priority: u8,
    min_profile: StatusBarProfile,
) -> StatusBarSegment {
    StatusBarSegment {
        text: text.into(),
        lane,
        priority,
        min_profile,
    }
}

fn shortcut(bindings: &crate::keymap::KeyBindings, label: &str) -> String {
    format!("{} {}", bindings.display(), label)
}

fn fit_segments(width: usize, min_gap: usize, segments: Vec<StatusBarSegment>) -> StatusBarText {
    let mut left: Vec<StatusBarSegment> = segments
        .iter()
        .filter(|segment| segment.lane == StatusBarLane::Left)
        .cloned()
        .collect();
    let mut right: Vec<StatusBarSegment> = segments
        .iter()
        .filter(|segment| segment.lane == StatusBarLane::Right)
        .cloned()
        .collect();

    while total_width(&left, &right, min_gap) > width {
        if remove_lowest_priority_right(&mut right, false) {
            continue;
        }
        if remove_left_secondary(&mut left) {
            continue;
        }
        if remove_lowest_priority_right(&mut right, true) {
            continue;
        }
        break;
    }

    if total_width(&left, &right, min_gap) > width {
        if !left.is_empty() {
            let right_width = joined_width(&right);
            let gap = if !right.is_empty() { min_gap } else { 0 };
            let available_left = width.saturating_sub(right_width + gap);
            truncate_last_segment(&mut left, available_left);
        } else if !right.is_empty() {
            truncate_last_segment(&mut right, width);
        }
    }

    StatusBarText {
        left: join_segments(&left),
        right: join_segments(&right),
    }
}

fn remove_lowest_priority_right(
    segments: &mut Vec<StatusBarSegment>,
    include_primary: bool,
) -> bool {
    let candidate = segments
        .iter()
        .enumerate()
        .filter(|(_, segment)| include_primary || segment.priority > 0)
        .max_by_key(|(_, segment)| segment.priority)
        .map(|(idx, _)| idx);
    if let Some(idx) = candidate {
        segments.remove(idx);
        true
    } else {
        false
    }
}

fn remove_left_secondary(segments: &mut Vec<StatusBarSegment>) -> bool {
    if segments.len() <= 1 {
        return false;
    }
    let candidate = segments
        .iter()
        .enumerate()
        .skip(1)
        .max_by_key(|(_, segment)| segment.priority)
        .map(|(idx, _)| idx);
    if let Some(idx) = candidate {
        segments.remove(idx);
        true
    } else {
        false
    }
}

fn total_width(left: &[StatusBarSegment], right: &[StatusBarSegment], min_gap: usize) -> usize {
    let left_width = joined_width(left);
    let right_width = joined_width(right);
    let gap = if left_width > 0 && right_width > 0 {
        min_gap
    } else {
        0
    };
    left_width + gap + right_width
}

fn join_segments(segments: &[StatusBarSegment]) -> String {
    segments
        .iter()
        .map(|segment| segment.text.as_str())
        .collect::<Vec<_>>()
        .join(" · ")
}

fn joined_width(segments: &[StatusBarSegment]) -> usize {
    UnicodeWidthStr::width(join_segments(segments).as_str())
}

fn truncate_last_segment(segments: &mut [StatusBarSegment], max_width: usize) {
    let Some(last) = segments.last_mut() else {
        return;
    };
    last.text = truncate_to_width(last.text.as_str(), max_width);
}

fn truncate_to_width(text: &str, max_width: usize) -> String {
    if UnicodeWidthStr::width(text) <= max_width {
        return text.to_string();
    }
    if max_width == 0 {
        return String::new();
    }

    let ellipsis = "...";
    let ellipsis_width = UnicodeWidthStr::width(ellipsis);
    if max_width <= ellipsis_width {
        let mut out = String::new();
        let mut used = 0usize;
        for ch in text.chars() {
            let ch_width = UnicodeWidthChar::width(ch).unwrap_or(0);
            if used + ch_width > max_width {
                break;
            }
            out.push(ch);
            used += ch_width;
        }
        return out;
    }

    let target = max_width.saturating_sub(ellipsis_width);
    let mut out = String::new();
    let mut used = 0usize;
    for ch in text.chars() {
        let ch_width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + ch_width > target {
            break;
        }
        out.push(ch);
        used += ch_width;
    }
    out.push_str(ellipsis);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Confirm;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui_vi::ViEditor;

    #[test]
    fn profile_selection_uses_configured_breakpoints() {
        let cfg = UiStatusBarConfig::default();

        assert_eq!(profile_for_width(50, &cfg), StatusBarProfile::Compact);
        assert_eq!(profile_for_width(79, &cfg), StatusBarProfile::Compact);
        assert_eq!(profile_for_width(80, &cfg), StatusBarProfile::Medium);
        assert_eq!(profile_for_width(119, &cfg), StatusBarProfile::Medium);
        assert_eq!(profile_for_width(120, &cfg), StatusBarProfile::Wide);
    }

    #[test]
    fn auth_pages_only_show_shortcuts() {
        let state = AppState::default();
        let keymap = KeymapConfig::default();
        let text = status_bar_text(
            &state,
            200,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                status: "登录失败",
                tag_search_active: false,
            },
        );

        assert!(text.left.contains("Enter 提交"));
        assert!(
            text.left
                .contains(&keymap.screen.login.go_register.display())
        );
        assert!(text.left.contains("注册"));
        assert!(!text.left.contains("登录失败"));
        assert!(text.right.is_empty());
    }

    #[test]
    fn register_page_uses_register_shortcuts_only() {
        let mut state = AppState::default();
        state.global.screen = Screen::Register;
        let keymap = KeymapConfig::default();
        let text = status_bar_text(
            &state,
            200,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                status: "注册失败",
                tag_search_active: false,
            },
        );

        assert!(text.left.contains("Enter 提交"));
        assert!(
            text.left
                .contains(&keymap.screen.register.back_to_login.display())
        );
        assert!(text.left.contains("返回登录"));
        assert!(!text.left.contains("注册失败"));
        assert!(text.right.is_empty());
    }

    #[test]
    fn overlay_state_renders_empty_text() {
        let mut state = AppState::default();
        state.global.overlays.push_confirm(Confirm::DiscardEditor);
        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                status: "已取消",
                tag_search_active: false,
            },
        );

        assert_eq!(text, StatusBarText::default());
    }

    #[test]
    fn main_screen_shows_status_without_redundant_context() {
        let mut state = AppState::default();
        state.global.screen = Screen::Main;
        state.main.focus = Focus::Memos;
        state.main.selected_tag = "docs/search".to_string();
        state.main.selected_memo_row = Some(1);
        state.main.memo_ids_all = vec![1, 2, 3, 4];

        let text = status_bar_text(
            &state,
            140,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                status: "已刷新",
                tag_search_active: false,
            },
        );

        assert_eq!(text.left, "已刷新");
        assert!(text.right.contains("预览"));
        assert!(text.right.contains("新建"));
        assert!(!text.left.contains("主界面"));
        assert!(!text.left.contains("docs/search"));
        assert!(!text.left.contains("(2/4)"));
        assert!(!text.right.contains("docs/search"));
        assert!(!text.right.contains("(2/4)"));
    }

    #[test]
    fn main_tag_search_switches_to_search_shortcuts() {
        let mut state = AppState::default();
        state.global.screen = Screen::Main;
        state.main.focus = Focus::Tags;

        let text = status_bar_text(
            &state,
            100,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                status: "选择标签",
                tag_search_active: true,
            },
        );

        assert_eq!(text.left, "选择标签");
        assert!(text.right.contains("Enter 选中"));
        assert!(text.right.contains("Esc 取消搜索"));
        assert!(!text.right.contains("命令"));
    }

    #[test]
    fn editor_keeps_mode_and_cursor() {
        let mut state = AppState::default();
        state.global.screen = Screen::Editor;
        state.editor.vim = ViEditor::from_text("a");
        state
            .editor
            .vim
            .handle_key(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE).into());
        assert_eq!(state.editor.vim.mode(), ViMode::Insert);
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                status: "新建笔记",
                tag_search_active: false,
            },
        );

        assert!(text.left.contains("INSERT"));
        assert!(text.left.contains("Ln 1 Col"));
        assert!(text.right.contains(&keymap.global.open_palette.display()));
        assert!(text.right.contains("命令"));
    }

    #[test]
    fn editor_cmdline_mode_shows_cmdline_on_left() {
        let mut state = AppState::default();
        state.global.screen = Screen::Editor;
        state.editor.vim = ViEditor::from_text("a");
        state
            .editor
            .vim
            .handle_key(KeyEvent::new(KeyCode::Char(':'), KeyModifiers::SHIFT).into());
        state
            .editor
            .vim
            .handle_key(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::NONE).into());

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                status: "编辑笔记",
                tag_search_active: false,
            },
        );

        assert!(text.left.contains("COMMAND"));
        assert!(text.left.contains(":w"));
    }

    #[test]
    fn editor_emphasized_status_replaces_shortcuts() {
        let mut state = AppState::default();
        state.global.screen = Screen::Editor;
        state.editor.vim = ViEditor::from_text("a");

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                status: "保存中...",
                tag_search_active: false,
            },
        );

        assert_eq!(text.right, "保存中...");
    }

    #[test]
    fn fit_drops_right_segments_before_truncating_primary_left_segment() {
        let segments = vec![
            segment(
                "这是一个非常长的状态消息，需要最后才被截断",
                StatusBarLane::Left,
                0,
                StatusBarProfile::Compact,
            ),
            segment(
                "Ctrl+P 命令",
                StatusBarLane::Right,
                1,
                StatusBarProfile::Compact,
            ),
            segment("? 帮助", StatusBarLane::Right, 2, StatusBarProfile::Compact),
        ];

        let text = fit_segments(24, 2, segments);

        assert!(text.right.is_empty());
        assert!(text.left.ends_with("..."));
        assert!(UnicodeWidthStr::width(text.left.as_str()) <= 24);
    }

    #[test]
    fn fit_never_overflows_or_wraps() {
        let mut state = AppState::default();
        state.global.screen = Screen::Main;
        state.main.focus = Focus::Memos;

        let text = status_bar_text(
            &state,
            20,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                status: "这是一个很长很长的状态文本",
                tag_search_active: false,
            },
        );

        let total = UnicodeWidthStr::width(text.left.as_str())
            + UnicodeWidthStr::width(text.right.as_str())
            + if !text.left.is_empty() && !text.right.is_empty() {
                UiStatusBarConfig::default().min_gap as usize
            } else {
                0
            };
        assert!(total <= 20);
        assert!(!text.left.contains('\n'));
        assert!(!text.right.contains('\n'));
    }
}
