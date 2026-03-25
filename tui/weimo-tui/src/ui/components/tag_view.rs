pub(super) fn block_title(search_active: bool) -> &'static str {
    if search_active {
        " 标签 · 搜索 "
    } else {
        " 标签 "
    }
}

pub(super) fn status_label() -> &'static str {
    "标签"
}

pub(super) fn activate_label(search_active: bool) -> &'static str {
    if search_active {
        "Enter 选中"
    } else {
        "Enter 选择标签"
    }
}

pub(super) fn search_label() -> &'static str {
    "/ 搜索"
}

pub(super) fn move_label() -> &'static str {
    "↑↓ 切换"
}

pub(super) fn cancel_search_label() -> &'static str {
    "Esc 取消搜索"
}

pub(super) fn close_overlay_label() -> &'static str {
    "Esc 关闭"
}

pub(super) fn overlay_footer(search_active: bool) -> &'static str {
    if search_active {
        "Enter 选中 · Esc 取消搜索"
    } else {
        "Enter 选择标签 · / 搜索 · Esc 关闭"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_titles_match_between_panel_and_overlay_states() {
        assert_eq!(block_title(false), " 标签 ");
        assert_eq!(block_title(true), " 标签 · 搜索 ");
    }

    #[test]
    fn activate_label_is_specific_when_not_searching() {
        assert_eq!(activate_label(false), "Enter 选择标签");
        assert_eq!(activate_label(true), "Enter 选中");
    }

    #[test]
    fn overlay_footer_reuses_shared_tag_copy() {
        assert_eq!(overlay_footer(false), "Enter 选择标签 · / 搜索 · Esc 关闭");
        assert_eq!(overlay_footer(true), "Enter 选中 · Esc 取消搜索");
    }
}
