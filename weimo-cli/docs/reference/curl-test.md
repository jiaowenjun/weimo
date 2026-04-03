# weimo-cli / API curl 联调指南

面向以 `https://weimo.ink/api` 为基址的 HTTPS API。认证方式为 **JSON POST 登录**，不是 HTTP Basic（不要用 `curl -u` 当作 API 认证）。

## 环境变量（推荐）

避免把密码写进命令行历史，可先导出：

```bash
# export WEIMO_API_BASE="https://weimo.ink/api"
export WEIMO_API_BASE="https://weimo.ink/api"
export WEIMO_USER="wenjun"
export WEIMO_PASS="fff"
```

下文示例默认使用 `$WEIMO_API_BASE`、`$WEIMO_USER`、`$WEIMO_PASS`。

## 检查 curl 是否支持 HTTP/2

```bash
curl -V
```

输出中含 `HTTP2` 时，一般可对 HTTPS 通过 ALPN 使用 HTTP/2。若无，可安装带 nghttp2 的 curl（例如 Homebrew 的 `curl`）。

## 测试 HTTP/1.1 与 HTTP/2

### 打印本次请求实际使用的 HTTP 版本

`%{http_version}` 反映协商后的协议（常见为 `1.1` 或 `2`）。

**轻量探测（POST 登录路径，无 body）：**

```bash
curl -sS --http1.1 -o /dev/null -w "http_version=%{http_version} http_code=%{http_code}\n" \
  "${WEIMO_API_BASE%/}/auth/login"

curl -sS --http2 -o /dev/null -w "http_version=%{http_version} http_code=%{http_code}\n" \
  "${WEIMO_API_BASE%/}/auth/login"
```

未带 body 时，`http_code` 可能是 `405 Method Not Allowed`，仍可用于确认 **TLS + ALPN 下的 HTTP 版本**。

**带登录 JSON（业务语义正确，可看 200 与响应体）：**

```bash
curl -sS --http1.1 -X POST \
  -H 'Content-Type: application/json' \
  -d "{\"username\":\"${WEIMO_USER}\",\"password\":\"${WEIMO_PASS}\"}" \
  -w "\nhttp_version=%{http_version} http_code=%{http_code}\n" \
  "${WEIMO_API_BASE%/}/auth/login"

curl -sS --http2 -X POST \
  -H 'Content-Type: application/json' \
  -d "{\"username\":\"${WEIMO_USER}\",\"password\":\"${WEIMO_PASS}\"}" \
  -w "\nhttp_version=%{http_version} http_code=%{http_code}\n" \
  "${WEIMO_API_BASE%/}/auth/login"
```

- 若 `--http2` 报错类似 **HTTP/2 was not negotiated**，通常表示服务端或中间层未提供 ALPN `h2`，或本机 curl 无 HTTP/2。
- 成功登录时响应 JSON 含 `token`、`token_type`（与 [`UserLogin`](../../src/model.rs) / [`Token`](../../src/model.rs) 一致）。

### 用详细模式核对 ALPN（可选）

```bash
curl -v --http2 -X POST \
  -H 'Content-Type: application/json' \
  -d "{\"username\":\"${WEIMO_USER}\",\"password\":\"${WEIMO_PASS}\"}" \
  "${WEIMO_API_BASE%/}/auth/login" 2>&1 | head -n 50
```

在 TLS 握手附近查找 `**ALPN: server accepted h2**`（HTTP/2）或 `**http/1.1**`。

## 使用访问令牌调用受保护接口

登录成功后从 JSON 取出 `token`，后续请求加：

```bash
Authorization: Bearer <token>
```

示例（将 `ACCESS_TOKEN` 换为实际值）：

```bash
curl -sS --http2 \
  -H "Authorization: Bearer ${ACCESS_TOKEN}" \
  "${WEIMO_API_BASE%/}/me"
```

路径以服务端路由为准；CLI 中与 `base_url` 拼接的相对路径见 [`../../src/api/`](../../src/api)（如 `auth/login`、`me` 等）。

## 结果对照简表


| 现象                                   | 含义                             |
| ------------------------------------ | ------------------------------ |
| `--http1.1` 且 `http_version` 为 `1.1` | 走 HTTP/1.1                     |
| `--http2` 且 `http_version` 为 `2`     | HTTPS 上协商到 HTTP/2              |
| `--http2` 失败或非 `2`                   | 可能仅启用 HTTP/1.1，或 curl/链路不支持 h2 |


## 安全提示

- 密码出现在环境变量、进程列表与可能的 shell 历史中；勿对生产账号长期使用本指南中的明文方式。
- 勿将含真实密码的脚本提交到仓库。
