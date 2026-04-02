# Weimo Workspace

Weimo 是一个围绕本地 Markdown memo 工作流构建的多端仓库。当前主干项目包括 HTTP 服务端、React Web 客户端、macOS 原生客户端、终端客户端，以及一组已内聚到 `weimo-cli` 下、为 TUI 场景服务的 Rust 组件库。

## 项目地图

| 路径 | 技术栈 | 说明 | 入口文档 |
| --- | --- | --- | --- |
| `README.md` | Markdown | 仓库总览、快速启动、主项目导航 | 当前文件 |
| `docs/` | Markdown | 仓库级文档索引、部署与排障记录 | [`docs/README.md`](./docs/README.md) |
| `weimo-server/` | Rust + Axum | HTTP API 服务，负责认证、用户、memo、标签与统计 | [`weimo-server/README.md`](./weimo-server/README.md) |
| `weimo-react/` | Next.js + React | Web 客户端，默认通过 `/api/*` 代理联调服务端 | [`weimo-react/README.md`](./weimo-react/README.md) |
| `weimo-cli/` | Rust + ratatui | 终端客户端，提供 Vim 风格编辑与命令面板 | [`weimo-cli/README.md`](./weimo-cli/README.md) |
| `weimo-mac/` | SwiftUI + Xcode | macOS 原生客户端，提供桌面端工作台体验 | [`weimo-mac/README.md`](./weimo-mac/README.md) |
| `weimo-cli/src/tui/` | Rust modules + docs | `weimo-cli` 内部 TUI 子模块源码与参考文档，不再作为独立 Cargo 项目维护 | 各子目录 `README.md` |

`Cargo.toml` 的 workspace 只管理 Rust crates。`weimo-react` 与 `weimo-mac` 分别使用 Node/pnpm 与 Xcode 工具链。

## 快速启动

### 1. 启动服务端

```bash
cargo run -p weimo-server
```

默认监听 `0.0.0.0:8000`，本机可通过 `http://127.0.0.1:8000` 访问。运行参数、数据目录和接口说明见 [`weimo-server/README.md`](./weimo-server/README.md)。

### 2. 选择一个客户端

React Web 客户端：

```bash
pnpm --dir weimo-react install
pnpm --dir weimo-react dev
```

终端客户端：

```bash
cargo run -p weimo-cli
```

macOS 原生客户端：

- 用 Xcode 打开 `weimo-mac/weimo.xcodeproj`
- 运行 `weimo` scheme
- 默认连接 `http://127.0.0.1:8000`

## 常用命令

```bash
# Rust workspace
cargo build
cargo test

# 应用
cargo run -p weimo-server
cargo run -p weimo-cli
pnpm --dir weimo-react lint
pnpm --dir weimo-react test
pnpm --dir weimo-react build
```

## 文档结构

主项目统一采用两级入口：

- `README.md` 负责项目角色、快速启动和日常命令
- `docs/README.md` 负责专题文档导航、阅读顺序与维护约定
- 统一边界规则见 [`docs/项目文档规范.md`](./docs/项目文档规范.md)

仓库级与各主项目文档入口如下：

| 范围 | README | Docs |
| --- | --- | --- |
| Workspace | [`README.md`](./README.md) | [`docs/README.md`](./docs/README.md) |
| `weimo-server` | [`weimo-server/README.md`](./weimo-server/README.md) | [`weimo-server/docs/README.md`](./weimo-server/docs/README.md) |
| `weimo-react` | [`weimo-react/README.md`](./weimo-react/README.md) | [`weimo-react/docs/README.md`](./weimo-react/docs/README.md) |
| `weimo-cli` | [`weimo-cli/README.md`](./weimo-cli/README.md) | [`weimo-cli/docs/README.md`](./weimo-cli/docs/README.md) |
| `weimo-mac` | [`weimo-mac/README.md`](./weimo-mac/README.md) | [`weimo-mac/docs/README.md`](./weimo-mac/docs/README.md) |

## 相关入口

- 仓库级文档索引：[`docs/README.md`](./docs/README.md)
- 文档规范：[`docs/项目文档规范.md`](./docs/项目文档规范.md)
- 服务端模块说明：[`weimo-server/src/data/README.md`](./weimo-server/src/data/README.md)、[`weimo-server/src/routers/README.md`](./weimo-server/src/routers/README.md)、[`weimo-server/src/treebag/README.md`](./weimo-server/src/treebag/README.md)
- `weimo-cli` 内部 TUI 模块参考：
  [`ratatui-command-palette`](./weimo-cli/src/tui/ratatui_command_palette/README.md)、
  [`ratatui-expanded-clear`](./weimo-cli/src/tui/ratatui_expanded_clear/README.md)、
  [`ratatui-md`](./weimo-cli/src/tui/ratatui_md/README.md)、
  [`ratatui-tree`](./weimo-cli/src/tui/ratatui_tree/README.md)、
  [`ratatui-vi`](./weimo-cli/src/tui/ratatui_vi/README.md)
