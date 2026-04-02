# weimo-server 文档索引

`weimo-server/docs` 保存服务端的阶段文档与架构说明；`src/**/README*.md` 只保留模块级速查信息。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认服务端的启动方式、配置与 API 面。
2. 再读 [`架构现状.md`](./架构现状.md)，建立当前代码边界与请求链路认知。
3. 需要排任务时读 [`重构路线图.md`](./重构路线图.md)。
4. 需要快速定位模块职责时，再回到源码侧的
   [`../src/data/README.md`](../src/data/README.md) 和
   [`../src/routers/README.md`](../src/routers/README.md)。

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

- Workspace 总览：[`../../README.md`](../../README.md)
- Workspace 文档索引：[`../../docs/README.md`](../../docs/README.md)
- 客户端入口：
  [`../../weimo-react/README.md`](../../weimo-react/README.md)、
  [`../../weimo-cli/README.md`](../../weimo-cli/README.md)、
  [`../../weimo-mac/README.md`](../../weimo-mac/README.md)
