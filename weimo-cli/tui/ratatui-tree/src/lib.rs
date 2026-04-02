//! 可搜索树状态与控件；含面向集成的扩展 API，在当前宿主中未全部使用。

#![allow(dead_code)]

mod model;
mod search;
mod state;

pub use model::TreeNode;
pub use state::{TreeEvent, TreeState, TreeWidget};

#[cfg(test)]
mod tests;
