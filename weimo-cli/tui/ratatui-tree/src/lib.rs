//! 可搜索树状态与 `StatefulWidget` 控件（无额外载荷字段的 `TreeNode<Id>`）。

mod model;
mod search;
mod state;

pub use model::TreeNode;
pub use state::{TreeEvent, TreeState, TreeWidget};

#[cfg(test)]
mod tests;
