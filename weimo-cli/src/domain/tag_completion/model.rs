#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCompletionSuggestion {
    pub label: String,
    pub full_tag: String,
    pub item_count: usize,
    pub has_children: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagCompletionSession {
    pub row: usize,
    pub token_start_col_byte: usize,
    pub token_end_col_byte: usize,
    pub replace_start_col_byte: usize,
    pub replace_end_col_byte: usize,
    pub parent_tag: String,
    pub current_prefix: String,
    pub suggestions: Vec<TagCompletionSuggestion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedTagCompletion {
    pub line: String,
    pub cursor_col_byte: usize,
}
