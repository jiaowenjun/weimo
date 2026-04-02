# 数据模型模块 (Models)

本模块包含系统中使用的各种数据模型，为整个应用程序提供数据结构定义和相关操作。

## 模块结构

```
models/
├── auth.rs     - 认证相关模型
├── claims.rs   - JWT令牌声明模型
├── memo.rs     - 笔记相关模型
├── mod.rs      - 模块导出
├── stats.rs    - 统计相关模型
└── user.rs     - 用户相关模型
```

## 模型概述

### 认证模型 (auth.rs)

认证模块提供用户身份验证和授权相关的数据结构。

**主要结构体：**
- `UserLogin`: 用户登录信息，包含用户名和密码
- `AccessToken`: 认证响应体，包含访问令牌和令牌类型

### JWT令牌声明模型 (claims.rs)

JWT令牌声明模块提供令牌的创建、验证和解码功能。

**主要结构体：**
- `Claims`: JWT令牌的声明结构体，用于身份验证和授权

**主要功能：**
- 创建访问令牌和刷新令牌
- 验证令牌有效性和过期状态
- 从HTTP请求中提取令牌

### 笔记模型 (memo.rs)

笔记模块定义了与备忘录相关的数据结构和操作。

**主要结构体：**
- `Memo`: 笔记的核心结构体，包含ID、创建时间、修改时间、标签和内容
- `MemoCreate`: 创建笔记所需的信息，包含内容和标签列表
- `MemoUpdate`: 更新笔记所需的信息，包含可选的内容和标签列表

**主要功能：**
- 创建和更新笔记
- 管理笔记内容和标签
- 计算笔记字数
- 处理创建和修改时间

### 统计模型 (stats.rs)

统计模块提供系统数据统计相关的结构和方法。

**主要结构体：**
- `Stats`: 统计信息结构体，包含笔记数量、标签数量、总字数和每日笔记数量

**主要功能：**
- 构建用户笔记的统计信息
- 计算总字数和笔记数量
- 按日期统计笔记数量

### 用户模型 (user.rs)

用户模块定义了用户相关的数据结构和操作。

**主要结构体：**
- `User`: 用户数据模型，包含用户名、哈希密码和昵称
- `UserCreate`: 创建新用户所需的信息，包含用户名、密码和可选昵称

**主要功能：**
- 创建新用户
- 验证用户密码
- 生成访问令牌
- 管理用户昵称

## 结构体详细信息

### 认证模型 (auth.rs)

#### UserLogin
用户登录信息结构体，用于接收登录请求数据。
| 成员       | 类型     | 描述                   |
| ---------- | -------- | ---------------------- |
| `username` | `String` | 用户名，用于身份识别   |
| `password` | `String` | 用户密码，用于验证身份 |

#### Token
认证响应体结构体，包含成功认证后的令牌信息。
| 成员         | 类型     | 描述                      |
| ------------ | -------- | ------------------------- |
| `token`      | `String` | 访问令牌，用于后续API访问 |
| `token_type` | `String` | 令牌类型，通常为"Bearer"  |

### JWT令牌声明模型 (claims.rs)

#### Claims
JWT令牌的声明结构体，用于身份验证和授权。
| 成员  | 类型     | 描述                   |
| ----- | -------- | ---------------------- |
| `sub` | `String` | 令牌主题，通常为用户名 |
| `exp` | `i64`    | 令牌过期时间戳         |

**主要方法**：
- `new(username: &str, duration: Duration) -> Self`: 创建新的令牌声明
- `encode(&self) -> WeimoResult<String>`: 将声明编码为JWT令牌字符串
- `decode(token: &str) -> WeimoResult<Self>`: 解码JWT令牌字符串为声明结构体
- `is_expired(&self) -> bool`: 检查令牌是否已过期
- `create_access_token(username: &str) -> WeimoResult<String>`: 创建访问令牌（30分钟有效期）
- `create_refresh_token(username: &str) -> WeimoResult<String>`: 创建刷新令牌（30天有效期）

### 笔记模型 (memo.rs)

#### Memo
笔记的核心结构体，表示一条备忘记录。
| 成员      | 类型             | 描述                            |
| --------- | ---------------- | ------------------------------- |
| `id`      | `MemoId (u32)`   | 笔记的唯一标识符                           |
| `ct_utc`  | `OffsetDateTime` | 创建时间，JSON 中按 9 元素 UTC 数组序列化 |
| `mt_utc`  | `OffsetDateTime` | 修改时间，JSON 中按 9 元素 UTC 数组序列化 |
| `tags`    | `Vec<String>`    | 标签列表，用于分类和组织笔记               |
| `content` | `String`         | 笔记内容                                   |

**主要方法**：
- `create(info: MemoCreate, id: MemoId) -> Self`: 创建新笔记
- `id(&self) -> &MemoId`: 获取笔记ID
- `content(&self) -> &str`: 获取笔记内容
- `tags(&self) -> &[String]`: 获取笔记标签
- `word_cnt(&self) -> usize`: 计算笔记字数
- `create_t(&self) -> OffsetDateTime`: 获取本地时区的创建时间
- `modify_t(&self) -> OffsetDateTime`: 获取本地时区的修改时间
- `set_content(&mut self, content: &str)`: 更新内容并更新修改时间
- `set_tags(&mut self, tags: &[String])`: 更新标签(不更新修改时间)

#### MemoCreate
创建笔记所需的信息结构体。
| 成员      | 类型          | 描述         |
| --------- | ------------- | ------------ |
| `content` | `String`      | 笔记内容     |
| `tags`    | `Vec<String>` | 笔记标签列表 |

#### MemoUpdate
更新笔记所需的信息结构体。
| 成员      | 类型                  | 描述                                   |
| --------- | --------------------- | -------------------------------------- |
| `content` | `Option<String>`      | 可选的笔记内容，如果不更新则为None     |
| `tags`    | `Option<Vec<String>>` | 可选的笔记标签列表，如果不更新则为None |

### 统计模型 (stats.rs)

#### Stats
统计信息结构体，包含用户笔记的各种统计数据。
| 成员               | 类型                | 描述                             |
| ------------------ | ------------------- | -------------------------------- |
| `note_count`       | `usize`             | 笔记总数量                       |
| `tag_count`        | `usize`             | 标签总数量                       |
| `word_count`       | `usize`             | 总字数                           |
| `daily_note_count` | `Vec<(u32, usize)>` | 每日笔记数量，格式为(日期, 数量) |

**主要方法**：
- `build<U: UserDb, M: MemoDb>(username: &str, tag_tree: &TagTree, db: &Db<U, M>) -> Self`: 构建用户笔记的统计信息

### 用户模型 (user.rs)

#### User
用户数据模型，包含用户的基本信息和认证信息。
| 成员              | 类型     | 描述                       |
| ----------------- | -------- | -------------------------- |
| `username`        | `String` | 用户名，作为唯一标识符     |
| `hashed_password` | `String` | 经过哈希处理的密码         |
| `nickname`        | `String` | 用户昵称，可以与用户名不同 |

**主要方法**：
- `username(&self) -> &str`: 获取用户名
- `nickname(&self) -> &str`: 获取昵称
- `verify_password(&self, password: &str) -> bool`: 验证密码是否正确
- `set_nickname(&mut self, nickname: &str)`: 设置用户昵称
- `create(info: UserCreate) -> Self`: 创建新用户

#### UserCreate
创建新用户所需信息结构体。
| 成员       | 类型             | 描述                             |
| ---------- | ---------------- | -------------------------------- |
| `username` | `String`         | 用户名，作为唯一标识符           |
| `password` | `String`         | 明文密码，将在创建用户时被哈希化 |
| `nickname` | `Option<String>` | 可选昵称，默认使用用户名为昵称   |

## 模型间关系

- 用户(`User`)可以创建多个笔记(`Memo`)
- 统计(`Stats`)依赖于笔记(`Memo`)和标签树(`TagTree`)数据
- 认证(`Claims`, `AccessToken`)依赖于用户(`User`)信息
- `Claims`提供JWT令牌的生成和验证，被`User`和认证流程使用

## 使用示例

### 创建用户

```rust
let user_info = UserCreate {
    username: "example_user".to_string(),
    password: "secure_password".to_string(),
    nickname: Some("示例用户".to_string()),
};

let user = User::create(user_info);
```

### 创建笔记

```rust
let memo_info = MemoCreate {
    content: "这是一条笔记内容".to_string(),
    tags: vec!["工作".to_string(), "待办".to_string()],
};

let memo = Memo::create(memo_info, 1);
```

### 生成统计信息

```rust
let stats = Stats::build(&username, &tag_tree, &db).await;
```

### 创建和验证JWT令牌

```rust
// 创建访问令牌
let token = Claims::create_access_token("example_user")?;

// 解码并验证令牌
let claims = Claims::decode(&token)?;
assert_eq!(claims.sub, "example_user");
assert!(!claims.is_expired());
```
