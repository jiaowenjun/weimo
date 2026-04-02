//! # treebag
//!
//! `treebag` 是 `weimo-server` 的内部树索引模块，用于管理“分层路径 -> 数据项”的映射关系，
//! 适合标签、分类和多路径归档场景。

mod error;
mod node;
mod tree;
mod treeview;

pub use error::TreeError;
pub use tree::Tree;
pub use treeview::TreeView;
