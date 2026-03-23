# Auth 路由模块说明文档

## 概述

Auth 路由模块负责处理用户认证相关的所有请求，包括用户注册、登录和令牌刷新。该模块实现了基于 JWT（JSON Web Token）的双令牌认证机制，提供了安全且高效的用户认证方案。

## 路由列表

| 路径        | 方法 | 功能描述         | 认证要求     | 请求体参数   | 响应数据      |
| ----------- | ---- | ---------------- | ------------ | ------------ | ------------- |
| `/register` | POST | 注册             | 无需认证     | `UserCreate` | `User`        |
| `/login`    | POST | 登录并获取双令牌 | 无需认证     | `UserLogin`  | `AccessToken` |
| `/refresh`  | POST | 刷新*访问令牌*   | 需*刷新令牌* | 无           | `AccessToken` |

## 双令牌认证机制

本系统采用了双令牌（Access Token + Refresh Token）认证机制，这是一种广泛应用于现代 Web 应用的安全认证方案。

### 令牌类型

1. **访问令牌（Access Token）**
   - 短期有效（30分钟）
   - 用于访问受保护的 API 资源
   - 以 JSON 形式返回给客户端
   - 客户端需在请求头中携带：`Authorization: Bearer <access_token>`

2. **刷新令牌（Refresh Token）**
   - 长期有效（30天）
   - 仅用于获取新的*访问令牌*
   - 存储在 HTTP-only Cookie 中，增强安全性
   - 自动随请求发送，客户端 JavaScript 无法直接访问

### 工作流程

1. **用户登录流程**
   - 用户提交用户名和密码
   - 服务器验证凭据
   - 验证成功后，服务器生成：
     - *访问令牌*（30分钟有效）
     - *刷新令牌*（30天有效）
   - *刷新令牌*设置为 HTTP-only Cookie
   - *访问令牌*返回给客户端

2. **API 访问流程**
   - 客户端在请求头中携带*访问令牌*
   - 服务器验证令牌的有效性
   - 令牌有效时，处理请求并返回数据
   - 令牌过期时，返回 401 错误

3. **令牌刷新流程**
   - 当*访问令牌*过期时，客户端请求 `/refresh` 端点
   - 服务器从 Cookie 中获取*刷新令牌*
   - 验证*刷新令牌*的有效性和过期状态
   - 如有效，生成新的*访问令牌*并返回
   - 如无效，返回 401 错误，用户需重新登录

### 安全特性

1. **令牌分离**
   - *访问令牌*短期有效，降低被盗用的风险
   - *刷新令牌*存储在 HTTP-only Cookie 中，防止 XSS 攻击

2. **令牌结构**
   - 令牌使用 JWT 格式，包含：
     - `sub`：用户标识（用户名）
     - `exp`：过期时间戳

3. **令牌验证**
   - 服务器验证令牌签名，确保令牌未被篡改
   - 检查令牌是否过期
   - 验证令牌中的用户是否存在

## 实现细节

### 令牌生成

```rust
// 创建*访问令牌*（30分钟有效）
let access_token = Claims::create_access_token(user.username())?;

// 创建*刷新令牌*（30天有效）
let refresh_token = Claims::create_refresh_token(user.username())?;
```

### 令牌存储

- *访问令牌*：返回给客户端，由客户端存储（通常在内存或本地存储中）
- *刷新令牌*：存储在 HTTP-only Cookie 中

```rust
cookies.add(
    Cookie::build(("refresh_token", refresh_token))
        .http_only(true)
        .path("/")
        .build(),
);
```

### 令牌验证

系统通过 Axum 提取器自动从请求头中提取和验证*访问令牌*：

```rust
async fn handler<U: UserDb, M: MemoDb>(
    claims: Claims,
    State(state): State<AppState<U, M>>,
) -> WeimoResult<Json<T>> {
    // claims 参数会自动从请求头中提取并验证 JWT
    // ...
}
```

## 错误处理

| 错误类型            | 触发条件                 | 返回状态码 |
| ------------------- | ------------------------ | ---------- |
| `UserAlreadyExists` | 注册时用户名已存在       | 409        |
| `UserNotFound`      | 登录或操作时用户不存在   | 404        |
| `InvalidPassword`   | 登录时密码错误           | 401        |
| `InvalidToken`      | 令牌无效、已过期或被篡改 | 401        |

## 最佳实践

1. 客户端应在每次收到 401 错误时尝试*刷新令牌*
2. 如果*刷新令牌*也失效，则引导用户重新登录
3. 客户端应妥善存储*访问令牌*，避免泄露
4. 服务器不应在日志中记录完整的令牌内容
