# weimo-cli

`weimo-cli` 是 Weimo 的终端客户端，通过 HTTP 调用 [`weimo-server`](../../weimo-server/README.md)，提供登录、注册、标签浏览、笔记预览和 Vim 风格编辑。

## 当前能力

- 登录 / 注册界面
- 主界面：统计面板、标签树、笔记列表
- 左侧边栏显示 / 隐藏
- 标签选择浮层、帮助浮层、确认对话框
- Markdown 笔记预览浮层与全屏预览
- Vim 风格笔记编辑（基于 `ratatui-vi`）
- 命令面板（`Ctrl+P`，支持中文 / 拼音 / 分类过滤）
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
cd tui/weimo-cli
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

升级后如果本地仍保留旧的 `weimo-tui` 配置或会话目录，程序会自动从旧目录读取并迁移到新目录。

本地会话保存在同目录下的 `session.json`。

常用配置项：

```toml
[api]
base_url = "http://localhost:8000/"

[keymap.global]
open_palette = { default = "Ctrl+P" }
toggle_help = { default = "Ctrl+H" }

[keymap.screen.main]
toggle_sidebar = { default = "p" }
select_tag = { default = "t" }
focus_memos = { default = "Esc" }
```

除 API 地址外，界面布局和快捷键也都可以在配置文件中调整。完整默认模板见 [`config.toml`](./config.toml)。

## 快捷键优先级规范

后续涉及快捷键展示、帮助文案、状态栏排序或默认键位调整时，统一遵循 [`docs/shortcut-priority.md`](./docs/shortcut-priority.md)。

## 快捷键配置说明

- 支持 OS 覆盖：`macos` / `windows` / `linux` / `unix`
- 支持一个动作绑定多个快捷键
- 支持序列键，例如 `g g`
- 实际生效的键位以你的本地配置和应用内帮助为准

## 交互概览

以下为默认快捷键。

### 全局

- `Ctrl+P`：打开命令面板
- `Ctrl+H`：打开帮助
- `Ctrl+C`：退出程序

### 主界面

- `p`：显示/隐藏左侧边栏
- `t`：选择标签
  - 左侧边栏显示时：直接切换到标签树焦点
  - 左侧边栏隐藏时：弹出标签选择浮层
- `Esc`：从标签面板返回笔记列表
- `r`：刷新标签与笔记
- `n`：新建笔记
- `e`：编辑当前笔记
- `d`：删除当前笔记（需确认）
- `L`：退出登录

### 标签树

- `j` / `k`：上下移动
- `J` / `K`：下一个 / 上一个同级节点
- `h` / `l`：折叠 / 展开
- `Enter`：切换到当前标签，并切换到笔记列表

### 笔记列表

- `j` / `k`：上下移动
- `PageUp` / `PageDown`：翻页
- `g g`：跳到顶部
- `G`：跳到当前已加载列表底部
- `Space`：打开笔记预览
- `t`：切到标签树；若左侧边栏隐藏，则打开标签选择浮层

### 笔记预览浮层

- `Esc`：关闭
- `f`：全屏 / 退出全屏
- `h` / `l`：上一篇 / 下一篇
- `j` / `k`：滚动
- `PageUp` / `PageDown`：翻页
- `g g`：跳到已加载第一篇
- `G`：跳到已加载最后一篇

预览面板会在最后一行以 `#tag/path` 形式显示标签，并与编辑器中的标签书写样式保持一致。

### 编辑器

- 使用 Vim 风格编辑
- `:w`：保存
- `:wq`：保存并退出
- `:q`：退出
- 普通模式下 `Esc`：退出编辑器；如果有未保存修改，会弹出确认框

编辑器标题提示为“最后一行可写 `#tag`”。当前实现中，笔记标签写在最后一行，支持 `#tag/path` 形式。

## 本地会话

- 如果 refresh token 仍有效，启动时会尝试自动登录
- 退出登录后会清理本地会话信息

## 说明

- README 只描述当前默认行为
- 如果修改了配置文件中的 keymap，请以你的本地配置为准
- 最准确的键位与交互说明以应用内帮助为准：进入程序后按 `Ctrl+H`

## 开发约定

- 状态栏展示规范见 [`docs/status-bar-spec.md`](./docs/status-bar-spec.md)
- 以后凡是修改状态栏信息展示，先修订该规范文档，再修改实现代码和测试
