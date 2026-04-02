use ratatui::widgets::ListState;
use crate::tui::ratatui_tree::TreeState;
use crate::tui::ratatui_vi::TextareaCache;

pub(crate) struct UiState {
    pub main: MainUiState,
    pub editor: EditorUiState,
}

pub(crate) struct MainUiState {
    pub tag_state: TreeState<String, ()>,
    pub memos_state: ListState,
}

pub(crate) struct EditorUiState {
    pub textarea_cache: TextareaCache,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            main: MainUiState {
                tag_state: TreeState::default(),
                memos_state: ListState::default(),
            },
            editor: EditorUiState {
                textarea_cache: TextareaCache::default(),
            },
        }
    }
}
