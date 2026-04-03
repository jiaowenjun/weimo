# data 模块总览

`data/` 是 `weimo-server` 的数据层入口，负责三件事：

1. 定义并导出持久化接口与落地实现
2. 管理用户级 memo 索引、统计与标签树
3. 对路由层暴露统一的数据模型与 DTO

## 当前结构

```text
data/
├── db/         # 持久化接口与具体实现
├── dm.rs       # DataManager，负责服务端数据编排
├── models/     # Memo / User / Claims / Search / Stats / Request DTO
└── tagtree/    # 每个用户的标签树索引
```

## 当前实现重点

- `DataManager` 内部持有共享 `Db<U, M>` 和按用户分区的 `MemoManager`
- 生产实现使用：
  - `JsonUsers` -> `users.json`
  - `MdMemos` -> `<username>/<memo_id>.md`
  - `MdDb = Db<JsonUsers, MdMemos>`
- 路由层主要通过 `AppState -> DataManager -> Db` 访问数据

## 继续阅读

- 数据库抽象：[`db/README.md`](./db/README.md)
- 模型与 DTO：[`models/README.md`](./models/README.md)
- 标签树索引：[`tagtree/README.md`](./tagtree/README.md)
- 项目级文档：[`../../docs/README.md`](../../docs/README.md)
