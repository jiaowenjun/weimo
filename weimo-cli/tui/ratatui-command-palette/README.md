# ratatui-command-palette

`ratatui-command-palette` 是一个基于 `ratatui` 的命令面板组件，公开 API 由布局、状态和渲染三部分组成。

## 当前特性

- 键盘驱动的命令面板状态机
- 按名称、描述、分类、快捷键做模糊匹配
- 中文拼音与首字母搜索
- `@分类`、`cat:分类`、`category:分类` 过滤
- `Tab` / `BackTab` / 方向键导航
- `Enter` 返回选中的命令 ID，`Esc` 返回空字符串表示关闭

## 公开导出

- `palette_rect`
- `state::{Command, PaletteState}`
- `widget::CommandPalette`

## 主要类型

### `Command`

```rust
pub struct Command {
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub description: Option<Cow<'static, str>>,
    pub category: Option<Cow<'static, str>>,
    pub shortcut: Option<Cow<'static, str>>,
}
```

常用构造：

- `Command::new_static(id, name, description, category, shortcut)`

### `PaletteState`

主要公开方法：

- `PaletteState::new(cmds: Vec<Command>) -> Self`
- `handle_event(&mut self, event: &KeyEvent) -> Option<&str>`
- `visible(&self) -> &[Command]`
- `filtered_indices(&self) -> &[usize]`
- `selected_index(&self) -> usize`
- `selected_id(&self) -> Option<&str>`
- `move_up()` / `move_down()`
- `input_char()` / `backspace()` / `refresh()`

`handle_event` 的返回值约定：

- `Some(id)`：用户按下 `Enter`，选中了命令
- `Some("")`：用户按下 `Esc`，请求关闭面板
- `None`：只是内部状态变化，不触发命令执行

### `CommandPalette`

- `CommandPalette` 实现 `StatefulWidget`，渲染时配合 `PaletteState` 使用。

### `palette_rect`

- `palette_rect(parent: Rect) -> Rect`
- 根据父区域计算居中的默认命令面板矩形

## 安装

工作区内使用 path 依赖：

```toml
[dependencies]
ratatui-command-palette = { path = "../ratatui-command-palette" }
```

## 最小示例

```rust
use crossterm::event::KeyEvent;
use ratatui_command_palette::{Command, CommandPalette, PaletteState};

fn init_state() -> PaletteState {
    PaletteState::new(vec![
        Command::new_static(
            "open",
            "打开文件",
            Some("打开当前文件"),
            Some("文件"),
            Some("Ctrl+O"),
        ),
    ])
}

fn on_key(state: &mut PaletteState, key: &KeyEvent) -> Option<&str> {
    state.handle_event(key)
}
```
