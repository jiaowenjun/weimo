# user 存储模块说明

`user/` 定义用户持久化接口，并提供当前使用的 JSON 文件实现。

## 当前结构

```text
user/
├── interface.rs     # UserDb trait
├── json.rs          # JsonUsers
└── mod.rs
```

## UserDb 接口

`UserDb` 当前负责：

- `create`
- `delete`
- `update_nickname`
- `get`
- `get_all_users`
- `exists`

## 当前实现：JsonUsers

- 数据文件：`<storage>/users.json`
- 存储内容：用户名、bcrypt 哈希后的密码、昵称
- 默认 nickname：如果注册时不传，使用 `username`

## 继续阅读

- 数据库总览：[`../README.md`](../README.md)
- 用户模型：[`../../models/README.md`](../../models/README.md)
- 项目级文档：[`../../../../docs/README.md`](../../../../docs/README.md)
