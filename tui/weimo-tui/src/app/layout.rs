#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LayoutCache {
    pub main: MainLayoutCache,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MainLayoutCache {
    pub memo_list_visible_rows: u16,
}
