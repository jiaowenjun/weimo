# ratatui-expanded-clear

`ratatui-expanded-clear` 提供一个小型组件：在渲染内部 widget 前，先对扩展后的区域执行 `Clear`。

## 公开 API

- `expand_rect(rect, bounds, top, bottom, left, right) -> Rect`
- `ExpandedClear<W>`
  - `ExpandedClear::new(inner)`
  - `.bounds(bounds)`
  - `.expand(top, bottom, left, right)`
  - 实现 `Widget`

## 安装

```toml
[dependencies]
ratatui-expanded-clear = { path = "../ratatui-expanded-clear" }
```

## 最小示例

```rust
use ratatui::{layout::Rect, widgets::Block};
use ratatui_expanded_clear::ExpandedClear;

fn render(area: Rect, bounds: Rect) -> ExpandedClear<Block<'static>> {
    ExpandedClear::new(Block::default())
        .bounds(bounds)
        .expand(1, 1, 2, 2)
}
```
