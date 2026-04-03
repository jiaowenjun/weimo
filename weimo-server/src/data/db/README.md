# db 模块总览

`db/` 负责定义用户与 memo 的持久化接口，并把它们组合成服务端实际使用的数据库抽象。

## 当前结构

```text
db/
├── driver/     # Db<U, M> 与 MdDb
├── memo/       # MemoDb trait 与 MdMemos
├── user/       # UserDb trait 与 JsonUsers
└── mod.rs
```

## 当前导出

- `Db<U, M>`：把 `UserDb` 与 `MemoDb` 组合成统一访问入口
- `MdDb`：当前唯一的生产实现，等价于 `Db<JsonUsers, MdMemos>`
- `UserDb` / `MemoDb`：用户与 memo 的异步持久化接口

## 当前落地实现

- 用户：`JsonUsers`，数据写入 `users.json`
- memo：`MdMemos`，数据写入 `<username>/<memo_id>.md`

## 继续阅读

- 组合驱动：[`driver/README.md`](./driver/README.md)
- memo 存储：[`memo/README.md`](./memo/README.md)
- 用户存储：[`user/README.md`](./user/README.md)
- 项目级文档：[`../../../docs/README.md`](../../../docs/README.md)
