# ratatui-tree

为 [`ratatui`](https://crates.io/crates/ratatui) 提供一个可交互的树形列表（tree list）组件。

这个 crate 提供简洁的 API，让你只需维护一个 `TreeList` 对象即可实现树形交互。

## 特性

- **极简 API**: 只需维护 1 个 `TreeList` 对象,内部自动管理所有状态
- **零配置开箱即用**: `TreeList::new(tree)` 一行代码即可初始化
- **直接渲染**: `TreeList` 实现了 `StatefulWidget`,可直接用于渲染
- **完整功能**: 支持展开/折叠、键盘导航、事件回调等
- **便利方法**: 提供 `expand()`, `collapse()`, `expand_all()`, `collapse_all()` 等高级方法

## 安装

在你的 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
ratatui-tree = "0.1"
```

## 运行 demo

仓库内置一个交互式示例程序（使用 `crossterm` 后端）：

```bash
cargo run --example demo
```

按键：

- Up/Down/Left/Right 或 hjkl：导航/展开/折叠
- Space：切换展开
- Enter：激活（会在右侧事件日志中显示）
- E：展开全部
- C：全部折叠
- g：跳转到根节点
- G：跳转到最后一个节点
- z：切换全部展开/折叠
- q：退出

## 快速上手

### 1) 构建树模型

`TreeNode<Id, T>` 里：

- `Id`：节点唯一标识（需要 `Eq + Hash + Clone`）
- `T`：节点携带的数据

```rust
use ratatui_tree::TreeNode;

fn build_tree() -> TreeNode<&'static str, ()> {
    TreeNode::new("root", "Root", ())
        .children(vec![
            TreeNode::new("a", "A", ()).children(vec![
                TreeNode::new("a1", "A1", ()),
                TreeNode::new("a2", "A2", ()),
            ]),
            TreeNode::new("b", "B", ()),
        ])
}
```

### 2) 使用 TreeList 并渲染

```rust
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders};
use ratatui_tree::{TreeEvent, TreeNode, TreeWidget};

struct App {
    tree: TreeWidget<&'static str, ()>,
}

impl App {
    fn new() -> Self {
        let tree_model = build_tree();
        let mut tree = TreeWidget::new(tree_model);
        tree.expand(&"root");
        Self { tree }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        let event = self.tree.handle_default_key(key);
        if let Some(ev) = event {
            self.handle_event(ev);
        }
    }

    fn draw(&mut self, f: &mut Frame, area: Rect) {
        let block = Block::default().borders(Borders::ALL).title("Tree");
        f.render_widget(block, area);

        let inner = block.inner(area);
        f.render_stateful_widget(self.tree.clone(), inner, &mut self.tree);
    }
}
```

## 事件（TreeEvent）

所有操作方法都会返回一个 `Option<TreeEvent<Id>>`，用于通知状态变化：

```rust
use ratatui_tree::TreeEvent;

fn handle_event(ev: TreeEvent<&'static str>) {
    match ev {
        TreeEvent::SelectionChanged { id } => {
            println!("选中: {}", id);
        }
        TreeEvent::Activated { id } => {
            println!("激活: {}", id);
        }
        TreeEvent::ExpandedChanged { id, expanded } => {
            println!("{}: {}", id, if expanded { "展开" } else { "折叠" });
        }
    }
}
```

操作方法语义：

- `move_up()`：向上移动选中项
- `move_down()`：向下移动选中项
- `right()`：当前项有子节点且未展开 → 展开；否则尝试选中第一个子节点
- `left()`：当前项已展开 → 折叠；否则尝试选中父节点
- `toggle_expand_selected()`：切换当前项的展开/折叠状态（仅对有子节点的行生效）
- `activate()`：触发 `TreeEvent::Activated`
- `goto_root()`：跳转到根节点
- `goto_last()`：跳转到最后一个可见节点
- `toggle_all_expand()`：切换全部展开/折叠状态

完整示例请参考 [examples/demo.rs](examples/demo.rs)。

## API 概览

### 公共类型

- `TreeNode<Id, T>`: 树节点数据结构
- `TreeWidget<Id, T>`: 树列表组件（实现了 `StatefulWidget`）
- `TreeEvent<Id>`: 树事件

### TreeWidget 主要方法

#### 构造
- `new(tree)`: 创建新的树列表
- `set_tree(tree)`: 设置树结构
- `refresh()`: 刷新显示

#### 导航操作（返回事件）
- `move_up()`: 向上移动选中项
- `move_down()`: 向下移动选中项
- `left()`: 左键操作（折叠或跳转到父节点）
- `right()`: 右键操作（展开或跳转到子节点）
- `toggle_expand_selected()`: 切换选中项展开状态
- `activate()`: 激活选中项
- `goto_root()`: 跳转到根节点
- `goto_last()`: 跳转到最后一个节点
- `toggle_all_expand()`: 切换所有展开状态

#### 键盘事件处理
- `handle_default_key(key)`: 处理默认键盘事件映射（支持 hjkl、方向键、Space、Enter、g、G、z 等）

#### 选择
- `select_id(id)`: 选中指定 ID
- `selected_id()`: 获取当前选中项的 ID
- `selected_label()`: 获取当前选中项的标签
- `selected_depth()`: 获取当前选中项的深度
- `selected_has_children()`: 检查当前选中项是否有子节点

#### 展开/折叠
- `expand(id)`: 展开指定节点
- `collapse(id)`: 折叠指定节点
- `toggle_expand(id)`: 切换展开状态
- `expand_all()`: 展开全部节点
- `collapse_all()`: 折叠全部节点
- `is_expanded(id)`: 检查节点是否展开

#### 查询
- `get_path(id)`: 获取节点到根节点的路径
- `for_each_row(f)`: 遍历所有可见行
- `rows_count()`: 获取可见行数
- `find_row_by_id(id)`: 查找指定 ID 的行

## 许可证

当前仓库未包含许可证声明（未提供 `LICENSE` 文件）。如果你计划发布或被第三方使用，建议补充明确的许可证。
