//! # TreeBag
//!
//! `treebag` 是一个通用库，用于管理分层标签（Hierarchical Tags）或分类结构。
//! 它提供了一种灵活的方式来组织数据项，支持多路径关联、动态调整结构以及高效的查询。
//!
//! 核心设计理念是将数据项（item）挂载到一棵树的节点上，每个节点代表一个标签或分类。
//!
//! ## 术语约定
//!
//! - **背包（bag）**：节点关联的数据项集合。
//! - **数据项（item）**：存放在背包中的单个数据项。
//!
//! ## 主要特性
//!
//! - **分层路径**：支持类似文件系统的路径表示（如 "work/project/urgent"）。
//! - **灵活关联**：一个数据项可以同时存在于多个路径下。
//! - **结构调整**：支持路径的移动、合并和重命名。
//! - **视图支持**：提供 `TreeView` 用于可视化展示树结构及统计信息。
//!
//! ## 核心组件
//!
//! - [`Tree`][]: 核心结构体，提供所有主要的管理和查询功能。
//! - [`TreeView`][]: 用于生成树状视图的辅助结构。
//!
//! ## 快速开始
//!
//! ```rust
//! use treebag::Tree;
//!
//! // 1. 创建一个新的标签树
//! let mut tree = Tree::<i32>::new("tags");
//!
//! // 2. 添加数据项（例如 ID 为 1 的任务）到指定路径
//! tree.add_item(&1, &["work/project".to_string()]);
//!
//! // 3. 获取路径下的所有数据项
//! if let Ok(items) = tree.get_items("work/project") {
//!     assert!(items.contains(&1));
//! }
//!
//! // 4. 打印树结构
//! tree.print();
//! ```

mod error;
mod node;
mod tree;
mod treeview;

pub use error::{TreeError, TreeResult};
pub use tree::Tree;
pub use treeview::TreeView;
