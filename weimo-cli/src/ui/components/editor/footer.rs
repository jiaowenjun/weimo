use crate::tui::ratatui_vi::{ViEditor, ViMode};

pub(crate) fn status_bar_left_text(vim: &ViEditor) -> String {
    let mut parts = vec![editor_status_text(vim), editor_cursor_text(vim)];
    if let Some(cmdline) = editor_ex_command_text(vim) {
        parts.push(cmdline);
    }
    parts.join(" · ")
}

pub(super) fn editor_status_text(vim: &ViEditor) -> String {
    match vim.mode() {
        ViMode::Normal => "普通模式".to_string(),
        ViMode::Insert => "插入模式".to_string(),
        ViMode::Cmdline => "命令模式".to_string(),
        ViMode::VisualLine | ViMode::VisualChar => "可视模式".to_string(),
    }
}

pub(super) fn editor_cursor_text(vim: &ViEditor) -> String {
    let (row, col) = vim.buffer().cursor();
    format!("行 {}, 列 {}", row.saturating_add(1), col.saturating_add(1))
}

pub(super) fn editor_ex_command_text(vim: &ViEditor) -> Option<String> {
    if vim.mode() != ViMode::Cmdline {
        return None;
    }
    Some(format!(
        "{}{}",
        vim.cmdline_prefix().unwrap_or(':'),
        vim.cmdline()
    ))
}
