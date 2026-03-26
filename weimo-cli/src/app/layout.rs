#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LayoutCache {
    pub main: MainLayoutCache,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MainLayoutCache {
    pub memo_list_visible_rows: u16,
    pub sidebar_allowed_by_width: bool,
    pub preview_dock_allowed_by_width: bool,
    pub editor_overlay_allowed_by_width: bool,
}

impl Default for MainLayoutCache {
    fn default() -> Self {
        Self {
            memo_list_visible_rows: 0,
            sidebar_allowed_by_width: true,
            preview_dock_allowed_by_width: false,
            editor_overlay_allowed_by_width: true,
        }
    }
}
