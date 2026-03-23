# Weimo Workspace

Weimo 是一个 Rust workspace，包含 HTTP API 服务、TUI 客户端，以及一组可复用的终端 UI 组件库。

## 子项目

- `weimo-server`：后端服务（crate 名 `server`），提供认证、用户、笔记、标签 API。
- `treebag`：通用分层路径与多标签数据结构库。
- `tui/weimo-tui`：面向终端的 Weimo 客户端。
- `tui/ratatui-command-palette`：命令面板组件。
- `tui/ratatui-expanded-clear`：清屏扩边渲染组件。
- `tui/ratatui-md`：Markdown 渲染与源码高亮组件。
- `tui/ratatui-tree`：交互式树组件。
- `tui/ratatui-vi`：Vi 风格编辑核心与可选 TUI 组件。

## 构建与运行

```bash
# 构建全部成员
cargo build

# 运行后端（监听 0.0.0.0:8000）
cargo run -p server

# 运行 TUI 客户端
cargo run -p weimo-tui
```

## API 文档

- 服务端公开 API 说明见：`weimo-server/README.md`
- 默认服务地址：`http://localhost:8000`
