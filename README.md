# Weimo Workspace

Weimo 仓库同时维护后端服务、两个 Web 客户端、一个 TUI 客户端，以及一组围绕 `ratatui` 的可复用组件库。

## 仓库结构

| 路径 | 类型 | 说明 |
| --- | --- | --- |
| `weimo-server` | Rust / Axum | HTTP API 服务，默认监听 `http://localhost:8000` |
| `weimo-react` | Next.js / React | React 重写版 Web 客户端 |
| `weimo-mac` | SwiftUI / Xcode | macOS 26+ 原生客户端 |
| `weimo-cli` | Rust / ratatui | 终端客户端 |
| `treebag` | Rust library | 分层路径与多标签数据结构库 |
| `tui/ratatui-command-palette` | Rust library | 命令面板组件 |
| `tui/ratatui-expanded-clear` | Rust library | Overlay 清屏包装组件 |
| `tui/ratatui-md` | Rust library | Markdown 渲染与源码高亮 |
| `tui/ratatui-tree` | Rust library | 交互式树组件 |
| `tui/ratatui-vi` | Rust library | Vi 风格编辑核心与可选 TUI 组件 |

`Cargo.toml` 里的 workspace 只管理 Rust crates；`weimo-react` 需要安装前端依赖。

## 快速启动

### 1. 启动后端

```bash
cargo run -p weimo-server
```

默认服务地址是 `http://localhost:8000`。存储目录、JWT secret 和 API 细节见 [`weimo-server/README.md`](./weimo-server/README.md)。

### 2. 选择一个客户端

React 客户端：

```bash
pnpm --dir weimo-react install
pnpm --dir weimo-react dev
```

固定使用 Node `22.16.0` 与 pnpm `10.32.1` 时，可直接在仓库根目录执行：

```bash
PATH="/Users/jwj/.nvm/versions/node/v22.16.0/bin:$PATH" \
/Users/jwj/.nvm/versions/node/v22.16.0/bin/pnpm --dir weimo-react install

PATH="/Users/jwj/.nvm/versions/node/v22.16.0/bin:$PATH" \
/Users/jwj/.nvm/versions/node/v22.16.0/bin/pnpm --dir weimo-react dev
```

TUI 客户端：

```bash
cargo run -p weimo-cli
```

Mac 原生客户端：

- 用 Xcode 打开 `weimo-mac/WeimoMac.xcodeproj`
- 运行 `WeimoMac` scheme
- 默认连接 `http://127.0.0.1:8000/api`，也可在应用设置中修改

## 常用命令

```bash
# Rust workspace
cargo build
cargo test

# 应用
cargo run -p weimo-server
cargo run -p weimo-cli
pnpm --dir weimo-react build
```

## 文档索引

- [`weimo-server`](./weimo-server/README.md)
- [`weimo-react`](./weimo-react/README.md)
- [`Debian 12 HTTPS 部署（192.168.0.4）`](./docs/deploy/debian12-https-192.168.0.4.md)
- [`weimo-mac`](./weimo-mac/README.md)
- [`weimo-cli`](./weimo-cli/README.md)
- [`treebag`](./treebag/README.md)
- [`tui/ratatui-command-palette`](./tui/ratatui-command-palette/README.md)
- [`tui/ratatui-expanded-clear`](./tui/ratatui-expanded-clear/README.md)
- [`tui/ratatui-md`](./tui/ratatui-md/README.md)
- [`tui/ratatui-tree`](./tui/ratatui-tree/README.md)
- [`tui/ratatui-vi`](./tui/ratatui-vi/README.md)
