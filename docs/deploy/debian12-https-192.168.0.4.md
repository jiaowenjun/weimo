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
