# routers 模块总览

`routers/` 定义 `weimo-server` 的 HTTP 路由分组、CORS 层和路由侧状态入口。

## 当前结构

```text
routers/
├── auth.rs
├── cors.rs
├── me.rs
├── memo.rs
├── state.rs
├── tag.rs
└── README-*.md
```

## 路由分组

| 模块 | 前缀 | 说明 | 速查文档 |
| --- | --- | --- | --- |
| `auth` | `/auth` | 注册、登录、刷新 access token | [`README-auth.md`](./README-auth.md) |
| `me` | `/me` | 当前用户与统计信息 | [`README-me.md`](./README-me.md) |
| `memo` | `/memo` | memo CRUD、批量读取与搜索 | [`README-memo.md`](./README-memo.md) |
| `tag` | `/tag` | 标签树元信息与重命名 | [`README-tag.md`](./README-tag.md) |
| `state` | 无 | 路由层统一访问入口 `AppState` | [`README-state.md`](./README-state.md) |
| `cors` | 无 | CORS layer 构造 | [`README-cors.md`](./README-cors.md) |

## 关键说明

- 根路由注册在 `mod.rs` 的 `app_router()`
- 所有受保护接口通过 `Claims` 提取器验证 Bearer token
- `AppState` 是路由层的统一数据访问入口，本身不再额外持有全局 `Mutex`

## 继续阅读

- 项目级文档：[`../../docs/README.md`](../../docs/README.md)
- 数据层总览：[`../data/README.md`](../data/README.md)
