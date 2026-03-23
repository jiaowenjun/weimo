# ratatui-md

把 Markdown 渲染成 Ratatui 的 `Text`（`ratatui::text::Text`）。

对外 API 极简化为三条能力：

- 预览渲染：`ratatui_md::render`
- 源码高亮：`ratatui_md::render_source`
- 源码格式化：`ratatui_md::format`

## 性能与使用建议

- `render` 与 `render_source` 都会按输入的 Markdown 全量解析并生成新的 `Text`，开销大致与输入长度、结构复杂度（尤其是代码块数量）成正比
- 不要在每一帧 UI 重绘时无条件调用；推荐只在 Markdown 内容变化时重新调用，并缓存结果用于后续绘制
- `render` 面向“预览/阅读”视图：会对 Markdown 结构进行排版与样式化（标题、列表、表格、链接等）
- `render_source` 面向“源码窗格/编辑器”视图：保持每一行的纯文本内容与输入一致（仅叠加样式），便于与行号/光标同步
- 首次调用可能触发一次性配置加载（读取/创建默认 `config.toml`）；之后会缓存，不会在每次调用时做文件 IO

## 安装

```toml
[dependencies]
ratatui-md = "0.1"
```

Crate 名称是 `ratatui-md`，代码中通过 `ratatui_md` 引用：

```rust
use ratatui_md::render;
```

## 快速上手（渲染）

```rust
use ratatui::widgets::Paragraph;

fn ui(frame: &mut ratatui::Frame, area: ratatui::layout::Rect, md: &str) {
    let text = ratatui_md::render(md);
    frame.render_widget(Paragraph::new(text), area);
}
```

## 源码高亮

把 Markdown 源码渲染成“高亮后的 `Text`”：

```rust
let md = "# Title\nsee `code` and [link](https://example.com)\n";
let highlighted = ratatui_md::render_source(md);
```

`render_source` 适合在“内容变化事件”（编辑/文件刷新）时触发更新，然后在 UI 重绘中复用高亮后的 `Text`。

## 源码格式化

把 Markdown 源码格式化为一个新的字符串（当前实现以“基础格式化 + pipe table 对齐”为主）：

```rust
let md = "|a|bb|\n|:--|--:|\n|1| 2|\n";
let formatted = ratatui_md::format(md);
```

注意：`format` 会改写文本内容；而 `render_source` 保持每一行的纯文本内容与输入一致（仅叠加样式）。

## 运行 Demo

仓库提供了一个可交互 demo（`examples/demo.rs`），左侧显示 Markdown 源码、右侧显示渲染预览。

```bash
cargo run --example demo
```

加载你自己的 Markdown 文件：

```bash
cargo run --example demo -- path/to/file.md
```

按键：

- `q` 退出
- `j/k` 或 `↑/↓` 滚动
- `Tab` 切换焦点（source/rendered）
- `s` 显示/隐藏 source
- `h` 开启/关闭 source 高亮
- `f` 切换 source 的 raw/formatted 视图

## 可选特性

### `fenced-code-highlight`

为 Markdown 围栏代码块（```lang）内部的代码增加语法着色（基于 `syntect`，并通过 `ansi-to-tui` 转为 Ratatui `Text`）。
仅影响围栏代码块内部的语法着色；不影响 Markdown 本身的解析/渲染样式。
在大文档或代码块较多时可能带来明显的额外开销；如需更快的渲染速度或更小的依赖体积，可禁用该特性。

默认启用。禁用方式：

```toml
[dependencies]
ratatui-md = { version = "0.1", default-features = false }
```

## 开发

```bash
cargo test
cargo test --no-default-features
```
