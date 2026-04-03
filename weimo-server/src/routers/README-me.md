# me 路由说明

`me.rs` 负责当前用户信息、昵称更新、账号删除和统计查询。

## 路由

所有接口都需要 Bearer token。

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/me` | 获取当前用户信息，响应 `UserView` |
| `PATCH` | `/me` | 更新昵称，请求体 `NicknameUpdateRequest` |
| `DELETE` | `/me` | 删除当前用户 |
| `GET` | `/me/stats` | 获取当前用户统计信息 |

## 当前说明

- `PATCH /me` 使用 JSON 请求体：`{"nickname": "..."}`
- 删除用户会清理用户记录与对应 memo 数据目录
- `GET /me/stats` 通过 `DataManager` 即时构建统计结果

## 继续阅读

- 路由总览：[`README.md`](./README.md)
- 数据层总览：[`../data/README.md`](../data/README.md)
