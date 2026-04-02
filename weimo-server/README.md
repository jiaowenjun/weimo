# Weimo Server

`weimo-server` 是 Weimo 的 HTTP API 服务。当前实现基于 `Axum + Tokio`，提供认证、用户、笔记、标签和统计接口，并直接把数据落到本地文件系统。

## 当前能力

- 用户注册、登录、刷新 access token
- 当前用户信息查询、昵称更新、账号删除
- 笔记创建、单条读取、批量读取、更新、删除
- 基于标签 / 日期 / 全文的统一搜索与游标分页
- 层级标签树元信息查询与标签重命名
- 用户统计（笔记数、标签数、字数、每日记录热力图数据）
- 基于 Markdown + YAML FrontMatter 的文件存储

## 运行

```bash
# 从 workspace 根目录运行
cargo run -p weimo-server

# 指定存储目录
cargo run -p weimo-server -- --storage "/path/to/storage"

# 指定监听地址和允许的前端来源
cargo run -p weimo-server -- \
  --host 127.0.0.1 \
  --port 8080 \
  --cors-origin http://localhost:3005

# 运行测试
cargo test -p weimo-server
```

- 默认监听地址：`0.0.0.0:8000`
- 默认存储目录：`~/workspace/memos`
- `host` / `port` 可以通过 CLI 参数或环境变量覆盖
- 未设置 `RUST_LOG` 时，默认日志级别为 `debug`

## 运行时配置

| 项目 | 入口 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `--storage` | CLI 参数 | `~/workspace/memos` | 数据根目录 |
| `--host` / `WEIMO_HOST` | CLI / 环境变量 | `0.0.0.0` | HTTP 监听地址，CLI 优先级更高 |
| `--port` / `WEIMO_PORT` | CLI / 环境变量 | `8000` | HTTP 监听端口，CLI 优先级更高 |
| `--cors-origin` / `WEIMO_CORS_ORIGINS` | CLI / 环境变量 | 内置本地开发来源列表 | 允许的 CORS Origin；CLI 可重复传入多个，环境变量使用逗号分隔 |
| `RUST_LOG` | 环境变量 | `debug` | `tracing_subscriber` 日志级别 |
| `WEIMO_JWT_SECRET` | 环境变量 | 无 | 显式指定 JWT secret |
| `WEIMO_COOKIE_SECURE` | 环境变量 | `false` | 为 `refresh_token` Cookie 打上 `Secure` |

`WEIMO_COOKIE_SECURE` 在值为 `1`、`true`、`TRUE`、`yes`、`YES` 时生效。

如果未设置 `WEIMO_JWT_SECRET`，服务会：

1. 优先读取 `<storage>/.jwt_secret`
2. 如果文件不存在或为空，则自动生成一个新的 secret
3. 将 secret 写回 `<storage>/.jwt_secret` 以便后续复用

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
- `users.json` 中保存用户名、bcrypt 哈希后的密码和昵称
- Markdown 文件头部保存 `id`、`ct`、`mt`、`tags`

示例：

```md
---
id: 1
ct: 2026-03-01T08:00:00Z
mt: 2026-03-01T08:30:00Z
tags:
  - work/rust
  - work/backend
---

memo content
```

## 认证与联调约定

- 受保护接口通过 `Authorization: Bearer <access_token>` 认证
- `POST /auth/login` 成功后会写入 HttpOnly Cookie：`refresh_token`
- `POST /auth/refresh` 只依赖 `refresh_token` Cookie，不需要 Bearer token
- access token 有效期 30 分钟
- refresh token 有效期 30 天
- `refresh_token` Cookie 当前固定为：
  - `HttpOnly`
  - `Path=/`
  - `SameSite=Lax`
  - `Max-Age=30 days`
  - 是否带 `Secure` 由 `WEIMO_COOKIE_SECURE` 控制

默认 CORS 允许以下本地开发来源，并允许携带凭据：

- `http://localhost:3000`
- `http://localhost:3001`
- `http://127.0.0.1:3000`
- `http://127.0.0.1:3001`
- `http://localhost:5173`
- `http://localhost:5174`
- `http://127.0.0.1:5173`
- `http://127.0.0.1:5174`
- `http://localhost:4173`
- `http://localhost:4174`
- `http://127.0.0.1:4173`
- `http://127.0.0.1:4174`

如果显式传入 `--cors-origin`，会以 CLI 指定列表为准；否则会尝试读取 `WEIMO_CORS_ORIGINS`，格式为逗号分隔的 Origin 列表。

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
| `NicknameUpdateRequest` | `PATCH /me` 请求 | `nickname` |
| `MemoCreate` | 创建笔记 | `content`、`tags` |
| `MemoUpdate` | 更新笔记 | `content?`、`tags?` |
| `Memo` | 单条 / 批量 / 搜索笔记响应 | `id`、`ct_utc`、`mt_utc`、`tags`、`content` |
| `MemoSearchRequest` | `/memo/search` 请求 | `tag?`、`created_at?`、`text?`、`cursor?`、`page_size?` |
| `MemoSearchPage` | `/memo/search` 响应 | `items`、`next_cursor`、`has_more`、`total_count` |
| `Stats` | `/me/stats` 响应 | `note_count`、`tag_count`、`word_count`、`daily_note_count` |
| `TreeMeta` | `/tag/meta` 响应 | `label`、`tag`、`item_count`、`children` |
| `TagRenameRequest` | `PUT /tag/{old_tag}` 请求 | `new_tag` |

补充约定：

- `UserCreate.nickname` 不传时，默认使用 `username`
- `Memo.ct_utc` 和 `Memo.mt_utc` 会序列化为 RFC 3339 UTC 字符串
- `MemoUpdate` 允许部分更新，只传需要变更的字段即可
- 当前实现里，只有更新 `content` 时才会刷新 `mt_utc`；仅更新 `tags` 不会改动 `mt_utc`
- `Stats.daily_note_count` 的元素格式为 `[YYYYMMDD, count]`
- `Stats.daily_note_count` 基于服务器本地时区聚合，并按日期升序稳定返回

## HTTP API

基础地址：`http://localhost:8000`

| 分组 | 方法 | 路径 | 认证 | 请求体 | 响应 |
| --- | --- | --- | --- | --- | --- |
| 健康检查 | `GET` | `/health` | 否 | 无 | 纯文本 `OK` |
| 认证 | `POST` | `/auth/register` | 否 | `UserCreate` | `UserView` |
| 认证 | `POST` | `/auth/login` | 否 | `UserLogin` | `Token`，并写入 `refresh_token` Cookie |
| 认证 | `POST` | `/auth/refresh` | Cookie | 无 | `Token` |
| 当前用户 | `GET` | `/me` | Bearer | 无 | `UserView` |
| 当前用户 | `DELETE` | `/me` | Bearer | 无 | `UserView` |
| 当前用户 | `PATCH` | `/me` | Bearer | `NicknameUpdateRequest` | `200 OK` 空响应体 |
| 当前用户 | `PATCH` | `/me/{nickname}` | Bearer | 无 | `200 OK` 空响应体 |
| 当前用户 | `GET` | `/me/stats` | Bearer | 无 | `Stats` |
| 笔记 | `POST` | `/memo` | Bearer | `MemoCreate` | `MemoId`，JSON 数字 |
| 笔记 | `POST` | `/memo/search` | Bearer | `MemoSearchRequest` | `MemoSearchPage` |
| 笔记 | `POST` | `/memo/batch` | Bearer | `MemoId[]` | `Memo[]` |
| 笔记 | `GET` | `/memo/{id}` | Bearer | 无 | `Memo` |
| 笔记 | `PUT` | `/memo/{id}` | Bearer | `MemoUpdate` | `MemoId`，JSON 数字 |
| 笔记 | `DELETE` | `/memo/{id}` | Bearer | 无 | `MemoId`，JSON 数字 |
| 标签 | `GET` | `/tag/meta` | Bearer | 无 | `TreeMeta` |
| 标签 | `PUT` | `/tag/{old_tag}` | Bearer | `TagRenameRequest` 或兼容 JSON 字符串 | JSON 字符串 `"ok"` |

### 请求示例

注册：

```json
{
  "username": "alice",
  "password": "secret",
  "nickname": "Alice"
}
```

创建 memo：

```json
{
  "content": "Implement memo search",
  "tags": ["work/rust", "work/backend"]
}
```

更新 memo：

```json
{
  "content": "Implement memo search with cursor pagination",
  "tags": ["work/rust"]
}
```

## Memo 搜索

统一搜索入口是 `POST /memo/search`，用于组合标签、日期和全文条件，并直接返回一页完整 `Memo` 数据。

`MemoSearchRequest` 示例：

```json
{
  "tag": "work",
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

搜索规则：

- `tag` 使用正常的 `/` 路径格式
- 标签匹配支持“当前节点 + 全部子标签”
  - 例如 `tag = "work"` 会匹配 `work`、`work/rust`、`work/rust/axum`
- `created_at` 基于 memo 的 `ct_utc` 过滤
- `created_at.kind` 支持 `day`、`month`、`year`
- `text.contains` 为大小写不敏感的简单包含匹配
- `cursor` 是服务端生成的 opaque token，客户端只负责透传
- `page_size` 默认 `20`，最终会被限制到 `1..=100`
- 多个条件使用 `AND` 组合
- 返回结果按创建时间倒序；若创建时间相同，则按 `MemoId` 倒序
- 响应中的 `items` 为当前页 memo 列表
- `next_cursor` 为下一页游标，没有下一页时为 `null`
- `has_more` 表示是否还有下一页
- `total_count` 为命中的总 memo 数
- 非法日期、非法月份或非法游标会返回 `400`

## 标签接口约定

- `GET /tag/meta` 返回树形标签结构
- `PUT /tag/{old_tag}` 用于重命名标签路径
- `old_tag` 是路径参数；如果要把 `/` 放进 URL 路径，可以用 `|` 代替
  - 例如：`PUT /tag/work|rust`
- 推荐请求体：

```json
{
  "new_tag": "work/backend"
}
```

- 为兼容旧客户端，也继续接受 JSON 字符串请求体：

```json
"work/backend"
```

- 请求体里的新标签值仍然使用正常的 `/` 路径格式

示例：

```http
PUT /tag/work|rust
Content-Type: application/json

"work/backend"
```

## 联调示例

登录并保存 Cookie：

```bash
curl -i \
  -c cookie.txt \
  -H 'Content-Type: application/json' \
  -d '{"username":"alice","password":"secret"}' \
  http://127.0.0.1:8000/auth/login
```

使用 access token 访问受保护接口：

```bash
curl \
  -H "Authorization: Bearer <access_token>" \
  http://127.0.0.1:8000/me
```

使用 refresh token Cookie 刷新 access token：

```bash
curl \
  -b cookie.txt \
  -X POST \
  http://127.0.0.1:8000/auth/refresh
```

## 当前实现备注

- 服务启动时会一次性构建每个用户的标签树和 `max_id` 等派生状态
- 统计信息在请求时实时计算，不再在内存里长期缓存
- 删除账号时，接口返回被删除的 `UserView`
- 删除账号时会同步清理 `<storage>/<username>/` 下的 memo 文件
- `POST /memo/batch` 会按请求中的 `id` 顺序返回结果；如果其中任意一条 memo 不存在，请求会失败
- 标签重命名会回写受影响 memo 的 `tags` 字段
- `/me` 昵称更新推荐使用结构化 JSON；`/me/{nickname}` 与标签重命名字符串请求体仍保留用于兼容旧客户端
