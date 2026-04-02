# auth 路由说明

`auth.rs` 负责用户注册、登录和 access token 刷新。

## 路由

| 方法 | 路径 | 认证 | 说明 |
| --- | --- | --- | --- |
| `POST` | `/auth/register` | 否 | 创建用户，响应 `UserView` |
| `POST` | `/auth/login` | 否 | 校验用户名密码，响应 `Token` 并写入 `refresh_token` Cookie |
| `POST` | `/auth/refresh` | Cookie | 校验 `refresh_token`，返回新的 access token |

## 当前行为

- access token 有效期 30 分钟
- refresh token 有效期 30 天
- `refresh_token` Cookie 使用：
  - `HttpOnly`
  - `Path=/`
  - `SameSite=Lax`
  - `Secure` 由 `ServerConfig.refresh_cookie_secure` 决定

## 依赖

- `Claims`：创建与验证 JWT
- `AppState`：访问用户与配置
- `tower_cookies::Cookies`：写入 / 读取 refresh cookie

## 继续阅读

- 路由总览：[`README.md`](./README.md)
- 项目级文档：[`../../docs/README.md`](../../docs/README.md)
