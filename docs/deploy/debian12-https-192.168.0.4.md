# Weimo 手工部署指南 v2

**（Debian 12 + HTTPS 自签名 + 192.168.0.4）**

本指南适用于在 **无 Docker、无 CI/CD** 环境下，于 `Debian 12` 手动部署：

* **weimo-server**（Rust/Axum）→ `127.0.0.1:8000`
* **weimo-react (Next.js)** → `127.0.0.1:3000`
* **Nginx 反向代理 + HTTPS**

---

# 1. 整体拓扑与端口规划

```
Client Browser
 └─ https://192.168.0.4
        ├─ /api/*  → 127.0.0.1:8000   (weimo-server)
        └─ /       → 127.0.0.1:3000   (weimo-react)
```

端口策略：

| 端口          | 公开     | 服务             |
| ----------- | ------ | -------------- |
| 80 / 443    | ✔      | Nginx          |
| 3000 / 8000 | ✘（仅本机） | Next.js / Axum |

上表中 **3000 / 8000 为默认端口**；若本机已被其他进程占用，可按 [§4.3](#43-端口被占用时的调整) 成组修改，并保证 Nginx、`weimo-web`、（必要时）后端二进制与之一致。

这样设计的原因：

* API 与前端均不暴露公网，提高安全性
* 所有 Cookie（含 refresh_token）通过 HTTPS + Nginx 转发
* 本机端口不需额外防火墙配置

---

# 2. 安装必需依赖（Nginx + Rust + Node.js）

## 2.1 基础软件

```bash
sudo apt update
sudo apt install -y \
  nginx openssl curl git ca-certificates \
  build-essential pkg-config libssl-dev
```

## 2.2 安装 Rust（使用 rustup，避免 Debian 旧版）

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

## 2.3 安装 Node.js 22 + pnpm

```bash
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
sudo apt install -y nodejs

sudo corepack enable
sudo corepack prepare pnpm@10.32.1 --activate
```

验证版本：

```bash
rustc -V
cargo -V
node -v
pnpm -v
```

**生产建议：** 若后续用 systemd 跑 `weimo-web`，请尽量按上文使用 **corepack** 激活 pnpm，使可执行文件落在系统 PATH（如 `/usr/bin`）下；若改用用户目录安装（standalone 脚本、`npm install -g` 到用户前缀等），则必须在 unit 里显式配置 `PATH`（见 [§4.2](#42-weimo-webservicenextjs)）。

---

# 3. 构建 Weimo 后端与前端

假设项目位于：

```
~/workspace/weimo
```

## 3.1 构建后端（Rust/Axum）

```bash
cd ~/workspace/weimo
cargo build --release -p weimo-server
```

输出二进制：`./target/release/weimo-server`

## 3.2 构建前端（Next.js）

```bash
pnpm --dir weimo-react install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm --dir weimo-react build
```

> 使用 `127.0.0.1` 而非域名，是因为前端通过 Nginx 的 `/api` 反代访问后端。

---

# 4. 使用 systemd 管理 Weimo 服务

这样能保证：

* 自动启动
* 崩溃自动恢复
* 日志集中在 `journalctl`

定义基础变量：

```bash
WEIMO_USER="$(whoami)"
WEIMO_HOME="$HOME"
WEIMO_ROOT="$WEIMO_HOME/workspace/weimo"
WEIMO_STORAGE="$WEIMO_HOME/workspace/memos"
```

## 4.1 weimo-server.service（Axum）

```bash
cat <<EOF | sudo tee /etc/systemd/system/weimo-server.service
[Unit]
Description=Weimo API Server (Axum)
After=network.target

[Service]
Type=simple
User=${WEIMO_USER}
WorkingDirectory=${WEIMO_ROOT}
Environment=RUST_LOG=info
Environment=WEIMO_COOKIE_SECURE=true
ExecStart=${WEIMO_ROOT}/target/release/weimo-server --storage ${WEIMO_STORAGE}
Restart=always
RestartSec=3
LimitNOFILE=65535

[Install]
WantedBy=multi-user.target
EOF
```

## 4.2 weimo-web.service（Next.js）

`systemd` 的 `[Service]` 环境**不会**读取登录 shell 的 `~/.profile`，也不会展开你本机的 `$PATH`。若 pnpm 只装在用户目录下，`ExecStart` 里会出现 **找不到 pnpm**。做法：把 pnpm **所在目录**（`dirname "$(command -v pnpm)"`）放到 `PATH` 最前面。

**不要**在 unit 里写 `Environment=PATH=$PATH` 指望继承当前终端——写入文件时不会按你的交互会话展开。

在生成 unit 前，用**与 `User=` 相同的部署用户**执行：

```bash
PNPM_DIR="$(dirname "$(command -v pnpm)")"
```

然后写入服务（建议保留 `Environment=PATH=...`：用户目录安装时必需；corepack 下 `PNPM_DIR` 多为 `/usr/bin`，保留同样安全）：

```bash
cat <<EOF | sudo tee /etc/systemd/system/weimo-web.service
[Unit]
Description=Weimo Web (Next.js)
After=network.target weimo-server.service
Wants=weimo-server.service

[Service]
Type=simple
User=${WEIMO_USER}
WorkingDirectory=${WEIMO_ROOT}/weimo-react
Environment=PATH=${PNPM_DIR}:/usr/local/bin:/usr/bin:/bin
Environment=NODE_ENV=production
Environment=WEIMO_SERVER_URL=http://127.0.0.1:8000
Environment=NEXT_PUBLIC_API_BASE_URL=/api
ExecStart=/usr/bin/env pnpm start --hostname 127.0.0.1 --port 3000
Restart=always
RestartSec=3
LimitNOFILE=65535

[Install]
WantedBy=multi-user.target
EOF
```

## 4.3 端口被占用时的调整

先查看占用进程（无权限时加 `sudo`）：

```bash
sudo ss -ltnp | grep -E ':3000|:8000'
```

**方案 A：释放端口**  
结束占用该端口的其他服务或进程，仍使用默认 3000 / 8000。

**方案 B：改用其他端口**  
须多处保持一致，避免 Nginx、`WEIMO_SERVER_URL` 与真实监听不符。

| 组件 | 需修改处 |
| ---- | -------- |
| Next.js | `weimo-web.service` 的 `ExecStart` 中 `--port <前端端口>` |
| Nginx | `location /` 的 `proxy_pass http://127.0.0.1:<前端端口>` |
| API（仅当改后端端口） | `location /api/` 的 `proxy_pass` 目标端口；`weimo-web` 中 `WEIMO_SERVER_URL=http://127.0.0.1:<后端端口>`；**并**修改 `weimo-server` 源码中的监听端口（当前为写死的 `8000`）后执行 `cargo build --release`，再重启 `weimo-server` |

说明：

* **仅 3000 被占用**：改前端 `--port` 与 Nginx 的 `location /` 即可，`WEIMO_SERVER_URL` 仍指向本机 API（默认 `8000`）即可。
* **改 API 端口**：除 Nginx、`WEIMO_SERVER_URL`、重新构建前端（若构建期依赖该 URL）外，必须处理后端二进制——当前仓库中 `weimo-server` 在源码里绑定 `8000`，无单独命令行参数或环境变量覆盖。

修改后：

```bash
sudo systemctl daemon-reload
sudo systemctl restart weimo-server weimo-web
sudo nginx -t && sudo systemctl reload nginx
```

---

# 5. 生成自签名 HTTPS 证书（含 IP SAN）

SAN（SubjectAltName）必须包含 IP，否则浏览器不认可：

```bash
sudo mkdir -p /etc/nginx/ssl/weimo

sudo openssl req -x509 -nodes -newkey rsa:2048 -sha256 -days 825 \
  -keyout /etc/nginx/ssl/weimo/weimo-selfsigned.key \
  -out /etc/nginx/ssl/weimo/weimo-selfsigned.crt \
  -subj "/C=CN/ST=Shanghai/L=Shanghai/O=Weimo/OU=SelfSigned/CN=192.168.0.4" \
  -addext "subjectAltName = IP:192.168.0.4"
```

---

# 6. 配置 Nginx 反向代理 + HTTPS

```bash
cat <<'EOF' | sudo tee /etc/nginx/sites-available/weimo.conf
server {
    listen 80;
    server_name 192.168.0.4;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl http2;
    server_name 192.168.0.4;

    ssl_certificate     /etc/nginx/ssl/weimo/weimo-selfsigned.crt;
    ssl_certificate_key /etc/nginx/ssl/weimo/weimo-selfsigned.key;

    client_max_body_size 20m;

    # API → 8000
    location /api/ {
        proxy_pass http://127.0.0.1:8000/;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto https;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    }

    # 前端 → Next.js:3000
    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto https;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    }
}
EOF
```

启用站点：

```bash
sudo ln -sf /etc/nginx/sites-available/weimo.conf /etc/nginx/sites-enabled/weimo.conf
sudo rm -f /etc/nginx/sites-enabled/default
```

---

# 7. 启动所有服务

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now weimo-server weimo-web nginx
sudo nginx -t
sudo systemctl reload nginx
```

---

# 8. 部署验证

```bash
curl -k https://192.168.0.4/api/health
curl -kI https://192.168.0.4
sudo systemctl status weimo-server weimo-web nginx --no-pager
```

检查浏览器访问：

```
https://192.168.0.4
```

首次访问会出现自签名证书警告 → 属于预期行为。

---

# 9. 更新代码后的手工升级流程

```bash
cd ~/workspace/weimo
git pull

cargo build --release -p weimo-server

pnpm --dir weimo-react install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm --dir weimo-react build

sudo systemctl restart weimo-server weimo-web
```

---

# 10. 故障排查（v2 版）

## 10.1 502 Bad Gateway

一般来自：

* 后端未启动
* Nginx 转发失败

排查：

```bash
sudo systemctl status weimo-server weimo-web --no-pager
ss -ltnp | grep -E '3000|8000'
sudo journalctl -u nginx -n 200 --no-pager
```

## 10.2 刷新页面后登录状态丢失

检查：

1. 必须使用 **HTTPS**
2. 必须访问 **证书 SAN 中的 IP: 192.168.0.4**
3. Nginx 必须设置：

```
X-Forwarded-Proto https
```

4. Axum 必须配置：

```
WEIMO_COOKIE_SECURE=true
```

## 10.3 `weimo-web` 启动失败 / 找不到 `pnpm`

典型日志：`pnpm: command not found`，或 `exec` 相关失败。

处理：按 [§4.2](#42-weimo-webservicenextjs) 设置 `PNPM_DIR` 与 `Environment=PATH=${PNPM_DIR}:...`，`sudo systemctl daemon-reload` 后 `sudo systemctl restart weimo-web`。查看日志：

```bash
sudo journalctl -u weimo-web -n 50 --no-pager
```

## 10.4 端口被占用导致服务起不来

现象：`weimo-web` 或 `weimo-server` 反复重启，日志中出现 `Address already in use` 或监听失败。

处理：先按 [§4.3](#43-端口被占用时的调整) 用 `ss` 确认占用进程；再选择释放端口，或按该节表格成组修改端口与 Nginx / 环境变量 /（必要时）后端源码。

---

# 11. v2 新增的生产建议

## 11.1 建议最小权限运行

创建独立用户：

```bash
sudo useradd -m -s /bin/bash weimo
```

并用该用户运行 systemd。

## 11.2 打开 Nginx access/error 日志轮转

Debian 默认开启，无需额外配置。

## 11.3 启用 UFW（可选）

```bash
sudo apt install ufw
sudo ufw allow ssh
sudo ufw allow 80
sudo ufw allow 443
sudo ufw enable
```

---

# ✔ 结语

本 v2 版手册比 v1 更：

* 结构化
* 可执行
* 更少坑
* 适合长期维护或交接
