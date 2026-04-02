---
name: weimo-cli 登录失败排查
overview: 已用 curl --http1.1 确认 POST /api/auth/login 返回 200 + JSON（含 Set-Cookie），与默认 h2 下 curl (16) 形成对照。根因为 Nginx/链路上 HTTP/2 与部分 POST+响应组合不兼容。weimo-cli 应启用 reqwest http1_only()；服务端可选升级 Nginx 或调 http2 以根治。
todos:
  - id: diag-curl-proxy
    content: 本机 curl 对比 GET/POST 与协议层
    status: completed
  - id: verify-curl-post-login
    content: 同机 POST login 复现（已完成：h2 下 TLS 成功后 HTTP/2 framing 失败）
    status: completed
  - id: verify-curl-http11
    content: 同机 curl --http1.1 -v POST https://weimo.ink/api/auth/login ... 确认是否可拿到 HTTP 响应
    status: completed
  - id: reqwest-http1-only
    content: 在 weimo-cli ApiClient 的 Client::builder() 启用 http1_only()，使登录等请求走 HTTP/1.1，绕开 h2 异常路径
    status: pending
  - id: server-nginx-h2
    content: 可选：服务器查 Nginx error.log、weimo-server 日志；评估 listen 443 是否暂时关闭 http2 或升级 Nginx 以对照
    status: pending
  - id: reqwest-error-context
    content: 包装 reqwest 错误，提示 h2 异常时可试 HTTP/1.1 或 curl --http1.1 对照
    status: pending
  - id: readme-troubleshoot
    content: README 记录 curl (16)/HTTP2 framing、http1_only 行为与 WEIMO_API_BASE_URL
    status: pending
isProject: false
---

# weimo-cli 登录失败（error sending request）排查与改进

## 已确认：HTTP/1.1 下 POST 登录完全正常（2026-03-29）

```bash
curl --http1.1 -v -X POST https://weimo.ink/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"wenjun","password":"fff"}'
```

- ALPN：`http/1.1`；`HTTP/1.1 200 OK`；正文为 `token` JSON；`set-cookie: refresh_token=...` 正常。

**结论**：问题锁定为 **HTTP/2**（默认 ALPN h2 时 POST login 在帧层失败）；**非 TLS、非账号、非 Nginx 未反代 /api**。

---

## 关键新证据：POST 失败在 HTTP/2 帧层，不是 TLS

同机执行（默认 h2）：

```bash
curl -v -X POST https://weimo.ink/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"wenjun","password":"fff"}'
```

观察：

- **TLS 1.3 完整成功**，证书校验通过，ALPN 为 **h2**。
- 请求已发出：`upload completely sent off: 38 bytes`。
- 随后：`curl: (16) Error in the HTTP2 framing layer`（**CURLE_HTTP2_STREAM** 一类：HTTP/2 帧/流处理出错）。

对比：`GET https://weimo.ink/api/health` 在 **同一主机、同样 h2** 下 **200 OK**。因此：

- **不是**「POST 路径未开放」或「TLS 完全不通」。
- **高度可疑**：在 **带请求体的 POST**（及可能伴随的响应头，如 `Set-Cookie`）这条链路上，**Nginx ↔ 客户端** 或 **Nginx ↔ 127.0.0.1:8000** 的 **HTTP/2** 行为异常（协议错误、异常断连、已知 bug 组合等）。

**weimo-cli（reqwest/hyper）在 ALPN 选 h2 时，可能与 curl 命中同一条有问题的 h2 路径**，从而表现为 `error sending request`，与 curl (16) **同类问题不同客户端表现**。

## 与此前「TLS 指纹 / rustls」推断的关系

- **TLS 指纹论**：无法解释「同一 curl 进程里 TLS 已成功、仅 h2 帧层失败」。
- **rustls 论**：仍可能作为次要因素（若 h2 实现细节不同），但 **第一动作** 应是 **强制 HTTP/1.1** 验证端到端是否恢复。

## 建议验证顺序

1. **客户端对照（无需改代码）**
  `curl --http1.1 -v -X POST https://weimo.ink/api/auth/login -H 'Content-Type: application/json' -d '{"username":"wenjun","password":"fff"}'`  
  - 若 **可收到 HTTP 状态码与正文**（即使 401 JSON），则 **证实问题在 HTTP/2 路径**，weimo-cli 应 `**http1_only()`**。
2. **weimo-cli**
  在 [weimo-cli/src/api/client.rs](weimo-cli/src/api/client.rs) 的 `Client::builder()` 链上增加 `.http1_only()`（reqwest 0.13 已提供该方法）。
3. **服务端（可选）**
  查看 Nginx `error.log` 与 `weimo-server` 日志是否与 POST 时刻一致；必要时在测试环境将 `listen 443 ssl http2` 改为暂不含 `http2` 做对照（影响全站 h2，仅用于定位）。

## 历史现象备忘

- `curl https://weimo.ink/` 曾出现 TLS `SSL_ERROR_SYSCALL`，与后续 `/api/health`、POST 的 **间歇或路径无关** 情况仍可能并存；当前 **POST login** 的硬证据是 **h2 framing**。

## 错误展示与文档

- 状态栏/Context 中说明：若 `**curl --http1.1` POST 成功而默认 curl/weimo-cli 失败**，多为 **HTTP/2 兼容性问题**，非账号密码。
- README 增加：`curl (16)`、`--http1.1` 对照、CLI 默认走 HTTP/1.1 的说明（实现 `http1_only` 后）。

## 实施顺序建议

1. 用户或 CI 执行 `verify-curl-http11`（todo）。
2. 实现 `reqwest-http1-only` + 文档/错误提示（`reqwest-error-context`、`readme-troubleshoot`）。
3. 按需 `server-nginx-h2` 从服务端根治 h2（长期）。

