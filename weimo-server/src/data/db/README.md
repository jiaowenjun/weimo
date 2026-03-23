# 数据库模块说明文档

## 模块概述

数据库模块是 Weimo 应用的基础架构组件，负责所有持久化数据的存储和管理。该模块采用分层设计，通过特质（Trait）定义统一接口，实现了用户数据和笔记数据的管理功能，并提供了基于 JSON 文件的具体实现。

## 模块结构

```
db/
├── driver/         - 综合数据库驱动实现
│   ├── base.rs     - 定义基础数据库结构
│   ├── json.rs     - JSON 数据库实现
│   └── mod.rs      - 模块导出
├── memo/           - 笔记数据库模块
│   ├── interface.rs - 定义 MemoDb 接口
│   ├── json.rs     - 基于 JSON 文件的实现
│   └── mod.rs      - 模块导出
├── user/           - 用户数据库模块
│   ├── interface.rs - 定义 UserDb 接口
│   ├── json.rs     - 基于 JSON 文件的实现
│   └── mod.rs      - 模块导出
└── mod.rs          - 主模块导出
```

## 核心接口

### 综合数据库结构 (Db)

`Db` 结构体整合了用户数据库和笔记数据库，提供统一的访问接口：

```rust
pub struct Db<U: UserDb, M: MemoDb> {
    user_db: U,
    memo_db: M,
}
```

### 用户数据库接口 (UserDb)

`UserDb` 特质定义了用户数据管理的核心接口：

```rust
#[async_trait]
pub trait UserDb: Send + Sync + Clone {
    async fn create(&mut self, info: UserCreate) -> WeimoResult<User>;
    async fn delete(&mut self, username: &str) -> WeimoResult<()>;
    async fn update_nickname(&mut self, username: &str, nickname: &str) -> WeimoResult<()>;
    async fn get(&self, username: &str) -> WeimoResult<User>;
    async fn get_all_users(&self) -> Vec<String>;
    async fn exists(&self, username: &str) -> bool;
}
```

### 笔记数据库接口 (MemoDb)

`MemoDb` 特质定义了笔记数据管理的核心接口：

```rust
#[async_trait::async_trait]
pub trait MemoDb: Send + Sync + Clone {
    async fn create(&mut self, user: &str, info: MemoCreate, id: MemoId) -> WeimoResult<Memo>;
    async fn delete(&mut self, user: &str, id: &MemoId) -> WeimoResult<Memo>;
    async fn update(&mut self, user: &str, id: &MemoId, info: MemoUpdate) -> WeimoResult<Memo>;
    async fn get(&self, user: &str, id: &MemoId) -> WeimoResult<Memo>;
    async fn get_many(&self, user: &str, ids: &[MemoId]) -> WeimoResult<Vec<Memo>>;
    async fn exists(&self, user: &str, id: &MemoId) -> bool;
    async fn get_ids(&self, user: &str) -> Vec<MemoId>;
}
```

## 实现细节

### JSON 数据库实现 (JsonDb)

`JsonDb` 是 `Db<JsonUsers, JsonMemos>` 的类型别名，提供了基于 JSON 文件的完整数据库实现：

```rust
pub type JsonDb = Db<JsonUsers, JsonMemos>;
```

主要特点：

1. **文件存储**：用户数据存储在单一 JSON 文件中，笔记数据每条存储为独立文件
2. **异步操作**：所有数据库操作都是异步的，使用 Tokio 运行时
3. **容错处理**：自动处理文件不存在、格式错误等异常情况
4. **线程安全**：实现了 `Send` 和 `Sync` 特质，支持并发访问

### 用户数据存储 (JsonUsers)

`JsonUsers` 结构体实现了 `UserDb` 特质，提供基于 JSON 文件的用户数据存储：

- 用户数据存储在单一 JSON 文件中
- 内存中维护用户哈希表，提高访问效率
- 支持用户创建、查询、更新和删除操作

### 笔记数据存储 (JsonMemos)

`JsonMemos` 结构体实现了 `MemoDb` 特质，提供基于 JSON 文件的笔记数据存储：

- 每个用户的笔记存储在独立的目录中
- 每条笔记以独立的 JSON 文件存储，文件名为笔记 ID
- 支持笔记的创建、查询、更新和删除操作

## 错误处理

数据库模块使用 `WeimoResult` 和 `WeimoError` 进行统一的错误处理，主要错误类型包括：

- 用户相关错误：`UserNotFound`、`UserAlreadyExists`、`InvalidUsername`
- 笔记相关错误：`MemoNotFound`
- 文件操作错误：`ReadError`、`WriteError`、`SerdeError`

## 使用示例

### 创建数据库实例

```rust
// 创建基于 JSON 的数据库实例
let mut db = JsonDb::new("./storage").await;
```

### 用户操作

```rust
// 创建用户
let user_info = UserCreate {
    username: "testuser".to_string(),
    password: "hashed_password".to_string(),
    nickname: Some("Test User".to_string()),
};
let user = db.create_user(user_info).await?;

// 获取用户信息
let user = db.get_user("testuser").await?;
```

### 笔记操作

```rust
// 创建笔记
let memo_info = MemoCreate {
    content: "测试内容".to_string(),
    tags: vec!["标签1".to_string(), "标签2".to_string()],
};
let memo = db.create_memo("testuser", memo_info, 1).await?;

// 获取笔记
let memo = db.get_memo("testuser", &1).await?;
```

## 扩展性

数据库模块设计支持多种存储后端实现：

1. 当前提供基于 JSON 文件的实现，适合小型应用
2. 可以扩展支持关系型数据库（如 SQLite、PostgreSQL）
3. 可以实现 NoSQL 数据库存储（如 MongoDB）
4. 可以实现分布式存储或云存储集成

通过实现 `UserDb` 和 `MemoDb` 特质，可以轻松切换不同的存储后端，而不需要修改上层业务逻辑。
