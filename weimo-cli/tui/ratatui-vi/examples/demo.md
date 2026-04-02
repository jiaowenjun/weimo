---
id: 1036
ct: 2026-01-21T01:48:01.286095Z
mt: 2026-01-23T02:02:51.004649Z
tags:
  - test
---

# ratatui-md

把 Markdown 渲染成 `ratatui::text::Text`，然后用 Ratatui 的 `Paragraph` 等组件显示。

## 标题属性 {#heading-id .demo key=value}

这行标题包含 ID、class 与自定义属性，用于展示 `heading_meta()` 的样式处理。

## 常用语法

- **加粗**、*斜体*、~~删除线~~
- 行内代码：`let x = 1;`
- 上标/下标：E = mc^2^，H~2~O
- 任务列表：
  - [x] done
  - [ ] todo

> 这是一个引用块。
>
> - 引用里的列表
> - 仍然会保留 marker

链接示例：[Ratatui](https://github.com/ratatui/ratatui)

## 代码块

下面是 fenced code block。启用 `--features highlight-code` 时会使用 syntect 做高亮。

```rust
use ratatui::widgets::Paragraph;

fn main() {
    let md = "# hello\n\n- a\n- b\n";
    let rendered = ratatui_md::render(md);
    let _p1 = Paragraph::new(rendered);

    let highlighted = ratatui_md::render_source(md);
    let _p2 = Paragraph::new(highlighted);
}
```

```toml
[package]
name = "ratatui-md-demo"
edition = "2021"
```

## 表格

| 左对齐 | 居中 | 右对齐 |
|:--|:-:|--:|
| left | `mid` | [right](https://example.com) |
| 两只黄鹂鸣翠柳 | 一行白鹭上青天 | ✅ |

## 图片

![Ratatui logo](https://github.com/ratatui/ratatui/raw/master/assets/ratatui-logo.png)

## 脚注

这里有一个脚注引用[^1]，以及另一个[^note]。

[^1]: 第一条脚注，包含 **加粗** 与 [链接](https://example.com)。
[^note]:
    多行脚注定义。
    - 也可以有列表

## 定义列表

Term 1
: Definition 1

Term 2
: Definition 2 with `code`

## 数学

行内：$E=mc^2$，块级：

$$
\int_0^1 x^2 dx
$$

## HTML

<b>inline html</b>：<span style="color:red">red?</span>

<div>
block html <i>italic</i>
</div>
