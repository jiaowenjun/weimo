# Weimo Server

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.80+-orange.svg)](https://www.rust-lang.org)
[![Axum](https://img.shields.io/badge/axum-0.8+-blue.svg)](https://github.com/tokio-rs/axum)

一个基于 Rust 和 Axum 框架构建的高性能个人笔记管理 API 服务器。Weimo Server 提供完整的用户认证、笔记管理、标签系统和统计功能，支持层次化标签管理和高效的数据查询。

## ✨ 特性

### 🔐 用户认证系统

- JWT 令牌认证
- 用户注册、登录
- 安全的密码加密（bcrypt）
- Cookie 管理支持

### 📝 笔记管理

- 创建、编辑、删除笔记
- 批量获取笔记
- 按标签筛选笔记
- 笔记内容全文搜索

### 🏷️ 层次化标签系统

- 支持多级嵌套标签（如：`编程/Rust/异步编程`）
- 标签重命名和移动
- 智能标签统计
- 标签元信息管理

### 📊 统计功能

- 笔记数量统计
- 标签数量统计
- 字数统计
- 用户活跃度分析

### 🚀 高性能架构

- 异步处理（Tokio）
- 内存高效的数据结构
- 模块化设计
- 类型安全的数据库抽象

## 🛠️ 技术栈

- **框架**: [Axum](https://github.com/tokio-rs/axum) - 现代化的 Rust web 框架
- **异步运行时**: [Tokio](https://tokio.rs/) - 高性能异步运行时
- **认证**: [jsonwebtoken](https://github.com/Keats/jsonwebtoken) - JWT 令牌处理
- **密码加密**: [bcrypt](https://github.com/Keats/rust-bcrypt) - 安全的密码哈希
- **序列化**: [Serde](https://serde.rs/) - 数据序列化/反序列化
- **日志**: [tracing](https://github.com/tokio-rs/tracing) - 结构化日志
- **命令行**: [clap](https://github.com/clap-rs/clap) - 命令行参数解析

## 📦 安装与运行

### 前置要求

- Rust 1.80+ (推荐使用 [rustup](https://rustup.rs/) 安装)
- Git

### 克隆项目

```bash
git clone https://github.com/weimo/weimo-server.git
cd weimo-server
```

### 构建项目

```bash
# 开发模式
cargo build

# 发布模式（推荐生产环境）
cargo build --release
```

### 运行服务

```bash
# 使用默认配置运行
cargo run

# 指定存储目录
cargo run -- --storage /path/to/storage

# 发布模式运行
cargo run --release
```

### 命令行参数

```bash
weimo-server [OPTIONS]

Options:
  --storage <STORAGE>  存储目录路径 [default: ~/.weimo/memos]
  -h, --help          显示帮助信息
  -V, --version       显示版本信息
```

## 🌐 API 文档

服务器默认运行在 `http://localhost:8000`

### 健康检查

```http
GET /health
```

### 认证相关

| 端点             | 方法 | 描述     | 认证 |
| ---------------- | ---- | -------- | ---- |
| `/auth/register` | POST | 用户注册 | ❌   |
| `/auth/login`    | POST | 用户登录 | ❌   |

### 用户信息

| 端点        | 方法 | 描述         | 认证 |
| ----------- | ---- | ------------ | ---- |
| `/me`       | GET  | 获取用户信息 | ✅   |
| `/me/stats` | GET  | 获取用户统计 | ✅   |

### 笔记管理

| 端点          | 方法   | 描述             | 认证 |
| ------------- | ------ | ---------------- | ---- |
| `/memo`       | POST   | 创建笔记         | ✅   |
| `/memo/ids`   | GET    | 获取笔记 ID 列表 | ✅   |
| `/memo/{id}`  | GET    | 获取单个笔记     | ✅   |
| `/memo/{id}`  | PUT    | 更新笔记         | ✅   |
| `/memo/{id}`  | DELETE | 删除笔记         | ✅   |
| `/memo/batch` | POST   | 批量获取笔记     | ✅   |

### 标签管理

| 端点             | 方法 | 描述           | 认证 |
| ---------------- | ---- | -------------- | ---- |
| `/tag/meta`      | GET  | 获取标签元信息 | ✅   |
| `/tag/{old_tag}` | PUT  | 更新标签       | ✅   |

### 请求示例

#### 用户注册

```http
POST /auth/register
Content-Type: application/json

{
  "username": "john_doe",
  "password": "secure_password",
  "nickname": "John"
}
```

#### 创建笔记

```http
POST /memo
Authorization: Bearer <access_token>
Content-Type: application/json

{
  "title": "我的第一篇笔记",
  "content": "这是笔记内容",
  "tags": ["个人", "学习/Rust"]
}
```

#### 获取笔记列表（按标签筛选）

```http
GET /memo/ids?tag=学习
Authorization: Bearer <access_token>
```

## 🏗️ 项目结构

```
src/
├── main.rs              # 应用入口点
├── error.rs             # 错误处理
├── data/                # 数据层
│   ├── mod.rs          # 模块导出
│   ├── dm.rs           # 数据管理器
│   ├── db/             # 数据库层
│   │   ├── mod.rs
│   │   ├── driver/     # 数据库驱动
│   │   ├── memo/       # 笔记数据库
│   │   └── user/       # 用户数据库
│   ├── models/         # 数据模型
│   │   ├── auth.rs     # 认证模型
│   │   ├── claims.rs   # JWT 声明
│   │   ├── memo.rs     # 笔记模型
│   │   ├── stats.rs    # 统计模型
│   │   └── user.rs     # 用户模型
│   └── tagtree/        # 标签树（基于 treebag）
│       ├── mod.rs
│       ├── tags.rs     # TagTree（标签操作与 DB 同步）
│       ├── meta.rs     # TreeMeta（标签树元信息）
│       └── README.md   # 模块说明
└── routers/            # 路由层
    ├── mod.rs          # 模块导出
    ├── state.rs        # 应用状态
    ├── cors.rs         # CORS 中间件
    ├── auth.rs         # 认证路由
    ├── me.rs           # 用户信息路由
    ├── memo.rs         # 笔记路由
    └── tag.rs          # 标签路由
```

## 🏛️ 架构设计

### 分层架构

```
┌─────────────────┐
│   路由层 (Routers) │  ← HTTP 请求处理、参数验证、响应格式化
├─────────────────┤
│   业务层 (AppState) │  ← 业务逻辑、权限控制、数据校验
├─────────────────┤
│   数据层 (DataManager) │  ← 数据管理、缓存、事务处理
├─────────────────┤
│   存储层 (Database) │  ← 数据持久化、查询优化
└─────────────────┘
```

### 核心组件

#### DataManager

- 管理用户会话和笔记数据
- 维护内存中的标签树结构（内部基于 treebag）
- 提供高效的数据查询接口
- 支持并发访问控制

#### TagTree

- 层次化标签管理系统
- 支持标签的创建、删除、重命名、移动
- 高效的笔记-标签关联查询
- 自动维护标签统计信息
- 内部基于 treebag 的路径树结构

#### 认证系统

- JWT 令牌生成和验证
- 基于中间件的权限控制
- 安全的会话管理

## 🔧 配置

### 环境变量

| 变量名          | 描述     | 默认值             |
| --------------- | -------- | ------------------ |
| `RUST_LOG`      | 日志级别 | `info`             |
| `WEIMO_STORAGE` | 存储目录 | `~/.weimo/storage` |

### 日志配置

```bash
# 启用调试日志
export RUST_LOG=debug
cargo run

# 启用特定模块的调试日志
export RUST_LOG=weimo_server::data=debug,weimo_server::routers=info
cargo run
```

## 🧪 测试

项目包含完整的 API 测试套件：

```bash
# 运行服务器
cargo run

# 在另一个终端运行测试
python src/test.py
```

测试覆盖：

- 用户注册和登录
- 笔记的完整 CRUD 操作
- 标签系统功能
- 权限验证
- 错误处理

## 📊 性能特性

### 内存效率

- 智能的数据结构设计，减少内存分配
- Rust 的零开销抽象，编译时优化
- 高效的标签树索引，O(1) 查询复杂度

### 并发处理

- 基于 Tokio 的异步处理
- 支持数千个并发连接
- 非阻塞 I/O 操作

### 数据一致性

- ACID 事务支持
- 原子操作保证数据完整性
- 乐观锁机制减少竞争

## 🤝 贡献指南

我们欢迎所有形式的贡献！

### 开发流程

1. Fork 本仓库
2. 创建功能分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add some amazing feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 开启 Pull Request

### 代码规范

- 遵循 Rust 官方代码风格 (`cargo fmt`)
- 通过 Clippy 检查 (`cargo clippy`)
- 添加适当的测试用例
- 更新相关文档

### 提交信息格式

```
type(scope): description

[optional body]

[optional footer]
```

类型：

- `feat`: 新功能
- `fix`: 修复 bug
- `docs`: 文档更新
- `style`: 代码格式调整
- `refactor`: 代码重构
- `test`: 测试相关
- `chore`: 构建或辅助工具的变动

## 📝 许可证

本项目采用 MIT 许可证。详见 [LICENSE](LICENSE) 文件。

## 👨‍💻 作者

- **Weimo** - [weimo@weimo.cc](mailto:weimo@weimo.cc)

## 🙏 致谢

感谢以下开源项目：

- [Axum](https://github.com/tokio-rs/axum) - 优秀的 web 框架
- [Tokio](https://tokio.rs/) - 强大的异步运行时
- [Serde](https://serde.rs/) - 序列化库
- [Tracing](https://github.com/tokio-rs/tracing) - 观测工具

## 📞 联系方式

- 主页: [https://weimo.cc](https://weimo.cc)
- 仓库: [https://github.com/weimo/weimo-server](https://github.com/weimo/weimo-server)
- 问题反馈: [GitHub Issues](https://github.com/weimo/weimo-server/issues)

---

<div align="center">
  Made with ❤️ by Weimo Team
</div>
