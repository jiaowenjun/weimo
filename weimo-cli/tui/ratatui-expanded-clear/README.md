# ratatui-expanded-clear

`ratatui-expanded-clear` 提供一个很小的 `ratatui` 包装组件：在渲染内部 widget 之前，先对扩展后的区域执行 `Clear`。它特别适合弹窗、浮层和遮罩式组件，能减少边缘残影或重绘瑕疵。

## 公开 API

- `expand_rect(rect, bounds, top, bottom, left, right) -> Rect`
- `ExpandedClear<W>`
  - `ExpandedClear::new(inner)`
  - `.bounds(bounds)`：限定扩展后的清理边界；不传时默认使用当前 `area`
  - `.expand(top, bottom, left, right)`
  - 实现 `Widget`

## 集成方式

该目录现在作为 `weimo-cli` 的内部模块维护，通过 `weimo-cli/src/tui/mod.rs` 接入。

## 最小示例

```rust
use crate::tui::ratatui_expanded_clear::ExpandedClear;
use ratatui::{layout::Rect, widgets::Block};

fn render(area: Rect, bounds: Rect) -> ExpandedClear<Block<'static>> {
    ExpandedClear::new(Block::default())
        .bounds(bounds)
        .expand(1, 1, 2, 2)
}
```
