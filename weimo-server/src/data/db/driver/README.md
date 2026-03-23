# Driver 模块说明文档

## 概述

Driver 模块是 Weimo 应用的数据库驱动层，负责提供统一的数据库访问接口，将用户数据库和笔记数据库整合在一起。该模块采用抽象接口设计，支持不同的数据库实现，目前主要实现了基于 JSON 文件的存储方式。

## 模块组件

### 1. 基础接口 (`base.rs`)

定义了通用数据库结构 `Db<U, M>`，它是一个泛型结构体，整合了用户数据库和笔记数据库：

- `U`: 实现了 `UserDb` trait 的用户数据库
- `M`: 实现了 `MemoDb` trait 的笔记数据库

`Db` 结构体提供了完整的用户和笔记管理 API，包括：

- 用户管理：创建、删除、更新、查询用户
- 笔记管理：创建、删除、更新、查询笔记

### 2. JSON 实现 (`json.rs`)

提供了基于 JSON 文件的数据库实现 `JsonDb`，是 `Db<JsonUsers, JsonMemos>` 的类型别名。

`JsonDb` 特性：
- 将用户数据存储在单一 JSON 文件中
- 每个用户的笔记以单独的 JSON 文件存储
- 提供持久化存储和数据一致性保证

## 使用示例

### 初始化数据库

```rust
use crate::data::JsonDb;
use std::path::Path;

async fn init_db() -> JsonDb {
    // 指定数据存储根目录
    let storage_path = Path::new("./storage");
    JsonDb::new(storage_path).await
}
```

### 用户操作

```rust
use crate::data::{JsonDb, UserCreate};

async fn user_operations(mut db: JsonDb) {
    // 创建用户
    let user_info = UserCreate {
        username: "test_user".to_string(),
        password: "hashed_password".to_string(),
        nickname: Some("Test User".to_string()),
    };
    let user = db.create_user(user_info).await.unwrap();
    
    // 检查用户是否存在
    let exists = db.user_exists("test_user").await;
    
    // 获取用户信息
    let user = db.get_user("test_user").await.unwrap();
    
    // 更新用户昵称
    db.update_user_nickname("test_user", "New Name").await.unwrap();
    
    // 获取所有用户
    let all_users = db.get_all_users().await;
}
```

### 笔记操作

```rust
use crate::data::{JsonDb, MemoCreate, MemoUpdate, MemoId};

async fn memo_operations(mut db: JsonDb) {
    // 创建笔记
    let memo_info = MemoCreate {
        content: "笔记内容".to_string(),
        tags: vec!["标签1".to_string(), "标签2".to_string()],
    };
    let memo_id = 1; // 笔记ID
    let memo = db.create_memo("test_user", memo_info, memo_id).await.unwrap();
    
    // 更新笔记
    let update_info = MemoUpdate {
        content: Some("更新后的内容".to_string()),
        tags: Some(vec!["新标签".to_string()]),
    };
    let updated_memo = db.update_memo("test_user", &memo_id, update_info).await.unwrap();
    
    // 获取笔记
    let memo = db.get_memo("test_user", &memo_id).await.unwrap();
    
    // 获取用户所有笔记ID
    let all_memo_ids = db.get_memo_ids("test_user").await;
    
    // 批量获取笔记
    let memos = db.get_memos("test_user", &[1, 2, 3]).await.unwrap();
    
    // 删除笔记
    let deleted_memo = db.delete_memo("test_user", &memo_id).await.unwrap();
}
```

## 错误处理

Driver 模块使用 `WeimoResult` 和 `WeimoError` 类型进行错误处理，常见错误包括：

- `UserNotFound`: 用户不存在
- `UserAlreadyExists`: 用户已存在
- `MemoNotFound`: 笔记不存在
- `IoError`: 文件操作错误

所有操作都会返回 `WeimoResult<T>` 类型，可以通过 `unwrap()` 或 `?` 操作符处理错误。
