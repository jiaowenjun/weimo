# ratatui-md

`ratatui-md` 提供 Markdown 到 `ratatui::text::Text` 的渲染能力。

## 公开 API

- `render(input: &str) -> Text`
- `render_source(input: &str) -> Text`
- `format(input: &str) -> String`

## Features

- 默认启用：`fenced-code-highlight`
- 可选关闭默认 feature，仅使用基础渲染：

```toml
ratatui-md = { path = "../ratatui-md", default-features = false }
```

## 安装

```toml
[dependencies]
ratatui-md = { path = "../ratatui-md" }
```

## 最小示例

```rust
use ratatui_md::{format, render, render_source};

fn preview(md: &str) {
    let _preview = render(md);
    let _source = render_source(md);
    let _formatted = format(md);
}
```
