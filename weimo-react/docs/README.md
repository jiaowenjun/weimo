# weimo-react 文档索引

`weimo-react/docs` 保存 Web 客户端的项目级专题文档。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认运行方式、脚本与 API 联调方式。
2. 再读 [`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)，确认项目文档边界。
3. 然后读 [`架构现状.md`](./架构现状.md)。
4. 做 UI 或交互调整前先读 [`UI规范.md`](./UI规范.md)。
5. 涉及触控、小视口、软键盘或 Bottom Sheet 时，再读 [`移动端UI规范.md`](./移动端UI规范.md)。
6. 涉及桌面对话框、Popover、hover / focus-visible 或键盘流时，再读 [`电脑端UI规范.md`](./电脑端UI规范.md)。
7. 需要排任务或评估下一轮收口方向时读 [`重构路线图.md`](./重构路线图.md)。
8. 准备合并笔记编辑弹层时读 [`笔记编辑器合并重构清单.md`](./笔记编辑器合并重构清单.md)。

## 按规范，本项目包含 / 不包含

包含：

- Web 客户端入口文档 `README.md`
- 项目级文档索引 `docs/README.md`
- 架构现状
- `UI规范.md`
- `移动端UI规范.md`
- `电脑端UI规范.md`
- 路线图与阶段性总览

不包含：

- 服务端 API 的完整权威定义
- Workspace 级部署说明
- 其他客户端的交互规范

## 核心专题

| 文档 | 内容 |
| --- | --- |
| [`架构现状.md`](./架构现状.md) | 当前目录结构、运行形态、数据层与共享 UI 边界 |
| [`UI规范.md`](./UI规范.md) | UI 总规范、标准入口、共享交互状态、表面与输入规范，以及宽窗口 / 窄窗口样式收口后的边界与例外 |
| [`移动端UI规范.md`](./移动端UI规范.md) | 触控设备、Bottom Sheet、软键盘、安全区与触达面积规范 |
| [`电脑端UI规范.md`](./电脑端UI规范.md) | 电脑端 Dialog / Popover / Menu、hover / focus-visible 与效率型交互规范 |
| [`重构路线图.md`](./重构路线图.md) | 当前复杂度热点、后续优先级与阶段目标 |
| [`预重构汇总文档.md`](./预重构汇总文档.md) | 阶段性总览与历史背景判断 |
| [`笔记编辑器合并重构清单.md`](./笔记编辑器合并重构清单.md) | 笔记新建 / 编辑弹层合并为单一组件的背景、目标与分 PR 施工单 |

## 关联文档

- 文档规范：[`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)
- Workspace 总览：[`../../README.md`](../../README.md)
- Workspace 文档索引：[`../../docs/README.md`](../../docs/README.md)
- 服务端入口：[`../../weimo-server/README.md`](../../weimo-server/README.md)
- 其他客户端：
  [`../../weimo-cli/README.md`](../../weimo-cli/README.md)、
  [`../../weimo-mac/README.md`](../../weimo-mac/README.md)
