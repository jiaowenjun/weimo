# memo 存储模块说明

`memo/` 定义 memo 持久化接口，并提供当前使用的 Markdown 文件实现。

## 当前结构

```text
memo/
├── interface.rs     # MemoDb trait
├── md.rs            # MdMemos
└── mod.rs
```

## MemoDb 接口

`MemoDb` 当前负责：

- `create`
- `delete`
- `update`
- `get`
- `get_many`
- `get_ids`
- `delete_user_data`
- `search_hits`

默认 `search_hits` 会按候选 ID 读取 memo、执行 `MemoSearchQuery` 过滤，再按创建时间倒序排序。

## 当前实现：MdMemos

- 根目录：`<storage>/<username>/`
- 文件名：`<memo_id>.md`
- 文件格式：Markdown 正文 + YAML FrontMatter
- 支持创建、更新、删除、批量读取与用户目录清理

## 继续阅读

- 数据库总览：[`../README.md`](../README.md)
- 模型定义：[`../../models/README.md`](../../models/README.md)
- 项目级文档：[`../../../../docs/README.md`](../../../../docs/README.md)
