# db/driver 模块说明

`driver/` 负责把用户存储与 memo 存储组合成服务端真正使用的数据库入口。

## 当前结构

```text
driver/
├── base.rs     # 泛型 Db<U, M>
├── md.rs       # MdDb = Db<JsonUsers, MdMemos>
└── mod.rs
```

## 关键类型

- `Db<U, M>`
  - 封装用户与 memo 的组合操作
  - 对外提供 `create_user`、`delete_user`、`create_memo`、`search_memo_hits` 等统一方法
- `MdDb`
  - 当前唯一的生产实现
  - 启动时组装 `JsonUsers` 与 `MdMemos`

## 当前约束

- 生产环境没有第二套存储后端，所有真实数据都通过 `MdDb` 落盘
- 删除用户时会同时清理该用户的 memo 数据目录

## 继续阅读

- 上层编排：[`../../README.md`](../../README.md)
- 项目级文档：[`../../../../docs/README.md`](../../../../docs/README.md)
