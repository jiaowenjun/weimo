use serde::{Deserialize, Serialize};
use treebag::TreeView;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeMeta {
    pub label: String,
    pub tag: String,
    pub item_count: usize,
    pub children: Vec<TreeMeta>,
}

impl From<TreeView> for TreeMeta {
    fn from(view: TreeView) -> Self {
        Self {
            label: view.name,
            tag: view.path,
            item_count: view.item_count,
            children: view
                .children
                .into_iter()
                .map(Self::from)
                .collect(),
        }
    }
}
