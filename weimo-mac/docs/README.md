# weimo-mac 文档索引

`weimo-mac/docs` 保存 macOS 客户端的项目级专题文档。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认工程入口、默认 API 配置与测试命令。
2. 再读 [`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)，确认项目文档边界。
3. 然后读 [`架构现状.md`](./架构现状.md)。
4. 做 UI 或桌面交互改动前读 [`UI规范.md`](./UI规范.md)。
5. 需要排任务、评估工程基线或下一轮投入时读 [`重构路线图.md`](./重构路线图.md)。

## 按规范，本项目包含 / 不包含

包含：

- macOS 客户端入口文档 `README.md`
- 项目级文档索引 `docs/README.md`
- 架构现状
- `UI规范.md`
- 路线图与阶段性总览

不包含：

- 服务端源码模块说明
- Workspace 级部署说明
- 其他客户端的交互规范

## 核心专题

| 文档 | 内容 |
| --- | --- |
| [`架构现状.md`](./架构现状.md) | 顶层三态、目录结构、装配方式与共享基础设施 |
| [`UI规范.md`](./UI规范.md) | 认证、工作台、侧栏、筛选条、编辑器与设置规范 |
| [`重构路线图.md`](./重构路线图.md) | 当前健康度、测试基线与后续优先级 |
| [`pre-refactor-summary.md`](./pre-refactor-summary.md) | 阶段性总览与背景判断 |

## 关联文档

- 文档规范：[`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)
- Workspace 总览：[`../../README.md`](../../README.md)
- Workspace 文档索引：[`../../docs/README.md`](../../docs/README.md)
- 服务端入口：[`../../weimo-server/README.md`](../../weimo-server/README.md)
- 其他客户端：
  [`../../weimo-react/README.md`](../../weimo-react/README.md)、
  [`../../weimo-cli/README.md`](../../weimo-cli/README.md)
