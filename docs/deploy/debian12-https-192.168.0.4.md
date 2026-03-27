# Weimo 手工部署指南（Debian 12 + HTTPS + 192.168.0.4）

本指南用于在 `Debian 12` 服务器 `192.168.0.4` 上手工部署：

- `weimo-server`（Rust / Axum，监听 `127.0.0.1:8000`）
- `weimo-react`（作为 `weimo-web`，Next.js，监听 `127.0.0.1:3000`）
- `Nginx`（对外暴露 `80/443`，并启用 HTTPS 自签名证书）

不使用 Docker，不包含 CI/CD 自动化。

## 1. 目标拓扑与端口

```text
Client Browser
    -> https://192.168.0.4:443 (Nginx)
        -> /          -> 127.0.0.1:3000 (weimo-react / Next.js)
        -> /api/*     -> 127.0.0.1:8000 (weimo-server)
```

端口策略：

- 对外开放：`80`、`443`
- 仅本机监听：`3000`、`8000`

## 2. 安装 Debian 12 依赖

先安装基础包、Nginx、OpenSSL 和 Rust 构建依赖：

```bash
sudo apt update
sudo apt install -y \
  nginx openssl curl git ca-certificates \
  build-essential pkg-config libssl-dev
```

安装 Rust（推荐 `rustup`，避免 Debian 仓库版本过旧）：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustc -V
cargo -V
```

安装 Node.js 22 + corepack/pnpm：

```bash
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
sudo apt install -y nodejs
sudo corepack enable
sudo corepack prepare pnpm@10.32.1 --activate
node -v
pnpm -v
```

## 3. 在 `~/workspace/weimo` 构建项目

```bash
cd ~/workspace/weimo

# 后端 release 构建
cargo build --release -p weimo-server

# 前端安装依赖并构建
pnpm --dir weimo-react install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm --dir weimo-react build
```

## 4. 配置 systemd 服务

先准备变量（避免手工替换用户名/目录）：

```bash
WEIMO_USER="$(whoami)"
WEIMO_HOME="$HOME"
WEIMO_ROOT="$WEIMO_HOME/workspace/weimo"
WEIMO_STORAGE="$WEIMO_HOME/workspace/memos"
```

### 4.1 `/etc/systemd/system/weimo-server.service`

```bash
cat <<EOF | sudo tee /etc/systemd/system/weimo-server.service
[Unit]
Description=Weimo API Server
After=network.target

[Service]
Type=simple
User=${WEIMO_USER}
Group=${WEIMO_USER}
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

### 4.2 `/etc/systemd/system/weimo-web.service`

```bash
cat <<EOF | sudo tee /etc/systemd/system/weimo-web.service
[Unit]
Description=Weimo Web (Next.js)
After=network.target weimo-server.service
Wants=weimo-server.service

[Service]
Type=simple
User=${WEIMO_USER}
Group=${WEIMO_USER}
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

## 5. 生成自签名 HTTPS 证书（含 IP SAN）

```bash
sudo mkdir -p /etc/nginx/ssl/weimo

sudo openssl req -x509 -nodes -newkey rsa:2048 -sha256 -days 825 \
  -keyout /etc/nginx/ssl/weimo/weimo-selfsigned.key \
  -out /etc/nginx/ssl/weimo/weimo-selfsigned.crt \
  -subj "/C=CN/ST=Shanghai/L=Shanghai/O=Weimo/OU=SelfSigned/CN=192.168.0.4" \
  -addext "subjectAltName = IP:192.168.0.4"

sudo chmod 600 /etc/nginx/ssl/weimo/weimo-selfsigned.key
sudo chmod 644 /etc/nginx/ssl/weimo/weimo-selfsigned.crt
```

## 6. 配置 Nginx（80 跳转 443，HTTPS 反代前后端）

写入站点配置：

```bash
cat <<'EOF' | sudo tee /etc/nginx/sites-available/weimo.conf
server {
    listen 80;
    listen [::]:80;
    server_name 192.168.0.4;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl http2;
    listen [::]:443 ssl http2;
    server_name 192.168.0.4;

    ssl_certificate /etc/nginx/ssl/weimo/weimo-selfsigned.crt;
    ssl_certificate_key /etc/nginx/ssl/weimo/weimo-selfsigned.key;
    ssl_session_timeout 1d;
    ssl_session_cache shared:weimoSSL:10m;
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_prefer_server_ciphers off;

    client_max_body_size 20m;

    location /api/ {
        proxy_pass http://127.0.0.1:8000/;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto https;
        proxy_set_header X-Forwarded-Host $host;
    }

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto https;
        proxy_set_header X-Forwarded-Host $host;
        proxy_cache_bypass $http_upgrade;
    }
}
EOF
```

启用站点并禁用默认站点：

```bash
sudo ln -sf /etc/nginx/sites-available/weimo.conf /etc/nginx/sites-enabled/weimo.conf
sudo rm -f /etc/nginx/sites-enabled/default
```

## 7. 启动服务与加载配置

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now weimo-server weimo-web nginx
sudo nginx -t
sudo systemctl reload nginx
```

## 8. 验证部署

```bash
curl -k https://192.168.0.4/api/health
curl -kI https://192.168.0.4
sudo systemctl status weimo-server weimo-web nginx --no-pager
```

预期结果：

- `curl -k https://192.168.0.4/api/health` 返回 `OK`
- 三个服务都是 `active (running)`
- 浏览器访问 `https://192.168.0.4` 可打开页面（首次会提示证书不受信任）

## 9. 更新流程（手工）

每次代码更新后：

```bash
cd ~/workspace/weimo
git pull

cargo build --release -p weimo-server
pnpm --dir weimo-react install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm --dir weimo-react build

sudo systemctl restart weimo-server weimo-web
sudo systemctl status weimo-server weimo-web nginx --no-pager
```

## 10. 常见故障排查

### 10.1 浏览器提示证书不受信任

- 现象：访问 `https://192.168.0.4` 出现“不安全连接”警告。
- 原因：当前使用自签名证书。
- 处理：在客户端手动信任 `/etc/nginx/ssl/weimo/weimo-selfsigned.crt`，或后续切换为受信任 CA 证书。

### 10.2 出现 `502 Bad Gateway`

先看服务状态与端口：

```bash
sudo systemctl status weimo-server weimo-web --no-pager
ss -ltnp | rg ':(3000|8000|443|80)\b'
```

再看日志：

```bash
sudo journalctl -u weimo-server -n 200 --no-pager
sudo journalctl -u weimo-web -n 200 --no-pager
sudo journalctl -u nginx -n 200 --no-pager
```

### 10.3 登录后刷新失败（`refresh_token` 不生效）

检查以下项：

1. `weimo-server.service` 已配置 `WEIMO_COOKIE_SECURE=true`。
2. 实际访问的是 `https://192.168.0.4`（不是 `http://`）。
3. 浏览器已接受当前自签名证书（证书异常时 Secure Cookie 可能被拦截）。
4. `curl -k https://192.168.0.4/api/health` 正常，说明 `/api` 反代通路无误。
