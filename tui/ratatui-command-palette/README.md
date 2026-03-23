# ratatui-command-palette

一个基于 ratatui 的终端命令面板组件，使用 `StatefulWidget` 设计模式，提供简洁的 API 和完整的中文拼音搜索支持。

## 特性

- **StatefulWidget 设计**：符合 ratatui 最佳实践，渲染与状态分离
- **简洁 API**：从 7 个模块简化为 3 个，降低使用门槛
- **中文拼音搜索**：支持全拼和首字母搜索
- **类别过滤**：支持 `cat:` 或 `@` 前缀过滤
- **智能排序**：基于匹配度的评分排序算法
- **键盘导航**：↑↓ 选择，Enter 确认，Esc 取消

## 项目架构

```
src/
├── lib.rs      # 公共 API 导出
├── state.rs    # PaletteState + Command + 搜索逻辑
└── widget.rs   # CommandPalette StatefulWidget
```

### 核心类型

**`Command`** - 命令数据
```rust
pub struct Command {
    pub id: &'static str,
    pub name: &'static str,
    pub description: Option<&'static str>,
    pub category: Option<&'static str>,
    pub shortcut: Option<&'static str>,
}
```

**`PaletteState`** - 状态管理
```rust
pub struct PaletteState {
    pub query: String,      // 当前搜索词
    pub selected: usize,    // 选中项索引
    // ...
}

impl PaletteState {
    pub fn new(commands: Vec<Command>) -> Self;
    pub fn handle_event(&mut self, event: &KeyEvent) -> Option<&'static str>;
}
```

**`CommandPalette`** - StatefulWidget
```rust
pub struct CommandPalette;

impl StatefulWidget for CommandPalette {
    type State = PaletteState;
}
```

## 安装

```toml
[dependencies]
ratatui-command-palette = { git = "ssh://git@gitee.com/jiaowenjun/ratatui-command-palette.git" }
```

依赖要求：
- Rust Edition: 2024
- ratatui: 0.30.0
- crossterm: 0.29.0
- pinyin: 0.11.0

## 快速开始

```bash
cargo run --example demo
```

默认按键：
- `Enter` - 确认选择
- `Esc` - 取消/关闭面板
- `↑↓` / `Tab` / `Shift+Tab` - 导航
- `Backspace` - 删除输入
- 普通字符 - 输入搜索词
- `cat:类别` 或 `@类别` - 类别过滤

## 使用方式

### 基本用法

```rust
use ratatui_command_palette::{Command, CommandPalette, PaletteState};
use ratatui::widgets::StatefulWidget;

// 1. 创建命令列表
let commands = vec![
    Command {
        id: "save",
        name: "保存",
        description: Some("保存当前文件"),
        category: Some("文件"),
        shortcut: Some("Ctrl+S"),
    },
    Command {
        id: "open",
        name: "打开",
        description: Some("打开文件"),
        category: Some("文件"),
        shortcut: Some("Ctrl+O"),
    },
];

// 2. 创建状态
let mut state = PaletteState::new(commands);

// 3. 处理事件
match state.handle_event(&key_event) {
    Some("") => {
        // 用户按 Esc 取消
    }
    Some(id) => {
        // 用户选中命令，id 为选中的命令 ID
        println!("Selected: {}", id);
    }
    None => {
        // 继续显示面板
    }
}

// 4. 渲染
terminal.draw(|f| {
    CommandPalette.render(f.area(), f.buffer_mut(), &mut state);
})?;
```

### 完整示例

```rust
use ratatui_command_palette::{Command, CommandPalette, PaletteState};
use ratatui::widgets::StatefulWidget;

struct App {
    state: PaletteState,
    show_palette: bool,
}

impl App {
    fn new() -> Self {
        let commands = vec![
            Command {
                id: "save",
                name: "保存",
                description: Some("保存当前文件"),
                category: Some("文件"),
                shortcut: Some("Ctrl+S"),
            },
            // ... 更多命令
        ];
        Self {
            state: PaletteState::new(commands),
            show_palette: false,
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if self.show_palette {
            match self.state.handle_event(&key) {
                Some("") => self.show_palette = false,
                Some(id) => {
                    self.show_palette = false;
                    self.execute_command(id);
                }
                None => {}
            }
        } else if key.code == KeyCode::Char('p') 
               && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.show_palette = true;
        }
    }

    fn draw(&mut self, f: &mut Frame) {
        if self.show_palette {
            CommandPalette.render(f.area(), f.buffer_mut(), &mut self.state);
        }
    }
}
```

完整示例见 [demo.rs](examples/demo.rs)。

## API 概览

### Command

命令数据结构：
- `id: &'static str` - 唯一标识
- `name: &'static str` - 命令名称
- `description: Option<&'static str>` - 描述
- `category: Option<&'static str>` - 类别
- `shortcut: Option<&'static str>` - 快捷键

### PaletteState

状态管理：
- `query: String` - 当前搜索词
- `selected: usize` - 选中索引

方法：
- `new(commands: Vec<Command>) -> Self` - 创建状态
- `handle_event(&mut self, event: &KeyEvent) -> Option<&'static str>` - 处理事件
  - `Some(id)` - 选中命令
  - `Some("")` - 取消（Esc）
  - `None` - 继续

### CommandPalette

StatefulWidget 实现，用于渲染命令面板。

## 查询语法

### 基本搜索
- 普通词：匹配名称、描述、类别、快捷键
- 多词：空格分隔，AND 逻辑

### 类别过滤
- `cat:类别名` 或 `category:类别名`
- `@类别名` - 简写形式

### 拼音搜索
- 全拼：`shuaxin` 匹配 "刷新"
- 首字母：`sx` 匹配 "刷新"

### 示例
```
笔记           # 搜索笔记相关
shuaxin        # 拼音搜索"刷新"
sx             # 首字母搜索
@笔记          # 类别过滤
cat:笔记 新建   # 组合搜索
```

## 搜索优先级

按匹配质量排序（分数越低越靠前）：
1. 名称精确匹配
2. 名称拼音全拼
3. 名称拼音首字母
4. 快捷键匹配
5. 描述匹配
6. 描述拼音
7. 类别匹配
8. 类别拼音
9. 子序列匹配

## 性能

| 命令数量 | 首次搜索 | 增量搜索 | 内存占用 |
|---------|---------|---------|---------|
| 100     | < 1ms   | < 0.1ms | ~50KB   |
| 1,000   | < 5ms   | < 0.5ms | ~500KB  |
| 10,000  | < 20ms  | < 2ms   | ~5MB    |

## 测试

```bash
cargo test
```

## 许可

MIT
