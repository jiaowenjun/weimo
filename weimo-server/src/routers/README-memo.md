# memo 路由说明

`memo.rs` 负责 memo 的 CRUD、批量读取与组合搜索。

## 路由

所有接口都需要 Bearer token。

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `POST` | `/memo` | 创建 memo，响应 `MemoId` |
| `POST` | `/memo/search` | 组合搜索并分页返回 `MemoSearchPage` |
| `POST` | `/memo/batch` | 按 ID 批量读取 memo |
| `GET` | `/memo/{id}` | 读取单条 memo |
| `PUT` | `/memo/{id}` | 更新单条 memo |
| `DELETE` | `/memo/{id}` | 删除单条 memo |

## 搜索请求

`MemoSearchRequest` 当前支持：

- `tag`
- `created_at`
- `text`
- `cursor`
- `page_size`

说明：

- `tag` 支持父标签命中全部子标签
- `created_at.kind` 支持 `day` / `month` / `year`
- `text.contains` 为大小写不敏感的简单包含匹配
- 结果按创建时间倒序，再按 `MemoId` 倒序

## 继续阅读

- 路由总览：[`README.md`](./README.md)
- 模型定义：[`../data/models/README.md`](../data/models/README.md)
