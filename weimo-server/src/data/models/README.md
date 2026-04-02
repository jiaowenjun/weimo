# models 模块总览

`models/` 定义 `weimo-server` 暴露和内部使用的数据模型、搜索结构与请求 DTO。

## 当前结构

```text
models/
├── auth.rs          # UserLogin / Token
├── claims.rs        # JWT Claims
├── memo.rs          # Memo / MemoCreate / MemoUpdate / MemoId
├── memo_search.rs   # MemoSearchQuery / MemoSearchRequest / MemoSearchPage
├── request.rs       # NicknameUpdateRequest / TagRenameRequest
├── stats.rs         # Stats
└── user.rs          # User / UserCreate / UserView
```

## 当前导出重点

- 认证：
  - `UserLogin`
  - `Token`
  - `Claims`
- memo：
  - `Memo`
  - `MemoCreate`
  - `MemoUpdate`
  - `MemoSearchQuery`
  - `MemoSearchRequest`
  - `MemoSearchPage`
- 用户：
  - `User`
  - `UserCreate`
  - `UserView`
- 请求 DTO：
  - `NicknameUpdateRequest`
  - `TagRenameRequest`
- 统计：
  - `Stats`

## 说明

- `MemoSearchRequest` 通过 `flatten` 直接暴露 `tag`、`created_at`、`text`、`cursor`、`page_size`
- `Memo` 的落盘格式由 `memo.rs` 统一维护，使用 Markdown + FrontMatter
- `Claims` 负责 access token 与 refresh token 的编码、解码与校验

## 继续阅读

- 数据层总览：[`../README.md`](../README.md)
- 项目级文档：[`../../../docs/README.md`](../../../docs/README.md)
