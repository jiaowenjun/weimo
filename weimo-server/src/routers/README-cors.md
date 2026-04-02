# CORS 层说明

`cors.rs` 根据 `ServerConfig` 构造 `tower_http::cors::CorsLayer`。

## 当前行为

- 允许的来源来自 `config.cors_allowed_origins`
- 允许的方法：
  - `GET`
  - `POST`
  - `PUT`
  - `DELETE`
  - `PATCH`
- 允许的请求头：
  - `content-type`
  - `authorization`
- `allow_credentials(true)` 已启用，用于 refresh cookie 场景

## 说明

- 默认本地开发来源列表定义在 `src/config.rs`
- 也可以通过 `--cors-origin` 或 `WEIMO_CORS_ORIGINS` 覆盖

## 继续阅读

- 路由总览：[`README.md`](./README.md)
- 项目级文档：[`../../docs/README.md`](../../docs/README.md)
