# treebag

`treebag` 是一个通用 Rust 库，用于管理“分层路径 -> 数据项”的映射关系，适合标签与分类场景。

## 核心概念

- **路径**：使用 `/` 分隔，例如 `work/project`。
- **bag**：节点直接挂载的数据项集合。
- **item**：被放入 bag 的业务对象（如任务 ID、笔记 ID）。

## 公开 API

### 类型

- `Tree<T>`：核心结构，`T` 需要满足 `Eq + Hash + Clone`。
- `TreeView`：树的只读视图，用于展示层级和统计。
- `TreeResult<T>`：`Result<T, TreeError>` 类型别名。
- `TreeError`：错误类型（如路径不存在、非法合并等）。

### 方法

- `Tree::new(root_name: &str) -> Self`
- `Tree::default() -> Self`
- `move_path(&mut self, old_path: &str, new_path: &str) -> TreeResult<()>`
- `add_item(&mut self, item: &T, paths: &[String])`
- `delete_item(&mut self, item: &T, paths: &[String])`
- `move_item(&mut self, item: &T, old_paths: &[String], new_paths: &[String])`
- `get_items(&self, path: &str) -> TreeResult<HashSet<&T>>`
- `get_bag(&self, path: &str) -> TreeResult<HashSet<&T>>`
- `get_item_paths(&self, item: &T) -> Vec<String>`
- `list_paths(&self) -> Vec<String>`
- `view(&self) -> TreeView`
- `print(&self)`

## 语义说明

- `get_items(path)`：返回该节点及其子树所有 item 的并集。
- `get_bag(path)`：只返回该节点自身 bag 中的 item，不包含子节点。
- `list_paths()`：只列出“自身 bag 非空”的路径；不会因为子节点非空而包含父路径。

## 快速示例

```rust
use treebag::Tree;

fn main() {
    let mut tree = Tree::new("tags");

    tree.add_item(&1, &["work".to_string(), "urgent".to_string()]);
    tree.add_item(&2, &["work/project".to_string()]);

    let work_all = tree.get_items("work").unwrap(); // {1, 2}
    let work_bag = tree.get_bag("work").unwrap();   // {1}
    let paths = tree.list_paths();                  // ["urgent", "work", "work/project"]

    assert!(work_all.contains(&2));
    assert!(!work_bag.contains(&2));
    assert!(paths.contains(&"work/project".to_string()));
}
```

## 依赖方式

当前仓库内推荐使用 workspace path 依赖：

```toml
[dependencies]
treebag = { path = "../treebag" }
```

## 测试

```bash
cargo test -p treebag
```

## 许可证

MIT
