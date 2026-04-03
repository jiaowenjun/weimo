# tag 路由说明

`tag.rs` 负责标签树元信息查询和标签重命名。

## 路由

所有接口都需要 Bearer token。

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| `GET` | `/tag/meta` | 获取当前用户的标签树元信息 `TreeMeta` |
| `PUT` | `/tag/{old_tag}` | 重命名标签，请求体 `TagRenameRequest` |

## 当前约定

- 请求体固定为：`{"new_tag": "..."}`
- 路径参数 `old_tag` 中如果需要表达 `/`，可以使用 `|` 传入，服务端会替换回 `/`
- 标签重命名会同步更新受影响 memo 的标签字段

## 继续阅读

- 路由总览：[`README.md`](./README.md)
- 标签树实现：[`../data/tagtree/README.md`](../data/tagtree/README.md)
