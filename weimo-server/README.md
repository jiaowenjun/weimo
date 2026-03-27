# Weimo Server

`weimo-server` 是 Weimo 的 HTTP API 服务。当前实现使用 `Axum + Tokio` 提供认证、用户、笔记、标签和统计接口，并把数据直接写入本地文件系统。

## 当前能力

- 用户注册、登录、刷新 access token
- 当前用户信息查询、删除账号、更新昵称
- 笔记创建、单条读取、批量读取、更新、删除
- 层级标签树元信息查询与标签重命名
- 用户统计（笔记数、标签数、字数、每日记录热力图数据）
- 基于 Markdown + YAML FrontMatter 的文件存储

## 运行

```bash
# 从 workspace 根目录运行
cargo run -p weimo-server

# 指定存储目录
cargo run -p weimo-server -- --storage "/path/to/storage"
```

- `--storage` 默认值：`~/workspace/memos`
- 默认监听地址：`0.0.0.0:8000`
- `RUST_LOG` 控制日志级别，例如：`RUST_LOG=info`
- `WEIMO_JWT_SECRET`：显式指定 JWT secret
- `WEIMO_COOKIE_SECURE`：当值为 `1`、`true`、`yes` 时，为 `refresh_token` Cookie 打上 `Secure`
- 如果未设置 `WEIMO_JWT_SECRET`，服务会在存储目录生成并复用 `.jwt_secret`

## 存储结构

```text
<storage>/
├── .jwt_secret
├── users.json
└── <username>/
    ├── 1.md
    ├── 2.md
    └── ...
```

- 用户信息保存在 `users.json`
- 每条笔记保存在 `<username>/<memo_id>.md`
- Markdown 文件头部包含 `id`、`ct`、`mt`、`tags`

## 认证与联调约定

- 受保护接口通过 `Authorization: Bearer <access_token>` 认证
- 登录成功后，服务会写入 HttpOnly Cookie：`refresh_token`
- `POST /auth/refresh` 只依赖 `refresh_token` Cookie，不需要 Bearer token
- access token 有效期 30 分钟，refresh token 有效期 30 天
- 默认 CORS 允许以下本地开发来源：
  - `localhost` / `127.0.0.1`
  - 端口 `3000`、`3001`
  - 端口 `5173`、`5174`
  - 端口 `4173`、`4174`

## 用户名限制

- 不能为空
- 最长 32 个字符
- 仅允许 ASCII 字母、数字、`_`、`-`

## 错误响应

所有失败请求都返回统一 JSON：

```json
{
  "error": "错误信息"
}
```

并配合对应 HTTP 状态码，例如 `400`、`401`、`404`、`409`、`500`。

## 主要数据模型

| 类型 | 用途 | 关键字段 |
| --- | --- | --- |
| `UserCreate` | 注册请求 | `username`、`password`、`nickname?` |
| `UserLogin` | 登录请求 | `username`、`password` |
| `Token` | 登录 / 刷新响应 | `token`、`token_type` |
| `UserView` | 用户信息响应 | `username`、`nickname` |
| `MemoCreate` | 创建笔记 | `content`、`tags` |
| `MemoUpdate` | 更新笔记 | `content?`、`tags?` |
| `Memo` | 单条 / 批量 / 搜索笔记响应 | `id`、`ct_utc`、`mt_utc`、`tags`、`content` |
| `MemoSearchRequest` | `/memo/search` 请求 | `tag?`、`created_at?`、`text?`、`cursor?`、`page_size?` |
| `MemoSearchPage` | `/memo/search` 响应 | `items`、`next_cursor`、`has_more`、`total_count` |
| `Stats` | `/me/stats` 响应 | `note_count`、`tag_count`、`word_count`、`daily_note_count` |
| `TreeMeta` | `/tag/meta` 响应 | `label`、`tag`、`item_count`、`children` |

- `Memo` 的时间字段会序列化为 RFC 3339 UTC 字符串
- `MemoUpdate` 允许部分更新，只传需要改动的字段即可

## HTTP API

基础地址：`http://localhost:8000`

| 分组 | 方法 | 路径 | 认证 | 说明 |
| --- | --- | --- | --- | --- |
| 健康检查 | `GET` | `/health` | 否 | 返回纯文本 `OK` |
| 认证 | `POST` | `/auth/register` | 否 | 请求体：`UserCreate`；响应：`UserView` |
| 认证 | `POST` | `/auth/login` | 否 | 请求体：`UserLogin`；响应：`Token`；写入 `refresh_token` Cookie |
| 认证 | `POST` | `/auth/refresh` | Cookie | 读取 `refresh_token` Cookie；响应：`Token` |
| 当前用户 | `GET` | `/me` | Bearer | 响应：`UserView` |
| 当前用户 | `DELETE` | `/me` | Bearer | 删除当前用户并返回被删除的 `UserView` |
| 当前用户 | `PATCH` | `/me/{nickname}` | Bearer | 通过路径参数更新昵称；空响应体 |
| 当前用户 | `GET` | `/me/stats` | Bearer | 响应：`Stats` |
| 笔记 | `POST` | `/memo` | Bearer | 请求体：`MemoCreate`；响应：`MemoId` |
| 笔记 | `POST` | `/memo/search` | Bearer | 请求体：`MemoSearchRequest`；响应：`MemoSearchPage` |
| 笔记 | `POST` | `/memo/batch` | Bearer | 请求体：`MemoId[]`；响应：`Memo[]` |
| 笔记 | `GET` | `/memo/{id}` | Bearer | 响应：`Memo` |
| 笔记 | `PUT` | `/memo/{id}` | Bearer | 请求体：`MemoUpdate`；响应：`MemoId` |
| 笔记 | `DELETE` | `/memo/{id}` | Bearer | 响应：`MemoId` |
| 标签 | `GET` | `/tag/meta` | Bearer | 响应：`TreeMeta` |
| 标签 | `PUT` | `/tag/{old_tag}` | Bearer | 请求体是 JSON 字符串（新标签路径）；响应 `"ok"` |

标签路径中如果需要把 `/` 放进 URL 路径参数，可以使用 `|` 代替。例如：

- 重命名标签：`PUT /tag/work|rust`

## Memo 搜索

统一搜索入口 `POST /memo/search` 用于组合标签、日期和全文条件，并直接返回一页完整 `Memo` 数据。

`MemoSearchRequest` 结构：

```json
{
  "tag": "work/rust",
  "created_at": {
    "kind": "month",
    "year": 2026,
    "month": 3
  },
  "text": {
    "contains": "axum"
  },
  "cursor": "opaque-cursor",
  "page_size": 20
}
```

约定：

- `tag` 使用正常的 `/` 路径格式
- `created_at` 基于笔记创建时间 `ct_utc`
- `created_at.kind` 支持 `day`、`month`、`year`
- `text.contains` 为大小写不敏感的简单包含匹配
- `cursor` 是服务端生成的 opaque token，客户端只透传
- `page_size` 默认 `20`，最大 `100`
- 多个条件使用 `AND` 组合
- 结果默认按创建时间倒序，若创建时间相同则按 `MemoId` 倒序
- 响应中的 `items` 为当前页 memo 列表，`next_cursor` 为下一页游标，`has_more` 表示是否还有下一页，`total_count` 为命中的总笔记数
