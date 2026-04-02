# treebag 模块说明

`treebag/` 现在是 `weimo-server` 的内部树索引模块，负责承载标签路径树的底层实现，不再作为 workspace 顶层独立 crate 存在。

## 当前结构

```text
treebag/
├── error.rs     # TreeError / TreeResult
├── node.rs      # 树节点与 bag 语义
├── tree.rs      # Tree<T> 主体实现
├── treeview.rs  # TreeView 只读视图
└── mod.rs
```

## 负责什么

- 维护“分层路径 -> 数据项”的树形索引
- 提供路径移动 / 合并、按子树聚合查询和只读树视图
- 为 `data/tagtree/` 提供标签树底层能力

## 在服务端中的位置

- 对外只作为 `weimo-server` 内部模块使用，入口是 `crate::treebag`
- 当前主要调用方是 [`../data/tagtree/tags.rs`](../data/tagtree/tags.rs)
- `cargo test -p weimo-server` 会一并执行这里的单元测试

## 核心语义

- 路径使用 `/` 分隔，例如 `work/project`
- 空路径 `""` 表示根节点；根节点展示名由 `Tree::new(root_name)` 决定
- 每个节点都维护一个 `bag`，其中的 item 采用集合语义去重
- 同一个 item 可以同时挂到多个路径
- `move_path` 执行的是“移动 / 合并子树”，而不是简单替换路径字符串

## 继续阅读

- 标签树上层封装：[`../data/tagtree/README.md`](../data/tagtree/README.md)
- 服务端文档索引：[`../../docs/README.md`](../../docs/README.md)
