# weimo-tui

`weimo-tui` 是 Weimo 的终端客户端，通过 HTTP 调用 `weimo-server`。

## 运行

从 workspace 根目录：

```bash
# 启动后端
cargo run -p server

# 另一个终端启动 TUI
cargo run -p weimo-tui
```

也可以进入子目录运行：

```bash
cd tui/weimo-tui
cargo run
```

## CLI

当前公开命令行参数：

- `-v, --version`：显示版本信息并退出

## 环境变量

- `WEIMO_API_BASE_URL`：后端 API 基础地址（例如 `http://localhost:8000`）

示例：

```bash
WEIMO_API_BASE_URL="http://localhost:8000" cargo run -p weimo-tui
```

## 配置文件

- 路径：
  - `$XDG_CONFIG_HOME/weimo-tui/config.toml`
  - 或 `~/.config/weimo-tui/config.toml`
- 关键字段：

```toml
[api]
base_url = "http://localhost:8000/"
```

优先级：环境变量 `WEIMO_API_BASE_URL` > 配置文件 > 默认值。

## 本地会话

- 客户端会在配置目录保存 `session.json`，用于会话恢复。
- 退出登录后会清理对应本地会话信息。

## 交互帮助

键位与交互以应用内帮助为准：在界面中按 `?` 或 `F1` 查看。
