# weimo-cli

`weimo-cli` 是 Weimo 的终端客户端，通过 HTTP 调用 [`weimo-server`](../weimo-server/README.md)，提供登录、注册、工作台浏览、Markdown 预览和 Vim 风格编辑。

与 CLI 强相关的 `ratatui` 组件现已收敛在 [`src/tui/`](./src/tui/) 目录下，通过 [`src/tui/mod.rs`](./src/tui/mod.rs) 编译为 `weimo-cli` 内部模块，不再单独作为 Cargo 项目维护。

## 当前能力

- 登录 / 注册界面
- 单工作区主界面：`Sidebar + Memo List + Preview`
- 底部 `Command Dock`
  - 默认折叠为 1 行提示
  - `Ctrl+P` 展开命令输入与候选列表
  - 支持中文 / 拼音 / 分类过滤
- 宽屏预览停靠、窄屏预览浮层
- 宽屏编辑器浮层、命令驱动的编辑器全屏模式
- `Memo List` 内 `/` 触发全文搜索，默认继承当前标签范围
- 标签选择浮层、帮助浮层、确认对话框
- 本地会话保存与自动登录恢复

## 启动

从 workspace 根目录：

```bash
# 启动后端
cargo run -p weimo-server

# 另一个终端启动 TUI
cargo run -p weimo-cli
```

也可以进入子目录运行：

```bash
cd weimo-cli
cargo run
```

## CLI

当前公开命令行参数只有：

- `-v`, `--version`：显示版本信息并退出

## 后端地址

后端 API 地址的优先级如下：

1. 环境变量 `WEIMO_API_BASE_URL`
2. 配置文件 `api.base_url`
3. 程序默认值 `http://localhost:8000/`

示例：

```bash
WEIMO_API_BASE_URL="http://localhost:8000" cargo run -p weimo-cli
```

## 配置文件

首次启动时，程序会自动写入默认配置模板：

- `$XDG_CONFIG_HOME/weimo-cli/config.toml`
- 或 `~/.config/weimo-cli/config.toml`

本地会话保存在同目录下的 `session.json`。

常用配置项：

```toml
[api]
base_url = "http://localhost:8000/"

[keymap.global]
focus_command_dock = { default = "Ctrl+P" }
toggle_help = { default = "Ctrl+H" }

[ui.main]
sidebar_width = 30

[ui.command_dock]
compact_max_width = 79
collapsed_height = 1
expanded_height = 7
compact_expanded_height = 5

[ui.workspace]
preview_dock_min_width = 120
preview_dock_width_ratio = { num = 2, den = 5 }

[ui.editor]
overlay_width_ratio = { num = 4, den = 5 }
overlay_height_ratio = { num = 41, den = 50 }
```

完整默认模板见 [`config.toml`](./config.toml)。

## 交互概览

### 全局

- `Ctrl+P`：聚焦 / 展开 `Command Dock`
- `Ctrl+H`：打开帮助
- `Ctrl+C`：退出程序

### 工作区

- `t`：切到标签树；若侧栏不可见则打开标签选择浮层
- `/`：在当前标签范围内搜索 memo
- `Space`：打开当前 memo 预览
- `n`：新建 memo
- `e`：编辑当前 memo
- `d`：删除当前 memo
- `r`：刷新标签与 memo
- `L`：退出登录

### 编辑器

- Vim 风格编辑
- `:w`：保存
- `:wq`：保存并退出
- `:q`：退出
- 标签写在最后一行，支持 `#tag/path` 补全

### 宽度规则

- `width >= 120`：预览默认右侧停靠
- `90 <= width < 120`：保留侧栏，预览改为浮层
- `width < 90`：侧栏自动隐藏，`t` 打开标签选择器

## 文档导航

- 项目专题索引：[`docs/README.md`](./docs/README.md)
- 文档规范：[`../docs/项目文档规范.md`](../docs/项目文档规范.md)
- 架构现状：[`docs/架构现状.md`](./docs/架构现状.md)
- 界面设计：[`docs/ui-design.md`](./docs/ui-design.md)
- 重构路线图：[`docs/重构路线图.md`](./docs/重构路线图.md)
- 快捷键优先级：[`docs/shortcut-priority.md`](./docs/shortcut-priority.md)
- `Command Dock` 规范：[`docs/status-bar-spec.md`](./docs/status-bar-spec.md)
- 联调参考：[`docs/reference/curl-test.md`](./docs/reference/curl-test.md)
- 内部 TUI 子模块：
  [`src/tui/ratatui_command_palette/README.md`](./src/tui/ratatui_command_palette/README.md)、
  [`src/tui/ratatui_expanded_clear/README.md`](./src/tui/ratatui_expanded_clear/README.md)、
  [`src/tui/ratatui_md/README.md`](./src/tui/ratatui_md/README.md)、
  [`src/tui/ratatui_tree/README.md`](./src/tui/ratatui_tree/README.md)、
  [`src/tui/ratatui_vi/README.md`](./src/tui/ratatui_vi/README.md)
- 仓库总览：[`../README.md`](../README.md)
- 关联项目：
  [`../weimo-server/README.md`](../weimo-server/README.md)、
  [`../weimo-react/README.md`](../weimo-react/README.md)、
  [`../weimo-mac/README.md`](../weimo-mac/README.md)
