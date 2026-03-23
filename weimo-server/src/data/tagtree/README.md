# TagTree（基于 treebag）

## 概述

`TagTree` 是标签系统的内存索引：为每个用户维护一棵“路径树”，用于把标签路径（例如 `学习/Rust/异步`）与 `MemoId` 关联起来，并提供快速查询与标签迁移能力。

本模块不再维护自研树结构，内部统一使用外部 crate `treebag` 提供的 `Tree` / `TreeView`。

## 路径约定

- 标签路径使用 `/` 分隔层级，例如 `parent/child/grandchild`
- 空字符串 `""` 表示根路径
- 当笔记无标签时，会把该笔记挂到根路径 `""`

## 主要结构

### TagTree

- 每个用户一个 `TagTree`
- 内部树结构为 `treebag::Tree<MemoId>`
- 核心职责：维护标签路径与 `MemoId` 的关联、支持路径迁移，并提供与数据库的 build/save 同步能力

### TreeMeta

`TreeMeta` 是标签树的可序列化元信息，用于 API 返回与前端展示。它由 `treebag::TreeView` 转换得到（`TagTree::to_meta`）。

字段与实现保持一致：

```rust
pub struct TreeMeta {
    pub label: String,
    pub tag: String,
    pub item_count: usize,
    pub children: Vec<TreeMeta>,
}
```

## 主要 API（语义说明）

- `new(username)`：创建用户的标签树；根节点路径为 `""`
- `add_memo(id, tags)`：将笔记关联到多个标签路径；若 `tags` 为空则关联到根路径
- `del_memo(id, tags)`：从多个标签路径移除笔记；若 `tags` 为空则从根路径移除
- `upd_memo(id, new_tags)`：移动笔记的标签集合；若 `new_tags` 为空则移动到根路径
- `upd_tag(tag, new_tag)`：重命名或移动标签路径（同时迁移其子路径）
- `get_tags()`：列出所有已存在的标签路径
- `get_memo_ids(tag)`：获取某标签路径及其所有子路径下的笔记 ID 列表（按 ID 降序排序）
- `get_memo_tags(id)`：获取某笔记关联的所有标签路径
- `to_meta()`：返回用于展示的 `TreeMeta`

## 与数据库的同步

- `build(driver)`：从数据库读取该用户所有笔记，按笔记标签逐个 `add_memo` 构建内存索引
- `save(driver)`：反向遍历标签路径，收集每个 `MemoId` 的标签集合并批量回写到数据库
- `upd_tag_and_save(tag, new_tag, driver)`：先迁移标签路径，再回写数据库

## 错误处理

树相关的路径迁移/查询错误由 `treebag` 抛出（`treebag::TreeError`），在服务侧会被映射为 `WeimoError::TreeError`，对外统一以 `WeimoResult<T>` 返回。
