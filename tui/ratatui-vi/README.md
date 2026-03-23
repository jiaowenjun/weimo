# ratatui-vi

一个小型的 Vi 风格编辑内核：输入按键 → 更新 `ViEditor` → 返回 `ViEffect`（保存/退出/提示/确认等副作用由宿主应用处理）。

同时提供可选的 ratatui 组件 `Textarea`，用于在 TUI 中渲染文本、行号与光标。

## 特性

- 模式：Normal / Insert / Cmdline / Visual（Char/Line）（`:w`、`:q`、`:wq`、`:s`、`:%s`）
- Operator-Pending：`d/c/y` + motion，支持数字计数前缀（如 `d2w`、`3G`）
- 常用编辑：`dd/yy`、`x/X`、`p/P`（支持计数）、`u` 撤销、`Ctrl+R` 重做
- 查找移动：`f/F/t/T` 与 `;` / `,` 重复（含计数）
- 可选集成：
  - `tui`：Ratatui `Textarea` widget、`CursorBlink`，以及 crossterm `ViKey::from(KeyEvent)` 转换
  - （demo）Markdown 高亮：示例中使用 `ratatui-md` 做渲染/高亮，运行时用按键切换（不是本 crate 的 feature）

## 安装

```toml
[dependencies]
ratatui-vi = "0.1.0"
```

默认启用 feature：`tui`。

只使用纯编辑内核（不引入终端/TUI 依赖）：

```toml
ratatui-vi = { version = "0.1.0", default-features = false }
```

显式开启需要的 features：

```toml
ratatui-vi = { version = "0.1.0", default-features = false, features = ["tui"] }
```

## 快速开始（集成到你的应用）

核心流程：把输入按键转成 `ViKey`，交给 `ViEditor::handle_key`，并消费返回的 `ViEffect`。

```rust
use ratatui_vi::{ViEditor, ViEffect, ViKey};

fn on_key(editor: &mut ViEditor, key: ViKey) -> bool {
    let effects = editor.handle_key(key);
    for eff in effects {
        match eff {
            ViEffect::RequestSave { exit_after } => {
                if exit_after {
                    return true;
                }
            }
            ViEffect::RequestExit => return true,
            ViEffect::OpenConfirmDiscard => {
            }
            ViEffect::Status(msg) => {
                let _ = msg;
            }
        }
    }
    false
}
```

宿主应用通常需要做两件事：

- 在收到 `ViEffect::RequestSave` 时，将 `editor.buffer().text()` 写入文件，成功后调用 `editor.clear_dirty()`。
- 在收到 `ViEffect::OpenConfirmDiscard` 时，弹出确认框并根据用户选择决定是否退出。

如果你启用了 `tui`，可以直接从 `KeyEvent` 转换：

```rust
use crossterm::event::KeyEvent;
use ratatui_vi::ViKey;

fn to_vi_key(ke: KeyEvent) -> ViKey {
    ViKey::from(ke)
}
```

如果你需要支持长文本粘贴（Insert 模式），可以调用 `ViEditor::handle_paste(text)`（demo 里通过 bracketed paste 触发）。

如果你在 ratatui 中渲染（feature `tui`）：

```rust
use ratatui::widgets::Widget;
use ratatui_vi::{Textarea, ViEditor};

fn render(area: ratatui::layout::Rect, buf: &mut ratatui::buffer::Buffer, editor: &ViEditor) {
    Textarea::new(editor).render(area, buf);
}
```

### INSERT 模式竖线光标（宿主配置）

`ratatui-vi` 不直接控制终端光标形状（block / bar / underline）。如果你希望在 INSERT 模式显示竖线光标，需要由宿主应用（终端后端）在模式切换时设置光标样式。

使用 `crossterm` 时可以这样做（示例同 demo 的做法）：

```rust
use std::io;

use crossterm::{cursor::SetCursorStyle, execute};
use ratatui_vi::{ViEditor, ViMode};

fn apply_cursor_style<W: io::Write>(w: &mut W, editor: &ViEditor) -> io::Result<()> {
    let style = match editor.mode() {
        ViMode::Insert => SetCursorStyle::SteadyBar,
        ViMode::Normal | ViMode::Cmdline | ViMode::VisualLine | ViMode::VisualChar => {
            SetCursorStyle::DefaultUserShape
        }
    };
    execute!(w, style)?;
    Ok(())
}
```

如果你在 INSERT 模式希望使用“真实终端光标”（并避免 `Textarea` 在 buffer 内再绘制一个反色光标格子），可以在渲染时：

```rust
use ratatui_vi::{Textarea, ViEditor, ViMode};

fn render(f: &mut ratatui::Frame<'_>, area: ratatui::layout::Rect, editor: &ViEditor) {
    let insert_mode = editor.mode() == ViMode::Insert;
    let textarea = Textarea::new(editor).cursor_visible(!insert_mode);
    let cursor_pos = if insert_mode {
        textarea.cursor_position(area)
    } else {
        None
    };
    f.render_widget(textarea, area);
    if let Some(pos) = cursor_pos {
        f.set_cursor_position(pos);
    }
}
```

## 配置

默认配置文件路径：`~/.config/ratatui-vi/config.toml`。

当该文件不存在时，程序会自动创建目录并写入一份默认配置（来源于仓库根目录的 `config.toml`），然后再读取。

示例：

```toml
[editor.shortcuts]
save = "<C-s>"
format = "<C-f>"

[tui]
cursor_blink_ms = 1000
```

## Demo

本仓库提供一个交互式 demo：`examples/demo.rs`。

运行：

```bash
cargo run --example demo
```

demo 内置 Markdown 高亮开关：运行时按 `Ctrl+H` 切换 ON/OFF。

可选参数：

```bash
cargo run --example demo -- --file demo.txt
```

如果你在构建时关闭了默认 features（例如 `--no-default-features`），则需要显式启用 UI 相关 features：

```bash
cargo run --example demo --no-default-features --features "tui"
```

demo 中 `ViEffect` 的处理、保存逻辑、确认丢弃等宿主职责，见 `examples/demo.rs` 的 `handle_effects`。

### Demo 按键

- 应用层：F1（或 Normal 模式下 `?`）打开帮助；Ctrl+L 切换行号
- 保存/退出：`:w`、`:q`、`:wq`，以及任意模式 `Ctrl+S`
- 显示：Ctrl+H 切换 Markdown 高亮

## 按键与命令（当前已支持）

- Normal（移动）
  - h/j/k/l 或方向键
  - 0、^、$
  - w/W、e/E、b/B
  - `{count}gg`、`{count}G`
  - `{count}{`、`{count}}`、`%`
  - f/F/t/T + `{count}`，以及 `;`（重复）/ `,`（反向重复）
- Normal（编辑）
  - 进入 Insert：i/a/A/I/o/O/S
  - 删除/替换：`{count}x`、`{count}X`、`{count}r{char}`、`{count}J`
  - 行/字符操作：`dd`、`yy`、`D`、`Y`、`p/P`（支持计数）
  - operator：`d/c/y` + motion（例如 `dw`、`d$`、`y2w`、`c3G`）
  - 撤销/重做：u、Ctrl+R
- Insert
  - 普通字符插入、Enter/Backspace/Delete
  - Esc 返回 Normal
- Cmdline
  - `:` 进入；支持 `:w`、`:q`、`:wq`、`:s`、`:%s`
  - Esc 取消
- Visual
  - 进入/退出：`v`（字符选择）、`V`（行选择）、Esc 退出
  - 操作：`d/c/y` 对选区生效（支持计数前缀）

## API 概览

- `ViEditor`：编辑器状态机（Normal/Insert/Cmdline/Visual），入口 `handle_key(ViKey) -> Vec<ViEffect>`
- `TextBuffer`：文本与光标模型（读写文本、移动光标等）
- `ViKey`/`ViKeyCode`/`Modifiers`：与 UI 框架解耦的按键表示（feature `tui` 提供 `From<KeyEvent>`）
- `ViEffect`：把需要副作用的事交给宿主应用处理（保存、退出、提示、确认丢弃）
- `Textarea`（feature `tui`）：ratatui widget，用 `Textarea::new(&editor)` 或 `Textarea::new(&buffer)` 渲染

## 贡献

见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## License

MIT，见 [LICENSE](LICENSE)。
