// 状态栏展示规则以 ../../../docs/status-bar-spec.md 为准。
// 以后修改状态栏信息展示时，先修订规范文档，再修改本文件与相关测试。

use ratatui::{
    layout::{Alignment, Rect},
    prelude::Frame,
    style::{Color, Style},
    widgets::Paragraph,
};
use ratatui_vi::ViMode;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::{AppState, Focus, Overlay, Screen};
use crate::config::{KeymapConfig, UiConfig, UiStatusBarConfig};
use crate::keymap::KeyBindings;
use crate::model::MemoId;

use super::tag_view;

pub(crate) struct StatusBarProps {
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

type StatusBarText = String;

const PRIORITY_HELP: u8 = 0;
const PRIORITY_EXIT: u8 = 1;
const PRIORITY_PANEL_NAV: u8 = 2;
const SEGMENT_SEPARATOR: &str = " · ";
// Shortcut priority policy: see `weimo-cli/docs/shortcut-priority.md`.

pub(crate) fn draw(
    f: &mut Frame<'_>,
    state: &AppState,
    area: Rect,
    ui: &UiConfig,
    keymap: &KeymapConfig,
    props: StatusBarProps,
) {
    let style = Style::default().fg(Color::Black).bg(Color::LightCyan);
    let text = status_bar_text(state, area.width, &ui.status_bar, keymap, props);
    f.render_widget(
        Paragraph::new("").style(style).alignment(Alignment::Left),
        area,
    );
    if text.is_empty() {
        return;
    }
    f.render_widget(
        Paragraph::new(text).style(style).alignment(Alignment::Left),
        area,
    );
}

fn status_bar_text(
    state: &AppState,
    width: u16,
    cfg: &UiStatusBarConfig,
    keymap: &KeymapConfig,
    props: StatusBarProps,
) -> StatusBarText {
    if width == 0 {
        return StatusBarText::default();
    }
    if matches!(
        state.global.overlays.top(),
        Some(Overlay::Confirm(_) | Overlay::Palette(_))
    ) {
        return StatusBarText::default();
    }

    let profile = profile_for_width(width, cfg);
    let mut segments = if matches!(state.global.overlays.top(), Some(Overlay::Help(_))) {
        help_overlay_segments(keymap)
    } else {
        segments_for_state(state, keymap, props)
    };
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
    props: StatusBarProps,
) -> Vec<StatusBarSegment> {
    if let Some(Overlay::MemoPreview(overlay)) = state.global.overlays.top() {
        let mut segments = vec![segment(
            "预览",
            StatusBarLane::Left,
            0,
            StatusBarProfile::Compact,
        )];
        segments.extend(preview_segments(state, keymap, overlay.memo_id));
        return segments;
    }

    if matches!(state.global.overlays.top(), Some(Overlay::TagPicker(_))) {
        let mut segments = vec![segment(
            tag_view::status_label(),
            StatusBarLane::Left,
            0,
            StatusBarProfile::Compact,
        )];
        segments.extend(tag_picker_segments(keymap, props));
        return segments;
    }

    let mut segments = left_segments_for_state(state);

    let right_segments = match state.global.screen {
        Screen::Login => login_segments(keymap),
        Screen::Register => register_segments(keymap),
        Screen::Workspace => main_segments(state, keymap, props),
        Screen::Editor => editor_segments(state, keymap),
    };
    segments.extend(right_segments);
    segments
}

fn help_overlay_segments(keymap: &KeymapConfig) -> Vec<StatusBarSegment> {
    vec![
        segment("帮助", StatusBarLane::Left, 0, StatusBarProfile::Compact),
        segment(
            help_close_shortcut(keymap),
            StatusBarLane::Right,
            PRIORITY_EXIT,
            StatusBarProfile::Compact,
        ),
        segment(
            paired_binding_groups(
                &keymap.overlay.help.scroll_up,
                &keymap.overlay.help.scroll_down,
                "滚动",
            ),
            StatusBarLane::Right,
            2,
            StatusBarProfile::Compact,
        ),
        segment(
            paired_binding_groups(
                &keymap.overlay.help.page_up,
                &keymap.overlay.help.page_down,
                "翻页",
            ),
            StatusBarLane::Right,
            3,
            StatusBarProfile::Medium,
        ),
        segment(
            paired_binding_groups(
                &keymap.overlay.help.scroll_top,
                &keymap.overlay.help.scroll_bottom,
                "顶/底",
            ),
            StatusBarLane::Right,
            4,
            StatusBarProfile::Wide,
        ),
    ]
}

fn left_segments_for_state(state: &AppState) -> Vec<StatusBarSegment> {
    if let Some(cmdline) = editor_cmdline_segment(state) {
        return vec![cmdline];
    }

    let mut segments = vec![segment(
        current_view_label(state),
        StatusBarLane::Left,
        0,
        StatusBarProfile::Compact,
    )];

    if state.global.screen == Screen::Editor {
        segments.extend(editor_info_segments(state));
    }

    segments
}

fn editor_cmdline_segment(state: &AppState) -> Option<StatusBarSegment> {
    if state.global.screen != Screen::Editor || state.editor.vim.mode() != ViMode::Cmdline {
        return None;
    }

    let prefix = state.editor.vim.cmdline_prefix()?;
    Some(segment(
        format!("{prefix}{}", state.editor.vim.cmdline()),
        StatusBarLane::Left,
        0,
        StatusBarProfile::Compact,
    ))
}

fn tag_picker_segments(keymap: &KeymapConfig, props: StatusBarProps) -> Vec<StatusBarSegment> {
    if props.tag_search_active {
        vec![
            segment(
                shortcut(&keymap.global.toggle_help, "帮助"),
                StatusBarLane::Right,
                PRIORITY_HELP,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::cancel_search_label(),
                StatusBarLane::Right,
                PRIORITY_EXIT,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::activate_label(true),
                StatusBarLane::Right,
                2,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::move_label(),
                StatusBarLane::Right,
                3,
                StatusBarProfile::Medium,
            ),
        ]
    } else {
        vec![
            segment(
                shortcut(&keymap.global.toggle_help, "帮助"),
                StatusBarLane::Right,
                PRIORITY_HELP,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::close_overlay_label(),
                StatusBarLane::Right,
                PRIORITY_EXIT,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::activate_label(false),
                StatusBarLane::Right,
                2,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::search_label(),
                StatusBarLane::Right,
                3,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::move_label(),
                StatusBarLane::Right,
                4,
                StatusBarProfile::Medium,
            ),
        ]
    }
}

fn focus_memos_shortcut(keymap: &KeymapConfig) -> Option<String> {
    if !keymap.screen.main.focus_memos.is_empty() {
        return Some(shortcut(&keymap.screen.main.focus_memos, "返回笔记"));
    }
    None
}

fn current_view_label(state: &AppState) -> &'static str {
    match state.global.screen {
        Screen::Login => "登录",
        Screen::Register => "注册",
        Screen::Workspace => match state.main.focus {
            Focus::Sidebar => "标签",
            Focus::MemoList => "笔记",
        },
        Screen::Editor => "编辑器",
    }
}

fn preview_segments(
    state: &AppState,
    keymap: &KeymapConfig,
    memo_id: MemoId,
) -> Vec<StatusBarSegment> {
    let mut segments = vec![
        segment(
            shortcut(&keymap.global.toggle_help, "帮助"),
            StatusBarLane::Right,
            PRIORITY_HELP,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.overlay.memo_preview.close, "关闭"),
            StatusBarLane::Right,
            PRIORITY_EXIT,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.overlay.memo_preview.fullscreen, "全屏"),
            StatusBarLane::Right,
            2,
            StatusBarProfile::Compact,
        ),
    ];

    if let Some(nav) = preview_prev_next_segment(state, keymap, memo_id) {
        segments.push(segment(
            nav,
            StatusBarLane::Right,
            3,
            StatusBarProfile::Compact,
        ));
    }

    segments.push(segment(
        paired_shortcut(
            &keymap.overlay.memo_preview.scroll_up,
            &keymap.overlay.memo_preview.scroll_down,
            "滚动",
        ),
        StatusBarLane::Right,
        4,
        StatusBarProfile::Medium,
    ));
    segments.push(segment(
        paired_shortcut(
            &keymap.overlay.memo_preview.page_up,
            &keymap.overlay.memo_preview.page_down,
            "翻页",
        ),
        StatusBarLane::Right,
        5,
        StatusBarProfile::Wide,
    ));
    segments.push(segment(
        paired_shortcut(
            &keymap.overlay.memo_preview.jump_top,
            &keymap.overlay.memo_preview.jump_last_loaded,
            "首/末篇",
        ),
        StatusBarLane::Right,
        6,
        StatusBarProfile::Wide,
    ));
    segments.push(segment(
        shortcut(&keymap.overlay.memo_preview.edit_memo, "编辑"),
        StatusBarLane::Right,
        7,
        StatusBarProfile::Wide,
    ));
    segments.push(segment(
        shortcut(&keymap.overlay.memo_preview.delete_memo, "删除"),
        StatusBarLane::Right,
        8,
        StatusBarProfile::Wide,
    ));
    segments.push(segment(
        shortcut(&keymap.overlay.memo_preview.refresh, "刷新"),
        StatusBarLane::Right,
        9,
        StatusBarProfile::Wide,
    ));
    segments
}

fn preview_prev_next_segment(
    state: &AppState,
    keymap: &KeymapConfig,
    memo_id: MemoId,
) -> Option<String> {
    let idx = state
        .main
        .memo_ids_all
        .iter()
        .position(|&id| id == memo_id)?;
    let total = state.main.memo_ids_all.len();
    let has_prev = idx > 0;
    let has_next = idx + 1 < total;
    match (has_prev, has_next) {
        (true, true) => Some(paired_shortcut(
            &keymap.overlay.memo_preview.prev_memo,
            &keymap.overlay.memo_preview.next_memo,
            "切换",
        )),
        (true, false) => Some(shortcut(&keymap.overlay.memo_preview.prev_memo, "上一篇")),
        (false, true) => Some(shortcut(&keymap.overlay.memo_preview.next_memo, "下一篇")),
        (false, false) => None,
    }
}

fn login_segments(keymap: &KeymapConfig) -> Vec<StatusBarSegment> {
    vec![
        segment(
            shortcut(&keymap.global.toggle_help, "帮助"),
            StatusBarLane::Right,
            PRIORITY_HELP,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.screen.login.submit, "提交"),
            StatusBarLane::Right,
            2,
            StatusBarProfile::Compact,
        ),
        segment(
            format!(
                "{}/{} 切换",
                keymap.screen.login.focus_next.display(),
                keymap.screen.login.focus_prev.display()
            ),
            StatusBarLane::Right,
            3,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.screen.login.go_register, "注册"),
            StatusBarLane::Right,
            4,
            StatusBarProfile::Medium,
        ),
        segment(
            shortcut(&keymap.screen.login.clear_session, "清会话"),
            StatusBarLane::Right,
            5,
            StatusBarProfile::Medium,
        ),
        segment(
            shortcut(&keymap.global.open_palette, "命令"),
            StatusBarLane::Right,
            6,
            StatusBarProfile::Wide,
        ),
    ]
}

fn register_segments(keymap: &KeymapConfig) -> Vec<StatusBarSegment> {
    vec![
        segment(
            shortcut(&keymap.global.toggle_help, "帮助"),
            StatusBarLane::Right,
            PRIORITY_HELP,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.screen.register.back_to_login, "返回登录"),
            StatusBarLane::Right,
            PRIORITY_EXIT,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.screen.register.submit, "提交"),
            StatusBarLane::Right,
            2,
            StatusBarProfile::Compact,
        ),
        segment(
            format!(
                "{}/{} 切换",
                keymap.screen.register.focus_next.display(),
                keymap.screen.register.focus_prev.display()
            ),
            StatusBarLane::Right,
            3,
            StatusBarProfile::Compact,
        ),
        segment(
            shortcut(&keymap.global.open_palette, "命令"),
            StatusBarLane::Right,
            4,
            StatusBarProfile::Wide,
        ),
    ]
}

fn main_segments(
    state: &AppState,
    keymap: &KeymapConfig,
    props: StatusBarProps,
) -> Vec<StatusBarSegment> {
    match state.main.focus {
        Focus::Sidebar if props.tag_search_active => vec![
            segment(
                shortcut(&keymap.global.toggle_help, "帮助"),
                StatusBarLane::Right,
                PRIORITY_HELP,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::cancel_search_label(),
                StatusBarLane::Right,
                PRIORITY_EXIT,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::activate_label(true),
                StatusBarLane::Right,
                2,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::move_label(),
                StatusBarLane::Right,
                3,
                StatusBarProfile::Medium,
            ),
        ],
        Focus::Sidebar => vec![
            segment(
                shortcut(&keymap.global.toggle_help, "帮助"),
                StatusBarLane::Right,
                PRIORITY_HELP,
                StatusBarProfile::Compact,
            ),
            segment(
                shortcut(&keymap.screen.main.quit, "退出"),
                StatusBarLane::Right,
                PRIORITY_EXIT,
                StatusBarProfile::Compact,
            ),
            segment(
                focus_memos_shortcut(keymap).unwrap_or_else(|| "Esc 返回笔记".to_string()),
                StatusBarLane::Right,
                PRIORITY_PANEL_NAV,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::activate_label(false),
                StatusBarLane::Right,
                3,
                StatusBarProfile::Compact,
            ),
            segment(
                tag_view::search_label(),
                StatusBarLane::Right,
                4,
                StatusBarProfile::Compact,
            ),
            segment(
                shortcut(&keymap.global.open_palette, "命令"),
                StatusBarLane::Right,
                5,
                StatusBarProfile::Medium,
            ),
        ],
        Focus::MemoList => {
            let mut segments = vec![
                segment(
                    shortcut(&keymap.global.toggle_help, "帮助"),
                    StatusBarLane::Right,
                    PRIORITY_HELP,
                    StatusBarProfile::Compact,
                ),
                segment(
                    shortcut(&keymap.screen.main.quit, "退出"),
                    StatusBarLane::Right,
                    PRIORITY_EXIT,
                    StatusBarProfile::Compact,
                ),
                segment(
                    shortcut(&keymap.screen.main.select_tag, "标签"),
                    StatusBarLane::Right,
                    PRIORITY_PANEL_NAV,
                    StatusBarProfile::Compact,
                ),
                segment(
                    shortcut(&keymap.main.memos.open_preview, "预览"),
                    StatusBarLane::Right,
                    3,
                    StatusBarProfile::Compact,
                ),
                segment(
                    shortcut(&keymap.screen.main.new_memo, "新建"),
                    StatusBarLane::Right,
                    4,
                    StatusBarProfile::Compact,
                ),
                segment(
                    shortcut(&keymap.screen.main.edit_memo, "编辑"),
                    StatusBarLane::Right,
                    5,
                    StatusBarProfile::Medium,
                ),
                segment(
                    shortcut(&keymap.screen.main.delete_memo, "删除"),
                    StatusBarLane::Right,
                    6,
                    StatusBarProfile::Medium,
                ),
                segment(
                    shortcut(&keymap.screen.main.refresh, "刷新"),
                    StatusBarLane::Right,
                    7,
                    StatusBarProfile::Wide,
                ),
                segment(
                    shortcut(&keymap.global.open_palette, "命令"),
                    StatusBarLane::Right,
                    8,
                    StatusBarProfile::Wide,
                ),
            ];
            if !keymap.main.memos.focus_tags.is_empty() {
                segments.push(segment(
                    shortcut(&keymap.main.memos.focus_tags, "返回标签"),
                    StatusBarLane::Right,
                    9,
                    StatusBarProfile::Medium,
                ));
            }
            segments
        }
    }
}

fn editor_segments(state: &AppState, keymap: &KeymapConfig) -> Vec<StatusBarSegment> {
    let mut segments = Vec::new();
    segments.push(segment(
        shortcut(&keymap.global.toggle_help, "帮助"),
        StatusBarLane::Right,
        PRIORITY_HELP,
        StatusBarProfile::Compact,
    ));
    segments.push(segment(
        editor_escape_shortcut(state, keymap),
        StatusBarLane::Right,
        PRIORITY_EXIT,
        StatusBarProfile::Compact,
    ));
    segments.push(segment(
        shortcut(&keymap.global.open_palette, "命令"),
        StatusBarLane::Right,
        3,
        StatusBarProfile::Medium,
    ));
    segments
}

fn editor_info_segments(state: &AppState) -> Vec<StatusBarSegment> {
    vec![
        segment(
            editor_mode_label(state.editor.vim.mode()),
            StatusBarLane::Left,
            1,
            StatusBarProfile::Compact,
        ),
        segment(
            editor_cursor_label(state),
            StatusBarLane::Left,
            2,
            StatusBarProfile::Compact,
        ),
    ]
}

fn editor_mode_label(mode: ViMode) -> &'static str {
    match mode {
        ViMode::Normal => "普通",
        ViMode::Insert => "插入",
        ViMode::Cmdline => "命令行",
        ViMode::VisualLine => "可视行",
        ViMode::VisualChar => "可视",
    }
}

fn editor_cursor_label(state: &AppState) -> String {
    let (row, col) = state.editor.vim.buffer().cursor();
    format!("行 {}, 列 {}", row.saturating_add(1), col.saturating_add(1))
}

fn editor_escape_shortcut(state: &AppState, keymap: &KeymapConfig) -> String {
    match state.editor.vim.mode() {
        ViMode::Normal => shortcut(&keymap.screen.editor.exit_editor_normal, "退出编辑"),
        ViMode::Insert => "Esc 返回普通".to_string(),
        ViMode::Cmdline => "Esc 取消命令".to_string(),
        ViMode::VisualLine | ViMode::VisualChar => "Esc 退出可视".to_string(),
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

fn shortcut(bindings: &KeyBindings, label: &str) -> String {
    format!("{} {}", bindings.display(), label)
}

fn paired_shortcut(left: &KeyBindings, right: &KeyBindings, label: &str) -> String {
    format!("{}/{} {}", left.display(), right.display(), label)
}

fn help_close_shortcut(keymap: &KeymapConfig) -> String {
    format!(
        "{}/{} 关闭",
        keymap.overlay.help.close.display(),
        keymap.global.toggle_help.display()
    )
}

fn paired_binding_groups(left: &KeyBindings, right: &KeyBindings, label: &str) -> String {
    format!(
        "{}/{} {}",
        grouped_bindings_display(left),
        grouped_bindings_display(right),
        label
    )
}

fn grouped_bindings_display(bindings: &KeyBindings) -> String {
    let display = bindings.display();
    if display.contains(" / ") {
        format!("({display})")
    } else {
        display
    }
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
        if truncate_left_to_fit(&mut left, &right, width, min_gap) {
            break;
        }
        if remove_lowest_priority_right(&mut right, true) {
            continue;
        }
        break;
    }

    if total_width(&left, &right, min_gap) > width {
        if !truncate_left_to_fit(&mut left, &right, width, min_gap) && !right.is_empty() {
            truncate_right_to_fit(&left, &mut right, width, min_gap);
        }
    }

    join_lanes(&left, &right, min_gap)
}

fn truncate_left_to_fit(
    left: &mut [StatusBarSegment],
    right: &[StatusBarSegment],
    width: usize,
    min_gap: usize,
) -> bool {
    if left.is_empty() {
        return false;
    }
    let available_left = available_left_width(right, width, min_gap);
    truncate_last_segment(left, available_left);
    total_width(left, right, min_gap) <= width
}

fn truncate_right_to_fit(
    left: &[StatusBarSegment],
    right: &mut [StatusBarSegment],
    width: usize,
    min_gap: usize,
) {
    let available_right = available_right_width(left, width, min_gap);
    truncate_last_segment(right, available_right);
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
        .join(SEGMENT_SEPARATOR)
}

fn join_lanes(left: &[StatusBarSegment], right: &[StatusBarSegment], min_gap: usize) -> String {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => String::new(),
        (false, true) => join_segments(left),
        (true, false) => join_segments(right),
        (false, false) => format!(
            "{}{}{}",
            join_segments(left),
            " ".repeat(min_gap),
            join_segments(right)
        ),
    }
}

fn joined_width(segments: &[StatusBarSegment]) -> usize {
    UnicodeWidthStr::width(join_segments(segments).as_str())
}

fn available_left_width(right: &[StatusBarSegment], width: usize, min_gap: usize) -> usize {
    let right_width = joined_width(right);
    let gap = if !right.is_empty() { min_gap } else { 0 };
    width.saturating_sub(right_width + gap)
}

fn available_right_width(left: &[StatusBarSegment], width: usize, min_gap: usize) -> usize {
    let left_width = joined_width(left);
    let gap = if !left.is_empty() { min_gap } else { 0 };
    width.saturating_sub(left_width + gap)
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

    fn parts(text: &str) -> Vec<&str> {
        if text.is_empty() {
            Vec::new()
        } else {
            text.split(SEGMENT_SEPARATOR).collect()
        }
    }

    fn split_lanes<'a>(text: &'a str) -> (&'a str, &'a str) {
        let gap = " ".repeat(UiStatusBarConfig::default().min_gap as usize);
        text.split_once(gap.as_str()).unwrap_or((text, ""))
    }

    fn left_text(text: &str) -> &str {
        split_lanes(text).0
    }

    fn right_text(text: &str) -> &str {
        split_lanes(text).1
    }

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
    fn auth_pages_left_only_show_current_view() {
        let state = AppState::default();
        let keymap = KeymapConfig::default();
        let text = status_bar_text(
            &state,
            200,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "登录");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert!(text.contains("Enter 提交"));
        assert!(text.contains(&keymap.screen.login.go_register.display()));
        assert!(text.contains("注册"));
    }

    #[test]
    fn register_page_left_only_shows_current_view() {
        let mut state = AppState::default();
        state.global.screen = Screen::Register;
        let keymap = KeymapConfig::default();
        let text = status_bar_text(
            &state,
            200,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "注册");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert_eq!(
            parts.get(1).copied(),
            Some(shortcut(&keymap.screen.register.back_to_login, "返回登录").as_str())
        );
        assert!(text.contains("Enter 提交"));
        assert!(text.contains(&keymap.screen.register.back_to_login.display()));
        assert!(text.contains("返回登录"));
    }

    #[test]
    fn confirm_overlay_renders_empty_text() {
        let mut state = AppState::default();
        state.global.overlays.push_confirm(Confirm::DiscardEditor);
        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                tag_search_active: false,
            },
        );

        assert_eq!(text, StatusBarText::default());
    }

    #[test]
    fn help_overlay_uses_help_status_bar() {
        let mut state = AppState::default();
        state.global.overlays.push_help();
        let keymap = KeymapConfig::default();
        let expected_scroll = paired_binding_groups(
            &keymap.overlay.help.scroll_up,
            &keymap.overlay.help.scroll_down,
            "滚动",
        );
        let expected_page = paired_binding_groups(
            &keymap.overlay.help.page_up,
            &keymap.overlay.help.page_down,
            "翻页",
        );
        let expected_edge = paired_binding_groups(
            &keymap.overlay.help.scroll_top,
            &keymap.overlay.help.scroll_bottom,
            "顶/底",
        );

        let text = status_bar_text(
            &state,
            200,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "帮助");
        assert_eq!(parts.first().copied(), Some("Esc/Ctrl+h 关闭"));
        assert_eq!(parts.get(1).copied(), Some(expected_scroll.as_str()));
        assert_eq!(parts.get(2).copied(), Some(expected_page.as_str()));
        assert_eq!(parts.get(3).copied(), Some(expected_edge.as_str()));
    }

    #[test]
    fn help_overlay_compact_width_keeps_close_then_scroll() {
        let mut state = AppState::default();
        state.global.overlays.push_help();
        let keymap = KeymapConfig::default();
        let expected_scroll = paired_binding_groups(
            &keymap.overlay.help.scroll_up,
            &keymap.overlay.help.scroll_down,
            "滚动",
        );

        let text = status_bar_text(
            &state,
            48,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "帮助");
        assert_eq!(parts.first().copied(), Some("Esc/Ctrl+h 关闭"));
        assert_eq!(parts.get(1).copied(), Some(expected_scroll.as_str()));
    }

    #[test]
    fn tag_picker_overlay_uses_tag_picker_status_bar() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;
        state.global.overlays.open_tag_picker();
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        assert_eq!(left_text(text.as_str()), "标签");
        assert!(text.contains(&shortcut(&keymap.global.toggle_help, "帮助")));
        assert!(text.contains("Esc 关闭"));
        assert!(text.contains("Enter 选择标签"));
        assert!(text.contains("/ 搜索"));
    }

    #[test]
    fn tag_picker_search_uses_search_status_bar() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;
        state.global.overlays.open_tag_picker();

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                tag_search_active: true,
            },
        );

        assert_eq!(left_text(text.as_str()), "标签");
        assert!(text.contains("Esc 取消搜索"));
        assert!(text.contains("Enter 选中"));
        assert!(text.contains("↑↓ 切换"));
    }

    #[test]
    fn preview_overlay_uses_preview_status_bar() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.memo_ids_all = vec![1, 2, 3];
        state.global.overlays.open_memo_preview(2);
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            200,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        assert_eq!(left_text(text.as_str()), "预览");
        assert!(text.contains(&shortcut(&keymap.global.toggle_help, "帮助")));
        assert!(text.contains(&shortcut(&keymap.overlay.memo_preview.close, "关闭")));
        assert!(text.contains(&shortcut(&keymap.overlay.memo_preview.fullscreen, "全屏")));
        assert!(text.contains(&paired_shortcut(
            &keymap.overlay.memo_preview.prev_memo,
            &keymap.overlay.memo_preview.next_memo,
            "切换"
        )));
    }

    #[test]
    fn preview_overlay_compact_width_keeps_help_and_close() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.memo_ids_all = vec![1, 2, 3];
        state.global.overlays.open_memo_preview(2);
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            28,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert_eq!(
            parts.get(1).copied(),
            Some(shortcut(&keymap.overlay.memo_preview.close, "关闭").as_str())
        );
    }

    #[test]
    fn main_screen_left_only_shows_current_view() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;
        state.main.selected_tag = "docs/search".to_string();
        state.main.selected_memo_row = Some(1);
        state.main.memo_ids_all = vec![1, 2, 3, 4];

        let text = status_bar_text(
            &state,
            140,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                tag_search_active: false,
            },
        );

        assert_eq!(left_text(text.as_str()), "笔记");
        assert!(text.contains("预览"));
        assert!(text.contains("新建"));
        assert!(!text.contains("docs/search"));
        assert!(!text.contains("(2/4)"));
    }

    #[test]
    fn main_memos_status_bar_uses_t_for_tags_by_default() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            140,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        assert!(text.contains(&shortcut(&keymap.screen.main.select_tag, "标签")));
        assert!(!text.contains("返回标签"));
    }

    #[test]
    fn main_tags_show_quit_as_second_priority_shortcut() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::Sidebar;
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "标签");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert_eq!(
            parts.get(1).copied(),
            Some(shortcut(&keymap.screen.main.quit, "退出").as_str())
        );
        assert_eq!(
            parts.get(2).copied(),
            Some(focus_memos_shortcut(&keymap).unwrap().as_str())
        );
    }

    #[test]
    fn main_memos_show_panel_nav_as_third_priority_shortcut() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "笔记");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert_eq!(
            parts.get(1).copied(),
            Some(shortcut(&keymap.screen.main.quit, "退出").as_str())
        );
        assert_eq!(
            parts.get(2).copied(),
            Some(shortcut(&keymap.screen.main.select_tag, "标签").as_str())
        );
    }

    #[test]
    fn main_tag_search_keeps_current_view_on_left() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::Sidebar;

        let text = status_bar_text(
            &state,
            100,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                tag_search_active: true,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "标签");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&KeymapConfig::default().global.toggle_help, "帮助").as_str())
        );
        assert_eq!(parts.get(1).copied(), Some("Esc 取消搜索"));
        assert!(text.contains("Esc 取消搜索"));
        assert!(text.contains("Enter 选中"));
    }

    #[test]
    fn editor_left_shows_mode_and_cursor() {
        let mut state = AppState::default();
        state.global.screen = Screen::Editor;
        state.editor.vim = ViEditor::from_text("a");
        state
            .editor
            .vim
            .handle_key(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE).into());
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "编辑器 · 插入 · 行 1, 列 2");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert_eq!(parts.get(1).copied(), Some("Esc 返回普通"));
        assert!(text.contains(&keymap.global.open_palette.display()));
        assert!(text.contains("命令"));
    }

    #[test]
    fn editor_normal_shows_exit_as_second_priority_shortcut() {
        let mut state = AppState::default();
        state.global.screen = Screen::Editor;
        state.editor.vim = ViEditor::from_text("a");
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert_eq!(
            parts.get(1).copied(),
            Some(shortcut(&keymap.screen.editor.exit_editor_normal, "退出编辑").as_str())
        );
    }

    #[test]
    fn editor_left_shows_cmdline_input_in_cmdline_mode() {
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
                tag_search_active: false,
            },
        );

        assert_eq!(left_text(text.as_str()), ":w");
        assert!(!text.contains("编辑器"));
        assert!(!text.contains("命令行"));
        assert!(!text.contains("行 1, 列 2"));
    }

    #[test]
    fn status_text_no_longer_affects_status_bar() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;

        let first = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                tag_search_active: false,
            },
        );
        let second = status_bar_text(
            &state,
            120,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                tag_search_active: false,
            },
        );

        assert_eq!(first, second);
        assert_eq!(left_text(first.as_str()), "笔记");
    }

    #[test]
    fn fit_drops_lower_priority_right_segments_before_help() {
        let segments = vec![
            segment(
                "当前界面名称非常非常长，需要最后才被截断",
                StatusBarLane::Left,
                0,
                StatusBarProfile::Compact,
            ),
            segment(
                "Ctrl+h 帮助",
                StatusBarLane::Right,
                PRIORITY_HELP,
                StatusBarProfile::Compact,
            ),
            segment(
                "Esc 返回",
                StatusBarLane::Right,
                PRIORITY_EXIT,
                StatusBarProfile::Compact,
            ),
            segment(
                "Ctrl+P 命令",
                StatusBarLane::Right,
                3,
                StatusBarProfile::Compact,
            ),
        ];

        let text = fit_segments(24, 2, segments);

        assert!(text.contains("Ctrl+h 帮助"));
        assert!(!text.contains("Ctrl+P 命令"));
        assert!(text.contains("..."));
        assert!(UnicodeWidthStr::width(text.as_str()) <= 24);
    }

    #[test]
    fn main_memos_tight_width_keeps_help() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            28,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "笔记");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert!(!text.contains("预览"));
    }

    #[test]
    fn main_memos_medium_width_keeps_help_then_quit() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;
        let keymap = KeymapConfig::default();

        let text = status_bar_text(
            &state,
            40,
            &UiStatusBarConfig::default(),
            &keymap,
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let parts = parts(right_text(text.as_str()));
        assert_eq!(left_text(text.as_str()), "笔记");
        assert_eq!(
            parts.first().copied(),
            Some(shortcut(&keymap.global.toggle_help, "帮助").as_str())
        );
        assert_eq!(
            parts.get(1).copied(),
            Some(shortcut(&keymap.screen.main.quit, "退出").as_str())
        );
    }

    #[test]
    fn fit_never_overflows_or_wraps() {
        let mut state = AppState::default();
        state.global.screen = Screen::Workspace;
        state.main.focus = Focus::MemoList;

        let text = status_bar_text(
            &state,
            20,
            &UiStatusBarConfig::default(),
            &KeymapConfig::default(),
            StatusBarProps {
                tag_search_active: false,
            },
        );

        let total = UnicodeWidthStr::width(text.as_str());
        assert!(total <= 20);
        assert!(!text.contains('\n'));
    }
}
