# ratatui-tree

`ratatui-tree` 提供一个可交互的树组件，公开 API 以 `TreeNode`、`TreeWidget`、`TreeEvent` 为核心。

## 公开导出

- `TreeNode<Id, T>`
- `TreeWidget<Id, T>`
- `TreeEvent<Id>`

## 主要类型

### `TreeNode<Id, T>`

- 节点数据模型，包含 `id`、`label`、`value`、`children`。
- 常用构造：
  - `TreeNode::new(id, label, value)`
  - `.children(vec![...])`

### `TreeWidget<Id, T>`

- 交互状态 + 渲染逻辑容器。
- 公开构造与状态方法（节选）：
  - `TreeWidget::new(tree)`
  - `set_tree(...)`
  - `selected_id()`
  - `expand(...)` / `collapse(...)`
  - `expand_all()` / `collapse_all()`
  - `handle_key(...) -> Option<TreeEvent<Id>>`
- 该类型实现 `StatefulWidget`，可直接在 `ratatui` 中渲染。

### `TreeEvent<Id>`

- `SelectionChanged { id }`
- `Activated { id }`
- `ExpandedChanged { id, expanded }`

## 安装

```toml
[dependencies]
ratatui-tree = { path = "../ratatui-tree" }
```

## 最小示例

```rust
use ratatui_tree::{TreeNode, TreeWidget};

fn init() -> TreeWidget<&'static str, ()> {
    let tree = TreeNode::new("root", "Root", ()).children(vec![
        TreeNode::new("a", "Node A", ()),
        TreeNode::new("b", "Node B", ()),
    ]);
    TreeWidget::new(tree)
}
```
