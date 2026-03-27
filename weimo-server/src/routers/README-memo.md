# Memo 路由模块说明文档

## 概述

Memo 路由模块负责处理笔记相关的所有操作，包括创建、获取、更新和删除笔记。该模块提供了完整的 CRUD 功能，支持统一搜索以及批量获取笔记。

## 路由列表

认证要求：需*访问令牌*

| 路径      | 方法 | 功能描述 |
| --------- | ---- | -------- |
| `/`       | POST | 创建新笔记 |
| `/ids`    | GET  | 获取笔记ID列表（兼容旧接口） |
| `/search` | POST | 统一搜索并分页返回笔记 |
| `/{id}`   | GET  | 获取单个笔记 |
| `/{id}`   | PUT  | 更新笔记 |
| `/{id}`   | DELETE | 删除笔记 |
| `/batch`  | POST | 批量获取笔记 |

## 功能详解

### 统一搜索笔记

此接口用于执行统一搜索能力，支持标签、按日/月/年、全文和组合搜索，并直接返回一页完整笔记。

**请求体：**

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

**搜索规则：**

- `tag` 使用 `/` 作为路径分隔符
- `created_at.kind` 支持 `day`、`month`、`year`
- 日期筛选基于笔记创建时间 `ct_utc`
- `text.contains` 为大小写不敏感的简单包含匹配
- `cursor` 为服务端生成的 opaque token
- `page_size` 默认 `20`，最大 `100`
- 多个条件按 `AND` 组合
- 返回结果按创建时间倒序，若创建时间相同则按 `MemoId` 倒序
- 响应体包含 `items`、`next_cursor`、`has_more`、`total_count`
- 非法日期或月份会返回 `400`

### 获取单个笔记

根据笔记ID获取完整的笔记内容。

**请求参数：**

- `id`：笔记ID（路径参数）

**响应：**

- 成功：返回完整的笔记对象
- 失败：返回相应的错误信息

### 批量获取笔记

根据提供的笔记ID列表，批量获取多个笔记。

**请求参数：**

- 请求体：笔记ID数组

**响应：**

- 成功：返回笔记对象数组
- 失败：返回相应的错误信息

### 创建笔记

创建一个新的笔记。

**请求参数：**

- 请求体：包含笔记内容和元数据的 `MemoCreate` 对象

**响应：**

- 成功：返回新创建的笔记ID
- 失败：返回相应的错误信息

### 更新笔记

更新现有笔记的内容或元数据。

**请求参数：**

- `id`：笔记ID（路径参数）
- 请求体：包含更新内容的 `MemoUpdate` 对象

**响应：**

- 成功：返回更新后的笔记ID
- 失败：返回相应的错误信息

### 删除笔记

删除指定的笔记。

**请求参数：**

- `id`：笔记ID（路径参数）

**响应：**

- 成功：返回被删除的笔记ID
- 失败：返回相应的错误信息

## 数据模型

### MemoSearchRequest

用于统一搜索笔记的请求体：

```rust
struct MemoSearchRequest {
    tag: Option<String>,
    created_at: Option<MemoDateFilter>,
    text: Option<MemoTextFilter>,
    cursor: Option<String>,
    page_size: Option<usize>,
}
```

```rust
struct MemoSearchPage {
    items: Vec<Memo>,
    next_cursor: Option<String>,
    has_more: bool,
    total_count: usize,
}
```

```rust
enum MemoDateFilter {
    Day { year: i32, month: u8, day: u8 },
    Month { year: i32, month: u8 },
    Year { year: i32 },
}
```

```rust
struct MemoTextFilter {
    contains: String,
}
```

### MemoCreate

用于创建新笔记的数据结构：

```rust
struct MemoCreate {
    content: String,
    // 其他可能的字段如标签等
}
```

### MemoUpdate

用于更新笔记的数据结构：

```rust
struct MemoUpdate {
    content: Option<String>,
    // 其他可能的字段如标签等
}
```

### Memo

完整的笔记数据结构：

```rust
struct Memo {
    id: MemoId,
    content: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    // 其他字段
}
```

## 错误处理

| 错误类型 | 触发条件 | 返回状态码 |
| -------- | -------- | ---------- |
| `MemoNotFound` | 笔记不存在 | 404 |
| `InvalidSearchQuery` | 搜索条件非法 | 400 |

## 最佳实践

1. 创建和更新笔记时应进行内容验证
2. 获取笔记列表时应考虑分页处理大量数据
3. 批量获取笔记时应限制单次请求的数量
4. 客户端应妥善处理笔记内容中的特殊字符 
