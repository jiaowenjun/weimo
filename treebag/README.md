# treebag

[![Crates.io](https://img.shields.io/crates/v/treebag)](https://crates.io/crates/treebag)
[![Documentation](https://docs.rs/treebag/badge.svg)](https://docs.rs/treebag)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.83+-orange.svg)](https://www.rust-lang.org)

一个用于管理标签和分类的树形数据结构库，支持多路径标签、路径重命名和树合并操作。

## 术语约定

- **背包（bag）**：节点关联的数据项集合
- **数据项（item）**：存放在背包中的单个数据项

## 功能特性

- **分层路径**：用类似文件系统的路径字符串组织数据（`/` 分隔）
- **多路径关联**：同一数据项可以关联到多个路径（`add_item`）
- **路径调整**：支持路径重命名与合并（`move_path`）
- **数据项管理**：支持添加、删除与移动数据项（`add_item` / `delete_item` / `move_item`）
- **查询能力**：按路径取数据项并集、按数据项反查路径、列出所有非空路径（`get_items` / `get_item_paths` / `list_paths`）
- **视图与输出**：生成结构化 `TreeView`，并支持打印或写入任意 writer（`view` / `print` / `TreeView::write`）

## 快速开始

### 基本使用

```rust
use treebag::Tree;

fn main() {
    // 创建一个新的标签树
    let mut tree = Tree::new("tags");

    // 添加数据项到路径
    tree.add_item(&1, &["work".to_string()]);
    tree.add_item(&2, &["work/project".to_string()]);
    tree.add_item(&3, &["personal".to_string()]);

    // 打印树结构
    tree.print();
    // 输出:
    // tags (3)
    // ├──personal (1)
    // └──work (2)
    //     └──project (1)

    // 查询所有包含数据项的路径
    let paths = tree.list_paths();
    println!("所有路径: {:?}", paths);
    // 输出: ["personal", "work", "work/project"]

    // 查询指定路径的数据项
    let items = tree.get_items("work").unwrap();
    println!("work 路径下的数据项: {:?}", items);
    // 输出: {1, 2}

    // 获取并打印树视图
    let tree_view = tree.view();
    tree_view.print();
    // 输出与 tree.print() 相同
}
```

### 高级使用

```rust
use treebag::Tree;

fn main() {
    let mut tree = Tree::new("tags");

    // 将同一数据项添加到多个路径
    tree.add_item(&1, &["work".to_string(), "urgent".to_string()]);
    tree.add_item(&2, &["work".to_string(), "important".to_string()]);

    // 查询包含特定数据项的所有路径
    let paths = tree.get_item_paths(&1);
    println!("数据项 1 所在的路径: {:?}", paths);
    // 输出: ["urgent", "work"]

    // 更新数据项路径
    tree.move_item(&1, &["urgent".to_string()], &["critical".to_string()]);

    // 路径重命名
    tree.move_path("work", "job").unwrap();

    // 合并路径
    tree.move_path("job", "personal").unwrap();

    // 获取树视图进行程序化处理
    let tree_view = tree.view();
    println!("根节点名称: {}", tree_view.name);
    println!("根节点数据项数量: {}", tree_view.item_count);
    println!("子节点数量: {}", tree_view.children.len());
}
```

## 使用场景

### 标签系统

treebag 非常适合实现标签系统，允许为数据项分配多个标签，并支持标签的层级组织：

```rust
let mut tree = Tree::new("tags");

// 为任务添加多个标签
tree.add_item(&task_id, &["work".to_string(), "urgent".to_string()]);
tree.add_item(&task_id, &["work/project".to_string()]);

// 查找所有紧急任务
let urgent_items = tree.get_items("urgent").unwrap();

// 查找所有工作任务（包括子标签）
let work_items = tree.get_items("work").unwrap();
```

### 分类管理

用于管理分类和子分类，支持分类的动态调整：

```rust
let mut tree = Tree::new("categories");

// 添加分类路径
tree.add_item(&item_id, &["electronics/computers".to_string()]);
tree.add_item(&item_id, &["sale".to_string()]);

// 重命名分类
tree.move_path("electronics", "tech").unwrap();

// 合并分类
tree.move_path("sale", "clearance").unwrap();
```

### 层级数据组织

适用于需要层级结构的数据组织场景，如文件系统模拟、组织架构管理等：

```rust
let mut tree = Tree::new("organization");

tree.add_item(&employee_id, &["engineering/backend".to_string()]);
tree.add_item(&employee_id, &["projects/core".to_string()]);

// 查询工程部门的所有员工
let engineering_items = tree.get_items("engineering").unwrap();
```

## API 文档

完整的 API 文档请访问：[docs.rs/treebag](https://docs.rs/treebag)

### 主要类型

- `Tree<T>`：树形数据结构，管理标签和数据项
  - `T`：数据项类型，需要实现 `Eq + Hash + Clone`

- `TreeView`：树视图，用于展示树的结构和数据项数量
  - `name`：节点名称
  - `path`：节点路径
  - `item_count`：数据项数量（含子节点）
  - `children`：子节点视图

- `TreeResult<T>`：结果类型别名（`Result<T, TreeError>`）
- `TreeError`：错误类型（例如路径不存在、非法合并等）

### 主要方法

#### 树构造
- `Tree::new(root_name: &str) -> Self`：创建新的树
- `Tree::default() -> Self`：使用默认根节点名称创建树

#### 数据项管理
- `add_item(&mut self, item: &T, paths: &[String])`：添加数据项到多个路径
- `delete_item(&mut self, item: &T, paths: &[String])`：从指定路径删除数据项
- `move_item(&mut self, item: &T, old_paths: &[String], new_paths: &[String])`：移动数据项的路径
- `get_items(&self, path: &str) -> TreeResult<HashSet<&T>>`：获取指定路径下的所有数据项
- `get_item_paths(&self, item: &T) -> Vec<String>`：获取包含指定数据项的所有路径
- `list_paths(&self) -> Vec<String>`：获取所有包含数据项的路径

#### 路径操作
- `move_path(&mut self, old_path: &str, new_path: &str) -> TreeResult<()>`：更新路径（重命名或合并）

#### 树可视化
- `print(&self)`：打印树状结构

#### 树视图
- `view(&self) -> TreeView`：获取树的结构化视图

### 错误处理

可能失败的操作会返回 `TreeResult<T>`（例如 `move_path`、`get_items`）。当前错误类型为 `TreeError`，包含：`MergeError(String)` 与 `PathError(String)`。

## 示例

运行示例代码：

```bash
cargo run --example tree_demo
```

## 测试

运行测试套件：

```bash
cargo test
```

## 安装

在 `Cargo.toml` 中添加以下依赖：

```toml
[dependencies]
treebag = "0.1"
```

## 许可证

本项目采用 MIT 许可证。详见 [LICENSE](LICENSE) 文件。
