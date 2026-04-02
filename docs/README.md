# Weimo 文档索引

`docs/` 保存 Weimo workspace 级文档，负责串联仓库总览、各主项目文档以及部署与排障记录。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认仓库结构与快速启动方式。
2. 再进入目标子项目的 `README.md`，确认运行方式和日常命令。
3. 最后进入目标子项目的 `docs/README.md`，按专题继续深入。

## 主项目文档

| 项目 | README | Docs |
| --- | --- | --- |
| Workspace | [`../README.md`](../README.md) | 当前文件 |
| `weimo-server` | [`../weimo-server/README.md`](../weimo-server/README.md) | [`../weimo-server/docs/README.md`](../weimo-server/docs/README.md) |
| `weimo-react` | [`../weimo-react/README.md`](../weimo-react/README.md) | [`../weimo-react/docs/README.md`](../weimo-react/docs/README.md) |
| `weimo-cli` | [`../weimo-cli/README.md`](../weimo-cli/README.md) | [`../weimo-cli/docs/README.md`](../weimo-cli/docs/README.md) |
| `weimo-mac` | [`../weimo-mac/README.md`](../weimo-mac/README.md) | [`../weimo-mac/docs/README.md`](../weimo-mac/docs/README.md) |

## 仓库级专题

- 部署记录：
  [`deploy/debian12-https-192.168.0.4.md`](./deploy/debian12-https-192.168.0.4.md)、
  [`deploy/debian12-https-192.168.0.4-CI-CD.md`](./deploy/debian12-https-192.168.0.4-CI-CD.md)
- 排障记录：
  [`时间戳格式解析问题.md`](./时间戳格式解析问题.md)、
  [`服务端不支持http2问题.md`](./服务端不支持http2问题.md)

## 共享库与基础设施

这些目录不在统一的“应用 README + docs/README”结构内，但仍是 workspace 的一部分：

- [`../treebag/README.md`](../treebag/README.md)
- [`../tui/ratatui-command-palette/README.md`](../tui/ratatui-command-palette/README.md)
- [`../tui/ratatui-expanded-clear/README.md`](../tui/ratatui-expanded-clear/README.md)
- [`../tui/ratatui-md/README.md`](../tui/ratatui-md/README.md)
- [`../tui/ratatui-tree/README.md`](../tui/ratatui-tree/README.md)
- [`../tui/ratatui-vi/README.md`](../tui/ratatui-vi/README.md)

## 维护约定

- 主项目入口固定为项目根目录下的 `README.md` 与 `docs/README.md`。
- `README.md` 面向快速启动、角色说明与常用命令。
- `docs/README.md` 面向专题导航、阅读顺序与维护约定。
- 服务端的 `src/**/README*.md` 只保留模块级速查说明，完整背景与阶段文档统一收敛到 `weimo-server/docs/`。
