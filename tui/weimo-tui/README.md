# weimo-tui

基于 Terminal UI 的 Weimo 客户端，通过 REST API 与 `weimo-server` 通信。

## 功能一览

- 登录 / 注册；支持自动登录（本地 session）
- 标签树筛选 + 笔记列表浏览（含刷新与分页加载）
- Markdown 预览浮层：滚动 / 翻页 / 全屏，支持上一篇 / 下一篇
- 新建 / 编辑 / 删除笔记（删除、丢弃修改等操作会二次确认）
- 内置 Vi 风格编辑器：编辑 / 预览模式一键切换（F2）
- 命令面板（Ctrl+P）与帮助（? / F1），多数界面可随时呼出

## 运行

需要已安装 Rust 工具链，并确保 `weimo-server` 可通过 HTTP 访问。

1. 启动后端：

```bash
cd weimo-server
cargo run
```

2. 启动 TUI：

```bash
cd weimo-tui
cargo run
```

可通过环境变量修改后端地址：

```bash
WEIMO_API_BASE_URL=http://localhost:8000 cargo run
```

## 配置

- **后端地址优先级**：`WEIMO_API_BASE_URL` 环境变量 > 配置文件 > 默认 `http://localhost:8000/`
- **配置文件位置**：
  - `$XDG_CONFIG_HOME/weimo-tui/config.toml`
  - 或 `~/.config/weimo-tui/config.toml`
- **首次运行**：若配置文件不存在，会自动写入默认配置模板；你也可以只写入关心的字段进行覆盖

最小示例：

```toml
[api]
base_url = "http://localhost:8000/"
```

## 本地数据

- **自动登录**：会在配置目录下保存 `session.json`（包含 refresh token 与后端地址信息）
- **清除本地登录信息**：
  - 登录界面：`Ctrl+D`
  - 已登录：主界面或预览浮层按 `L` 退出登录（同时清除本地 session）

## 快捷键

完整快捷键以界面内的帮助为准：按 `?` / `F1` 打开帮助（再次按下或 `Esc` 关闭）。

### 全局

- `Ctrl+C`：退出
- `Ctrl+P`：命令面板（输入可过滤，`Enter` 执行，`Esc` 关闭；支持 `cat:xxx` 按类别过滤）
- `?` / `F1`：帮助；帮助内支持 `↑/↓` 或 `j/k`、`PgUp/PgDn`、`g/G`、`Home/End` 滚动
- 确认弹窗：`y` / `Enter` 确认，`n` / `Esc` 取消

### 登录

- `Tab` / `Shift+Tab`：切换用户名 / 密码输入框
- `Enter`：登录
- `Ctrl+G`：前往注册
- `Ctrl+R`：清空输入
- `Ctrl+D`：清除本地登录信息（session）
- `q`：退出

### 注册

- `Tab` / `Shift+Tab`：切换输入框
- `Enter`：注册
- `Esc`：返回登录

### 主界面

- `t` / `m`：切到标签树 / 笔记列表焦点；`Tab` / `Shift+Tab` 在两者间切换
- 标签树：方向键导航；`Enter` 激活标签（过滤笔记）；`Esc` 切回笔记列表
- 笔记列表：
  - `↑/↓` 或 `j/k`：移动选中项
  - `PgUp/PgDn`：按页移动
  - `gg` / `Home`：跳到已加载的第一条；`G` / `End`：跳到已加载的最后一条
  - `Enter` / `Space`：打开笔记预览浮层
- `n`：新建笔记；`e`：编辑；`d`：删除（确认）；`r`：刷新
- `L`：退出登录；`q`：退出

### 笔记预览浮层

- `Esc`：关闭预览；`f`：全屏切换
- `h` / `l`：上一篇 / 下一篇（并同步主列表选中）
- 滚动：`↑/↓` 或 `j/k`、`PgUp/PgDn`、`Home/End`
- `gg`：跳到已加载第一条并打开预览；`G`：跳到已加载最后一条并打开预览
- `n/e/d/r/L`：新建 / 编辑 / 删除 / 刷新 / 退出登录（同主界面）

### 编辑器

- `keymap.screen.editor.toggle_preview`（默认 `Ctrl+E`）：编辑 / 预览模式切换
- 预览模式：`↑/↓` 或 `j/k`、`PgUp/PgDn`、`g/G` 滚动；`Esc`（`keymap.screen.editor.preview_exit`）回到编辑模式
- 编辑模式：Vi 风格（示例：`:w` 保存，`:wq` 保存并退出，`:q` 退出）；未保存修改退出会二次确认
