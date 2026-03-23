# Memo 数据库模块说明文档

## 模块概述

Memo 数据库模块是 Weimo 应用的核心组件之一，负责笔记数据的持久化存储和管理。该模块提供了一套统一的接口用于笔记的创建、读取、更新和删除（CRUD）操作，同时支持基于 JSON 文件的实现。

## 模块结构

```
memo/
├── interface.rs  // 定义 MemoDb trait 接口
├── json.rs       // 基于 JSON 文件的实现
└── mod.rs        // 模块导出
```

## 核心接口

### MemoDb Trait

`MemoDb` trait 定义了笔记数据库操作的核心接口，支持异步操作：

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

## JSON 实现

### JsonMemos 结构体

`JsonMemos` 是 `MemoDb` trait 的一个实现，基于 JSON 文件进行笔记数据的存储：

```rust
#[derive(Debug, Clone)]
pub struct JsonMemos {
    root_dir: PathBuf,
}
```

主要特点：

1. 每个用户的笔记存储在独立的目录中
2. 每条笔记以独立的 JSON 文件存储，文件名为笔记 ID
3. 支持完全异步的文件操作，使用 tokio 的文件系统 API

## 数据模型

### Memo

笔记核心数据结构：

```rust
pub struct Memo {
    id: MemoId,        // 笔记唯一标识符
    ct: OffsetDateTime, // 创建时间
    mt: OffsetDateTime, // 修改时间
    tags: Vec<String>,  // 标签列表
    content: String,    // 笔记内容
}
```

### MemoCreate 和 MemoUpdate

用于创建和更新笔记的辅助结构体：

```rust
pub struct MemoCreate {
    pub content: String,
    pub tags: Vec<String>,
}

pub struct MemoUpdate {
    pub content: Option<String>,
    pub tags: Option<Vec<String>>,
}
```

## 错误处理

模块使用 `WeimoResult` 和 `WeimoError` 进行错误处理，主要错误类型包括：

- `MemoNotFound`：笔记不存在
- `ReadError`：文件读取错误
- `WriteError`：文件写入错误
- `MemoSerdeError`：序列化/反序列化错误

## 使用示例

### 创建 JsonMemos 实例

```rust
let memo_db = JsonMemos::new("./storage").await;
```

### 创建笔记

```rust
let create_info = MemoCreate {
    content: "测试内容".to_string(),
    tags: vec!["标签1".to_string(), "标签2".to_string()],
};

let memo = memo_db.create("username", create_info, 1).await?;
```

### 获取笔记

```rust
let memo_id = 1;
let memo = memo_db.get("username", &memo_id).await?;
```

### 更新笔记

```rust
let update_info = MemoUpdate {
    content: Some("更新后的内容".to_string()),
    tags: None,
};

let updated_memo = memo_db.update("username", &memo_id, update_info).await?;
```

### 删除笔记

```rust
let deleted_memo = memo_db.delete("username", &memo_id).await?;
```

## 性能考虑

- 基于文件的实现适合中小规模应用
- 每个笔记使用独立文件存储，避免了整体加载的性能问题
- 文件操作完全异步，不会阻塞主线程

## 扩展性

该模块设计支持多种存储后端实现，只需实现 `MemoDb` trait：

1. 可以轻松扩展支持数据库存储（如 SQLite、PostgreSQL）
2. 可以实现内存存储用于测试
3. 可以实现分布式存储或云存储集成
