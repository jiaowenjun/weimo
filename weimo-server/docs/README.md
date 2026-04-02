# weimo-server 文档索引

`weimo-server/docs` 保存服务端的项目级专题文档；源码邻近的 `src/**/README*.md` 只保留模块级速查说明。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认启动方式、配置与 API 面。
2. 再读 [`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)，确认项目文档边界。
3. 然后读 [`架构现状.md`](./架构现状.md)。
4. 需要排任务时读 [`重构路线图.md`](./重构路线图.md)。
5. 需要快速定位模块职责时，再回到源码侧的
   [`../src/data/README.md`](../src/data/README.md) 和
   [`../src/routers/README.md`](../src/routers/README.md)。

## 按规范，本项目包含 / 不包含

包含：

- 服务端入口文档 `README.md`
- 项目级文档索引 `docs/README.md`
- 架构现状与路线图
- 阶段性总览文档
- 紧邻源码的模块速查 README

不包含：

- `UI规范.md`
- Workspace 级部署文档
- 其他客户端的交互规范

## 核心专题

| 文档 | 内容 |
| --- | --- |
| [`架构现状.md`](./架构现状.md) | 当前架构、运行形态、请求链路、共享状态与存储布局 |
| [`重构路线图.md`](./重构路线图.md) | 当前健康度、热点问题、后续优先级 |
| [`pre-refactor-summary.md`](./pre-refactor-summary.md) | 阶段性总览与背景判断 |

## 模块速查

| 模块 | 文档 |
| --- | --- |
| 数据层总览 | [`../src/data/README.md`](../src/data/README.md) |
| 数据库抽象 | [`../src/data/db/README.md`](../src/data/db/README.md) |
| 模型与 DTO | [`../src/data/models/README.md`](../src/data/models/README.md) |
| 标签树 | [`../src/data/tagtree/README.md`](../src/data/tagtree/README.md) |
| 路由层总览 | [`../src/routers/README.md`](../src/routers/README.md) |

## 关联文档

- 文档规范：[`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)
- Workspace 总览：[`../../README.md`](../../README.md)
- Workspace 文档索引：[`../../docs/README.md`](../../docs/README.md)
- 客户端入口：
  [`../../weimo-react/README.md`](../../weimo-react/README.md)、
  [`../../weimo-cli/README.md`](../../weimo-cli/README.md)、
  [`../../weimo-mac/README.md`](../../weimo-mac/README.md)
