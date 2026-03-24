# ratatui-tree

`ratatui-tree` 提供一个可交互的树组件，公开 API 以 `TreeNode`、`TreeState`、`TreeWidget`、`TreeEvent` 为核心。

## 公开导出

- `TreeNode<Id, T>`
- `TreeState<Id, T>`
- `TreeWidget<Id, T>`
- `TreeEvent<Id>`

## 默认按键

- `j` / `k`: 上下移动
- `J` / `K`: 跳到下一个 / 上一个同级节点
- `h` / `l`: 折叠 / 展开（或进入子节点）
- `Space`: 展开/折叠当前节点
- `Enter`: 激活当前节点
- `g` / `G`: 跳到首个 / 最后一个可见节点
- `z`: 全部展开/折叠切换

## 主要类型

### `TreeNode<Id, T>`

- 节点数据模型，包含 `id`、`label`、`value`、`children`。
- 常用构造：
  - `TreeNode::new(id, label, value)`
  - `.children(vec![...])`

### `TreeState<Id, T>`

- 树数据 + 交互状态容器。
- 公开构造与状态方法（节选）：
  - `TreeState::new(tree)`
  - `set_tree(...)`
  - `selected_id()`
  - `expand(...)` / `collapse(...)`
  - `expand_all()` / `collapse_all()`
  - `handle_default_key(...) -> Option<TreeEvent<Id>>`

### `TreeWidget<Id, T>`

- 纯渲染组件。
- 该类型实现 `StatefulWidget`，与 `TreeState<Id, T>` 配合在 `ratatui` 中渲染。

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
use ratatui_tree::{TreeNode, TreeState, TreeWidget};

fn init() -> TreeState<&'static str, ()> {
    let tree = TreeNode::new("root", "Root", ()).children(vec![
        TreeNode::new("a", "Node A", ()),
        TreeNode::new("b", "Node B", ()),
    ]);
    let _widget: TreeWidget<&'static str, ()> = TreeWidget::default();
    TreeState::new(tree)
}
```
