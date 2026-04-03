use crate::app::{Focus, MemoListEntry};

pub(crate) struct MainVm<'a> {
    pub focus: Focus,
    pub sidebar_visible: bool,
    pub selected_tag: &'a str,
    pub memo_search_text: Option<&'a str>,
    pub memo_search_editing: bool,
    pub memos: &'a [MemoListEntry],
    pub memo_total: usize,
}
