use ratatui::widgets::ListState;
use ratatui_tree::{TreeNode, TreeWidget};

pub(crate) struct UiState {
    pub main: MainUiState,
}

pub(crate) struct MainUiState {
    pub tag_tree: Option<TreeNode<String, ()>>,
    pub tag_state: TreeWidget<String, ()>,
    pub memos_state: ListState,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            main: MainUiState {
                tag_tree: None,
                tag_state: TreeWidget::default(),
                memos_state: ListState::default(),
            },
        }
    }
}
