# 用户模块 (User Module)

## 概述

用户模块提供了用户数据的管理功能，包括用户的创建、查询、更新和删除等操作。该模块采用特质（Trait）设计模式，定义了统一的用户数据库接口，并提供了基于JSON文件的具体实现。

## 模块结构

```
user/
├── interface.rs  - 定义用户数据库接口特质
├── json.rs       - 提供基于JSON文件的实现
└── mod.rs        - 模块导出声明
```

## 接口说明

用户数据库接口 `UserDb` 定义在 `interface.rs` 中，提供以下功能：

### 核心方法

| 方法              | 描述             | 返回值              |
| ----------------- | ---------------- | ------------------- |
| `create`          | 创建新用户       | `WeimoResult<User>` |
| `delete`          | 删除指定用户     | `WeimoResult<()>`   |
| `update_nickname` | 修改用户昵称     | `WeimoResult<()>`   |
| `get`             | 获取用户信息     | `WeimoResult<User>` |
| `get_all_users`   | 获取所有用户名   | `Vec<String>`       |
| `exists`          | 检查用户是否存在 | `bool`              |

### 错误处理

用户操作可能产生以下错误：

- `UserError::AlreadyExists` - 创建用户时用户名已存在
- `UserError::NotFound` - 用户不存在
- `UserError::InvalidUsername` - 用户名不合法
- `UserError::WriteError` - 写入数据失败

## JSON 实现

`JsonUsers` 结构体提供了基于JSON文件的用户数据存储实现：

- 使用文件系统持久化存储用户数据
- 内存中维护用户哈希表，提高访问效率
- 自动处理文件读写和序列化/反序列化

### 主要特点

1. **自动创建**：如果指定路径不存在，会自动创建文件
2. **容错处理**：处理文件格式错误和IO异常
3. **线程安全**：实现了 `Send` 和 `Sync` 特质，支持并发访问
4. **异步操作**：所有方法都是异步的，使用 Tokio 运行时

## 使用示例

### 创建用户数据库

```rust
use crate::data::db::user::JsonUsers;

// 创建基于JSON文件的用户数据库
let mut users = JsonUsers::new("storage/users.json").await;
```

### 用户操作

```rust
// 创建用户
let user_info = UserCreate {
    username: "newuser".to_string(),
    password: "password123".to_string(),
    nickname: Some("New User".to_string()),
};
let user = users.create(user_info).await?;

// 检查用户是否存在
let exists = users.exists("newuser").await;

// 获取用户信息
let user = users.get("newuser").await?;

// 更新用户昵称
users.update_nickname("newuser", "Updated Name").await?;

// 获取所有用户
let all_users = users.get_all_users().await;

// 删除用户
users.delete("newuser").await?;
```

## 安全性

- 用户密码使用 bcrypt 算法哈希存储，不保存明文密码
- 身份验证通过 JWT 令牌实现，支持访问令牌和刷新令牌
- 提供完整的错误处理和日志记录
