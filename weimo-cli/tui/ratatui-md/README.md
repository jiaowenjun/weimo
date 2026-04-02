# ratatui-md

`ratatui-md` 提供 Markdown 到 `ratatui::text::Text` 的渲染能力，同时也支持源码视图和 Markdown 格式化。

## 公开 API

- `render(input: &str) -> Text`
- `format(input: &str) -> String`
- `render_source(input: &str) -> Text`

含义如下：

- `render`：把 Markdown 渲染为可直接放进 `ratatui` 组件的 `Text`
- `format`：对 Markdown 文本做格式化
- `render_source`：把原始源码渲染成带高亮的 `Text`

## Features

- 默认启用：`fenced-code-highlight`
- 该 feature 会启用 `syntect` 和 `ansi-to-tui`，为 fenced code block 提供高亮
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
use ratatui::widgets::Paragraph;
use ratatui_md::{format, render, render_source};

fn preview(md: &str) {
    let preview = render(md);
    let source = render_source(md);
    let formatted = format(md);

    let _preview_widget = Paragraph::new(preview);
    let _source_widget = Paragraph::new(source);
    let _formatted = formatted;
}
```
