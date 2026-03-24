# ratatui-vi

`ratatui-vi` 提供 Vi 风格编辑内核，并可选集成 ratatui 组件。

## 公开 API（按模块分组）

- 编辑核心：`ViEditor`、`ViEffect`、`ViMode`
- 输入事件：`ViKey`、`ViKeyCode`、`Modifiers`
- 缓冲与编辑：`TextBuffer`、`EditInput`
- 命令与动作：`Command`、`CmdlineAction`、`CmdlineKind`、`InsertStart`、`Operator`、`RangeSpec`
- 光标/选择：`CursorPos`、`Selection`、`Count`、`compute_selection`
- 查找与移动：`Motion`、`MotionFlags`、`WordKind`、`FindDir`、`SearchDir`、`SearchState`、`search`、`search_next`
- 文本对象：`TextObject`、`compute_text_object_selection`
- 寄存器：`RegisterId`、`RegisterKind`
- 配置：`Config`、`EditorConfig`、`EditorShortcuts`、`TuiConfig`、`KeyChord`、`KeyChordByPlatform`

启用 `tui` feature 时还会导出：

- `Textarea`、`TextView`、`TextareaCache`
- `CursorBlink`
- 高亮相关类型：`HighlightQuery`、`HighlightPattern`、`HighlightScope`、`HighlightPerLine`、`SourceHighlightHook`
- 叠加渲染辅助：`StylePatch`、`StyledSpan`、`spans_from_text`

## Features

- 默认：`tui`
- 仅使用编辑内核（不启用 TUI 依赖）：

```toml
ratatui-vi = { path = "../ratatui-vi", default-features = false }
```

- 显式启用 `tui`：

```toml
ratatui-vi = { path = "../ratatui-vi", default-features = false, features = ["tui"] }
```

## 最小示例

```rust
use ratatui_vi::{ViEditor, ViEffect, ViKey};

fn on_key(editor: &mut ViEditor, key: ViKey) -> bool {
    for effect in editor.handle_key(key) {
        match effect {
            ViEffect::RequestExit => return true,
            ViEffect::RequestSave { exit_after } if exit_after => return true,
            _ => {}
        }
    }
    false
}
```
