# tagtree 模块说明

`tagtree/` 维护每个用户的标签树索引，用于标签筛选、标签重命名和树形元信息展示。

## 当前结构

```text
tagtree/
├── meta.rs      # TreeMeta
├── tags.rs      # TagTree
└── mod.rs
```

## TagTree 当前职责

- `add_memo(id, tags)`：把 memo 关联到多个标签路径
- `del_memo(id, tags)`：从标签路径移除 memo
- `upd_memo(id, tags)`：根据新标签集合更新索引
- `upd_tag(old_tag, new_tag)`：重命名标签路径
- `get_memo_ids(tag)`：获取某标签及其子标签下的 memo ID
- `get_memo_tags(id)`：获取某条 memo 当前挂载的标签
- `to_meta()`：生成路由层返回的 `TreeMeta`

## 当前实现特点

- 底层树结构来自 `crate::treebag::Tree<MemoId>`，实现位于 [`../../treebag/README.md`](../../treebag/README.md)
- 每个用户拥有独立的 `TagTree`
- `DataManager` 在启动时会为已有用户构建该索引

## 继续阅读

- 数据层总览：[`../README.md`](../README.md)
- 项目级文档：[`../../../docs/README.md`](../../../docs/README.md)
