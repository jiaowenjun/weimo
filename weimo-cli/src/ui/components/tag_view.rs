use super::chrome;
use ratatui::text::Line;

pub(super) fn block_title(search_active: bool, focused: bool) -> Line<'static> {
    let text = if search_active { "标签 /" } else { "标签" };
    chrome::title(text, focused)
}

pub(super) fn overlay_footer(search_active: bool) -> &'static str {
    if search_active {
        "Enter 选中 · Esc 返回"
    } else {
        "Enter 选择 · / 搜索 · Esc 返回"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_titles_match_between_panel_and_overlay_states() {
        assert_eq!(block_title(false, false).to_string(), "标签");
        assert_eq!(block_title(true, false).to_string(), "标签 /");
    }

    #[test]
    fn overlay_footer_reuses_shared_tag_copy() {
        assert_eq!(overlay_footer(false), "Enter 选择 · / 搜索 · Esc 返回");
        assert_eq!(overlay_footer(true), "Enter 选中 · Esc 返回");
    }
}
