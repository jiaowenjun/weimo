# ratatui-expanded-clear

`ratatui-expanded-clear` 提供一个很小的 `ratatui` 包装组件：在渲染内部 widget 之前，先对扩展后的区域执行 `Clear`。它特别适合弹窗、浮层和遮罩式组件，能减少边缘残影或重绘瑕疵。

## 公开 API

- `expand_rect(rect, bounds, top, bottom, left, right) -> Rect`
- `ExpandedClear<W>`
  - `ExpandedClear::new(inner)`
  - `.bounds(bounds)`：限定扩展后的清理边界；不传时默认使用当前 `area`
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
