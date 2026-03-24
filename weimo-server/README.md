# Weimo Server API

`weimo-server`（crate 名：`server`）是 Weimo 的 HTTP API 服务，默认监听 `0.0.0.0:8000`。

## 运行

```bash
# 从 workspace 根目录运行
cargo run -p server

# 指定存储目录
cargo run -p server -- --storage "/path/to/storage"
```

- `--storage` 默认值：`~/workspace/memos`
- 日志级别可通过 `RUST_LOG` 控制，例如：`RUST_LOG=info`
- JWT secret 优先读取环境变量 `WEIMO_JWT_SECRET`
- 如果未设置环境变量，服务会在存储目录生成并复用 `.jwt_secret`

## 认证模型

- 访问受保护接口时，使用请求头：
  - `Authorization: Bearer <access_token>`
- 登录接口会写入 HttpOnly Cookie：
  - `refresh_token`
- 刷新 access token 使用：
  - `POST /auth/refresh`（依赖 `refresh_token` Cookie，无需 Bearer）

## 错误响应

所有失败请求返回统一 JSON 结构：

```json
{
  "error": "错误信息"
}
```

并配合对应 HTTP 状态码（例如 `400` / `401` / `404` / `409` / `500`）。

## 数据模型（请求/响应）

### `UserCreate`（注册请求）

```json
{
  "username": "alice",
  "password": "secret",
  "nickname": "Alice"
}
```

- `nickname` 可选，不传时默认使用 `username`

### `UserLogin`（登录请求）

```json
{
  "username": "alice",
  "password": "secret"
}
```

### `Token`（登录/刷新响应）

```json
{
  "token": "<access_token>",
  "token_type": "Bearer"
}
```

### `UserView`（用户响应）

```json
{
  "username": "alice",
  "nickname": "Alice"
}
```

### `MemoCreate`（创建笔记请求）

```json
{
  "content": "memo body",
  "tags": ["work", "work/rust"]
}
```

### `MemoUpdate`（更新笔记请求）

```json
{
  "content": "new body",
  "tags": ["work/new-tag"]
}
```

- `content`、`tags` 都是可选字段，可部分更新。

### `Stats`（用户统计响应）

```json
{
  "note_count": 10,
  "tag_count": 6,
  "word_count": 1234,
  "daily_note_count": [[20260320, 3], [20260321, 7]]
}
```

### `TreeMeta`（标签树响应）

```json
{
  "label": "work",
  "tag": "work",
  "item_count": 3,
  "children": []
}
```

## HTTP API

基础地址：`http://localhost:8000`

| 分组 | 方法 | 路径 | 认证 | 说明 |
| --- | --- | --- | --- | --- |
| 健康检查 | GET | `/health` | 否 | 响应纯文本 `OK` |
| 认证 | POST | `/auth/register` | 否 | 请求体：`UserCreate`；响应：`UserView` |
| 认证 | POST | `/auth/login` | 否 | 请求体：`UserLogin`；响应：`Token`；写入 `refresh_token` Cookie |
| 认证 | POST | `/auth/refresh` | Cookie | 读取 `refresh_token` Cookie；响应：`Token` |
| 当前用户 | GET | `/me` | Bearer | 响应：`UserView` |
| 当前用户 | DELETE | `/me` | Bearer | 删除当前用户并返回被删除的 `UserView` |
| 当前用户 | PATCH | `/me/{nickname}` | Bearer | 通过路径参数更新昵称；无请求体 |
| 当前用户 | GET | `/me/stats` | Bearer | 响应：`Stats` |
| 笔记 | POST | `/memo` | Bearer | 请求体：`MemoCreate`；响应：`MemoId` |
| 笔记 | GET | `/memo/ids?tag=<tag>` | Bearer | 响应：`MemoId[]`；`tag` 可选，路径分隔可用 `|` 代替 `/` |
| 笔记 | POST | `/memo/batch` | Bearer | 请求体：`MemoId[]`；响应：`Memo[]` |
| 笔记 | GET | `/memo/{id}` | Bearer | 响应：`Memo` |
| 笔记 | PUT | `/memo/{id}` | Bearer | 请求体：`MemoUpdate`；响应：`MemoId` |
| 笔记 | DELETE | `/memo/{id}` | Bearer | 响应：`MemoId` |
| 标签 | GET | `/tag/meta` | Bearer | 响应：`TreeMeta` |
| 标签 | PUT | `/tag/{old_tag}` | Bearer | 请求体为 JSON 字符串（新标签路径）；路径参数中的 `|` 会被转成 `/` |
