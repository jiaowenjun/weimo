# weimo-cli

`weimo-cli` 是 Weimo 的终端客户端，通过 HTTP 调用 [`weimo-server`](../weimo-server/README.md)，提供登录、注册、工作区浏览、笔记预览和 Vim 风格编辑。

## 当前能力

- 登录 / 注册界面
- 单工作区主界面：`Sidebar + Memo List + Preview`
- 底部 `Command Dock`
  - 默认折叠为 1 行提示
  - `Ctrl+P` 展开命令输入与候选列表
  - 支持中文 / 拼音 / 分类过滤
- 宽屏预览停靠、窄屏预览浮层
- 宽屏编辑器浮层、命令驱动的编辑器全屏模式
- `Memo List` 内 `/` 触发的全文搜索，默认继承当前标签范围
- 标签选择浮层、帮助浮层、确认对话框
- 本地会话保存与自动登录恢复

## 运行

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

[ui.markdown_preview]
padding = 2
```

完整默认模板见 [`config.toml`](./config.toml)。

## 工作区布局

主流程只有三个 screen：

- `Login`
- `Register`
- `Workspace`

`Workspace` 中的主要 pane 是：

- `Sidebar`：标签树
- `Memo List`
- `Preview`

视觉上保留圆角边框，但标题和高亮被压缩成更轻的层级，主注意力落在列表和正文内容上。

宽度规则：

- `width >= 120`：预览默认以右侧 dock 形式展示
- `90 <= width < 120`：保留侧栏，预览改为 overlay
- `width < 90`：侧栏自动隐藏，`t` 打开标签选择浮层

编辑器规则：

- 宽屏默认以 `Editor Overlay` 打开
- 较窄宽度自动进入 `Editor Fullscreen`
- 通过命令栏命令可在 `Overlay` 与 `Fullscreen` 间切换

## 交互概览

以下为默认快捷键。

### 全局

- `Ctrl+P`：聚焦 / 展开 `Command Dock`
- `Ctrl+H`：打开帮助
- `Ctrl+C`：退出程序

### 工作区

- `t`：从笔记列表切到标签树；若侧栏不可见则打开标签选择浮层
- `Esc`：从标签树回到笔记列表
- `/`：在当前标签范围内搜索笔记全文；若当前标签为空则搜索全部笔记
- `Space`：打开当前笔记预览
- `n`：新建笔记
- `e`：编辑当前笔记
- `d`：删除当前笔记
- `r`：刷新标签与笔记
- `L`：退出登录

### 标签树

- `j / k`：上下移动
- `J / K`：切换同级
- `h / l`：折叠 / 展开
- `Enter`：切换到当前标签并返回笔记列表

### 笔记列表

- `j / k`：上下移动
- `PageUp / PageDown`：翻页
- `g g`：跳到顶部
- `G`：跳到当前已加载列表底部
- `/`：进入笔记搜索输入态
- `Enter`：应用当前搜索
- `Esc`：取消搜索输入；若当前已应用搜索则清除搜索
- `Space`：打开预览

### 预览

- `Esc`：关闭预览
- `f`：全屏 / 退出全屏
- `h / l`：上一篇 / 下一篇
- `j / k`：滚动
- `PageUp / PageDown`：翻页
- `g g`：跳到已加载第一篇
- `G`：跳到已加载最后一篇

预览会在最后一行以 `#tag/path` 形式展示标签，并与编辑器中的标签书写样式保持一致。
如果当前宽度允许右侧停靠预览，`Space` 打开后会直接聚焦到该预览面板。

### 编辑器

- 使用 Vim 风格编辑
- `:w`：保存
- `:wq`：保存并退出
- `:q`：退出
- 非 Normal 模式下 `Esc`：先回到 Normal
- Normal 模式下 `Esc`：关闭编辑器；有未保存修改时弹出确认框
- 笔记标签写在最后一行，支持 `#tag/path` 形式与补全

### 命令栏

- 折叠态左侧只显示当前焦点所在界面
- 编辑器激活时，左侧会补充当前模式或 Ex 命令，以及当前行列号
- 折叠态右侧只显示 3 个基础键：帮助、退出当前界面、基本导航
- 预览态右侧导航提示使用 `h / l`
- 编辑器普通模式右侧显示 `h / j / k / l`，插入模式只显示 `Esc`
- `Ctrl+P`：展开 / 收起
- 输入关键字：筛选命令
- `j / k`：切换候选
- `Enter`：执行命令
- 可用命令包含：
  - `refresh_all`
  - `new_memo`
  - `edit_memo`
  - `open_editor_fullscreen`
  - `restore_editor_overlay`

## Esc 优先级

`Esc` 在工作区中的回退顺序固定为：

1. `Confirm / Help / TagPicker`
2. 已展开的 `Command Dock`
3. `Preview Fullscreen`
4. `Editor`
5. `Preview Docked`
6. 返回 `Memo List`

补充：

- `Memo List` 已应用搜索时，`Esc` 会先清除搜索，再回到普通列表
- `Memo List` 搜索输入态下，`Esc` 只取消当前输入，不影响已应用结果

## 本地会话

- 如果 refresh token 仍有效，启动时会尝试自动登录
- 退出登录后会清理本地会话信息

## 说明

- README 只描述默认行为
- 如果修改了配置文件中的 keymap，请以你的本地配置为准
- 最准确的键位与交互说明以应用内帮助为准：进入程序后按 `Ctrl+H`

## 开发约定

- 重构前文档总览见 [`docs/pre-refactor-summary.md`](./docs/pre-refactor-summary.md)
- 架构现状见 [`docs/架构现状.md`](./docs/架构现状.md)
- 重构路线图见 [`docs/重构路线图.md`](./docs/重构路线图.md)
- 快捷键优先级规范见 [`docs/shortcut-priority.md`](./docs/shortcut-priority.md)
- `Command Dock` 与底栏规范见 [`docs/status-bar-spec.md`](./docs/status-bar-spec.md)
- 以后凡是修改命令栏、帮助文案、默认键位或底栏提示，先修订文档，再修改实现代码和测试
