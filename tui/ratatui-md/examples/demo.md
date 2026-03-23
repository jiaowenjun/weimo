---
id: 1036
ct: 2026-01-21T01:48:01.286095Z
mt: 2026-01-23T02:02:51.004649Z
tags:
  - test
---

#test/demo #markdown

# ratatui-md
把 Markdown 渲染成 `ratatui::text::Text`，然后用 Ratatui 的 `Paragraph` 等组件显示。

## 标题（不再支持属性）
标题末尾的 `{#id .class key=value}` 不再被解析为属性，会作为普通文本显示。

##常用语法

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

下面是 fenced code block。启用 `--features fenced-code-highlight` 时会使用 syntect 做语法着色（仅影响围栏代码块内部；不影响 Markdown 本身的解析/渲染样式）。

```rust
use ratatui::widgets::Paragraph;

fn main() {
    let md = "# hello\n\n- a\n- b\n";
    let text = ratatui_md::from_str(md);
    let _p = Paragraph::new(text);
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
