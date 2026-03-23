# ratatui-command-palette

`ratatui-command-palette` 是一个基于 `ratatui` 的命令面板组件，公开 API 由状态与组件两部分组成。

## 公开导出

- `state::{Command, PaletteState}`
- `widget::CommandPalette`

## 主要类型

### `Command`

```rust
pub struct Command {
    pub id: &'static str,
    pub name: &'static str,
    pub description: Option<&'static str>,
    pub category: Option<&'static str>,
    pub shortcut: Option<&'static str>,
}
```

### `PaletteState`

主要公开方法：

- `PaletteState::new(cmds: Vec<Command>) -> Self`
- `handle_event(&mut self, event: &KeyEvent) -> Option<&'static str>`
- `visible(&self) -> &[Command]`
- `filtered_indices(&self) -> &[usize]`
- `selected_index(&self) -> usize`

### `CommandPalette`

- `CommandPalette` 实现 `StatefulWidget`，渲染时配合 `PaletteState` 使用。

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
        Command {
            id: "open",
            name: "Open File",
            description: Some("Open current file"),
            category: Some("file"),
            shortcut: Some("Ctrl+O"),
        },
    ])
}

fn on_key(state: &mut PaletteState, key: &KeyEvent) -> Option<&'static str> {
    state.handle_event(key)
}
```
