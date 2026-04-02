# Weimo 文档索引

`docs/` 保存 Weimo workspace 级文档，负责串联仓库总览、各主项目入口，以及跨项目的部署、排障与文档标准。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认仓库结构与快速启动方式。
2. 再读 [`项目文档规范.md`](./项目文档规范.md)，确认总文档与子项目文档的边界。
3. 然后进入目标子项目的 `README.md` 和 `docs/README.md`。

## workspace 文档包含什么

workspace 文档只负责：

- 仓库总览与项目地图
- 主项目入口导航
- 跨项目标准与共享约定
- 部署与排障等跨项目专题
- 共享库与基础设施索引

workspace 文档不负责：

- 单个子项目的完整 API 说明
- 单个子项目的 UI 规范
- 单个子项目的源码模块细节
- 单个子项目专属的路线图

详细规则见 [`项目文档规范.md`](./项目文档规范.md)。

## 规范与总入口

- 仓库总览：[`../README.md`](../README.md)
- 文档规范：[`项目文档规范.md`](./项目文档规范.md)
- 当前索引：本文件

## 主项目文档

| 项目 | README | Docs |
| --- | --- | --- |
| Workspace | [`../README.md`](../README.md) | 当前文件 |
| `weimo-server` | [`../weimo-server/README.md`](../weimo-server/README.md) | [`../weimo-server/docs/README.md`](../weimo-server/docs/README.md) |
| `weimo-react` | [`../weimo-react/README.md`](../weimo-react/README.md) | [`../weimo-react/docs/README.md`](../weimo-react/docs/README.md) |
| `weimo-cli` | [`../weimo-cli/README.md`](../weimo-cli/README.md) | [`../weimo-cli/docs/README.md`](../weimo-cli/docs/README.md) |
| `weimo-mac` | [`../weimo-mac/README.md`](../weimo-mac/README.md) | [`../weimo-mac/docs/README.md`](../weimo-mac/docs/README.md) |

## 仓库级专题

### 部署

- [`deploy/debian12-https-192.168.0.4.md`](./deploy/debian12-https-192.168.0.4.md)
- [`deploy/debian12-https-192.168.0.4-CI-CD.md`](./deploy/debian12-https-192.168.0.4-CI-CD.md)

### 排障

- [`troubleshooting/时间戳格式解析问题.md`](./troubleshooting/时间戳格式解析问题.md)
- [`troubleshooting/服务端不支持http2问题.md`](./troubleshooting/服务端不支持http2问题.md)

## weimo-cli 内部 TUI 模块

以下目录位于 `weimo-cli/src/tui/`，作为 `weimo-cli` 的内部模块源码与参考文档保留，不再作为独立 Cargo package 暴露：

- [`../weimo-cli/src/tui/ratatui_command_palette/README.md`](../weimo-cli/src/tui/ratatui_command_palette/README.md)
- [`../weimo-cli/src/tui/ratatui_expanded_clear/README.md`](../weimo-cli/src/tui/ratatui_expanded_clear/README.md)
- [`../weimo-cli/src/tui/ratatui_md/README.md`](../weimo-cli/src/tui/ratatui_md/README.md)
- [`../weimo-cli/src/tui/ratatui_tree/README.md`](../weimo-cli/src/tui/ratatui_tree/README.md)
- [`../weimo-cli/src/tui/ratatui_vi/README.md`](../weimo-cli/src/tui/ratatui_vi/README.md)

## 维护约定

- workspace 层只维护跨项目信息，不承接某个子项目的实现细节。
- 主项目入口固定为项目根目录下的 `README.md` 与 `docs/README.md`。
- 规范文件统一收敛到 workspace `docs/`。
- 服务端的 `src/**/README*.md` 只保留模块速查说明，完整背景和阶段文档统一收敛到 `weimo-server/docs/`。
