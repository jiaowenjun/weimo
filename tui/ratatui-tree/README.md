# ratatui-tree

`ratatui-tree` 提供一个可交互的树组件，公开 API 以 `TreeNode`、`TreeState`、`TreeWidget`、`TreeEvent` 为核心。

当前设计是“数据模型 + 交互状态 + 纯渲染组件”三段式：

- `TreeNode`：树数据
- `TreeState`：展开状态、选中项、默认交互
- `TreeWidget`：只负责渲染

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
- `Ctrl+F`: 进入搜索模式

### 搜索模式

- 支持直接用中文标签搜索
- 支持拼音全拼搜索，例如 `shuaxin`
- 支持拼音首字母搜索，例如 `sx`
- `Enter`: 选中并确认当前搜索结果
- `Esc`: 退出搜索模式
- `Up` / `Down` / `Tab` / `BackTab`: 在搜索结果之间切换
- `Backspace`: 删除一个字符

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
  - `refresh()`
  - `select_id(...)`
  - `selected_id()`
  - `selected_label()`
  - `selected_depth()`
  - `selected_has_children()`
  - `is_search_active()`
  - `open_search()` / `cancel_search()`
  - `search_query()` / `search_results_count()`
  - `get_path(...)`
  - `expand(...)` / `collapse(...)`
  - `toggle_expand(...)`
  - `expand_all()` / `collapse_all()`
  - `toggle_all_expand()`
  - `move_up()` / `move_down()`
  - `left()` / `right()`
  - `prev_sibling()` / `next_sibling()`
  - `goto_root()` / `goto_last()`
  - `activate()`
  - `handle_default_key(...) -> Option<TreeEvent<Id>>`

### `TreeWidget<Id, T>`

- 纯渲染组件。
- 该类型实现 `StatefulWidget`，与 `TreeState<Id, T>` 配合在 `ratatui` 中渲染。
- 常用构造：
  - `TreeWidget::new()`
  - `TreeWidget::default()`
  - `.highlight_style(style)`

### `TreeEvent<Id>`

- `SelectionChanged { id }`
- `Activated { id }`
- `ExpandedChanged { id, expanded }`

## 行为说明

- `TreeState::new(tree)` 会把根节点放进状态中，但默认不会自动展开整棵树
- 如果你希望初始就看到所有子节点，可以在创建后调用 `expand_all()`
- `TreeWidget` 不保存状态，所有交互都应通过 `TreeState` 驱动
- 搜索模式不会直接打乱当前树的展开状态；只有在确认搜索结果后，才会展开到目标节点并选中它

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
    let mut state = TreeState::new(tree);
    state.expand_all();

    let _widget: TreeWidget<&'static str, ()> = TreeWidget::default();
    state
}
```
