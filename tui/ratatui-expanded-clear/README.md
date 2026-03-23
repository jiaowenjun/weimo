# ratatui-expanded-clear

一个很小的 ratatui 组件：在渲染 inner widget 之前，先对 **area 向四周扩边并 clamp 到 bounds 后的区域** 执行 `Clear`，用于悬浮层/弹窗覆盖背景防止残影。

## 用法

```rust
use ratatui::{widgets::Block, layout::Rect};
use ratatui_expanded_clear::ExpandedClear;

let bounds: Rect = f.area();
let area: Rect = /* 弹窗区域 */;

let block = Block::default();
f.render_widget(
    ExpandedClear::new(block).bounds(bounds).expand(1, 1, 1, 1),
    area,
);
```

## Demo

运行：

```bash
cargo run --example demo
```

按键：

- `m` 切换模式（direct / clear(area) / expanded_clear）
- `[` / `]` 调整 expand 值
- 方向键移动弹窗
- `q` / `Esc` 退出
