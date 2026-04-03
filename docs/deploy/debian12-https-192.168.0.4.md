# Weimo 手工部署指南 v2

**（Debian 12 + HTTPS 自签名 + 212.64.24.13）**

本指南适用于在 **无 Docker、无 CI/CD** 环境下，于 `Debian 12` 手动部署：

* **weimo-server**（Rust/Axum）→ `127.0.0.1:8000`
* **weimo-react (Next.js)** → `127.0.0.1:3000`
* **Nginx 反向代理 + HTTPS**

---

# 1. 整体拓扑与端口规划

```
Client Browser
 └─ https://212.64.24.13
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
  -subj "/C=CN/ST=Shanghai/L=Shanghai/O=Weimo/OU=SelfSigned/CN=212.64.24.13" \
  -addext "subjectAltName = IP:212.64.24.13"
```

---

# 6. 配置 Nginx 反向代理 + HTTPS

```bash
cat <<'EOF' | sudo tee /etc/nginx/sites-available/weimo.conf
server {
    listen 80;
    server_name 212.64.24.13;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl http2;
    server_name 212.64.24.13;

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
curl -k https://212.64.24.13/api/health
curl -kI https://212.64.24.13
sudo systemctl status weimo-server weimo-web nginx --no-pager
```

检查浏览器访问：

```
https://212.64.24.13
```

首次访问会出现自签名证书警告 → 属于预期行为。

---

# 9. 更换 SSL 证书

**（自签名 → 机构签发）** 适用于已在 [§5](#5-生成自签名-https-证书含-ip-san)–[§6](#6-配置-nginx-反向代理--https) 使用自签名证书、后续购买了 **机构签发** 证书（例如域名 `weimo.ink`）的场景。通用步骤也可参考 [腾讯云：Nginx 服务器 SSL 证书安装部署（Linux）](https://cloud.tencent.com/document/product/400/35244)。

**说明：** 机构证书通常只匹配 **域名**（证书 CN/SAN），不匹配裸 IP。换证后对外访问应使用 `https://你的域名`；若仍只用 `https://212.64.24.13` 访问，浏览器可能提示证书与主机名不符。

## 9.1 准备文件

自 CA / 云厂商下载的 **Nginx 证书包** 一般包含：

| 文件 | 用途 |
| ---- | ---- |
| `weimo.ink_bundle.crt` | 完整证书链 → `ssl_certificate` |
| `weimo.ink.key` | 私钥 → `ssl_certificate_key` |
| `weimo.ink.csr` | 申请时用，**安装时可忽略** |
| `weimo.ink_bundle.pem` | 常与 `.crt` 等价，**二选一即可** |

将 **`weimo.ink_bundle.crt`** 与 **`weimo.ink.key`** 上传到服务器（建议目录仍为 `/etc/nginx/ssl/weimo/`），并设置权限：

```bash
sudo chown root:root /etc/nginx/ssl/weimo/weimo.ink_bundle.crt /etc/nginx/ssl/weimo/weimo.ink.key
sudo chmod 644 /etc/nginx/ssl/weimo/weimo.ink_bundle.crt
sudo chmod 600 /etc/nginx/ssl/weimo/weimo.ink.key
```

## 9.2 修改 Nginx

编辑 `/etc/nginx/sites-available/weimo.conf`：

1. **`server_name`**：改为证书实际覆盖的主机名（例如 `weimo.ink`；若证书 SAN 含 `www.weimo.ink` 可写 `weimo.ink www.weimo.ink`）。**监听 80 与 443 的两个 `server` 块**中的 `server_name` 应保持一致，以便 `return 301 https://$host$request_uri` 按域名跳转。
2. **`ssl_certificate`**：改为机构包中 **bundle `.crt`** 的绝对路径（完整链，避免部分客户端缺中间证书）。
3. **`ssl_certificate_key`**：改为 **`.key`** 的绝对路径。

`location` 反代、`client_max_body_size` 等 **不必** 因换证而改。

可选加固（与云厂商文档一致）：在 `listen 443 ssl` 的 `server` 内增加 `ssl_protocols TLSv1.2 TLSv1.3;`、`ssl_ciphers ...` 等，详见上文腾讯云链接。

## 9.3 校验、重载与验证

```bash
sudo nginx -t && sudo systemctl reload nginx
```

在 **DNS 已指向本机** 的前提下，用域名测试（**不要使用 `-k`**）：

```bash
curl -fsS https://weimo.ink/api/health
```

## 9.4 删除自签名文件（确认无误后）

配置已不再引用自签名路径后，可删除磁盘上的旧文件：

```bash
sudo rm -f /etc/nginx/ssl/weimo/weimo-selfsigned.crt /etc/nginx/ssl/weimo/weimo-selfsigned.key
```

也可先 `mv` 备份、观察无误后再删。删除文件本身不会「卸载」证书；**关键是 Nginx 配置指向新文件并已 `reload`**。

---

# 10. 更新代码后的手工升级流程

```bash
cd ~/workspace/weimo
git pull

cargo build --release -p weimo-server

pnpm --dir weimo-react install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm --dir weimo-react build

sudo systemctl restart weimo-server weimo-web
```

---

# 11. 故障排查（v2 版）

## 11.1 502 Bad Gateway

一般来自：

* 后端未启动
* Nginx 转发失败

排查：

```bash
sudo systemctl status weimo-server weimo-web --no-pager
ss -ltnp | grep -E '3000|8000'
sudo journalctl -u nginx -n 200 --no-pager
```

## 11.2 刷新页面后登录状态丢失

检查：

1. 必须使用 **HTTPS**
2. 浏览器地址栏的主机名须与证书一致：**自签名**（[§5](#5-生成自签名-https-证书含-ip-san)）场景下为证书 SAN 中的 IP（本文示例 `212.64.24.13`）；**机构证书**（[§9](#9-更换-ssl-证书)）场景下为证书中的域名（如 `weimo.ink`）
3. Nginx 必须设置：

```
X-Forwarded-Proto https
```

4. Axum 必须配置：

```
WEIMO_COOKIE_SECURE=true
```

## 11.3 `weimo-web` 启动失败 / 找不到 `pnpm`

典型日志：`pnpm: command not found`，或 `exec` 相关失败。

处理：按 [§4.2](#42-weimo-webservicenextjs) 设置 `PNPM_DIR` 与 `Environment=PATH=${PNPM_DIR}:...`，`sudo systemctl daemon-reload` 后 `sudo systemctl restart weimo-web`。查看日志：

```bash
sudo journalctl -u weimo-web -n 50 --no-pager
```

## 11.4 端口被占用导致服务起不来

现象：`weimo-web` 或 `weimo-server` 反复重启，日志中出现 `Address already in use` 或监听失败。

处理：先按 [§4.3](#43-端口被占用时的调整) 用 `ss` 确认占用进程；再选择释放端口，或按该节表格成组修改端口与 Nginx / 环境变量 /（必要时）后端源码。

---

# 12. v2 新增的生产建议

## 12.1 建议最小权限运行

创建独立用户：

```bash
sudo useradd -m -s /bin/bash weimo
```

并用该用户运行 systemd。

## 12.2 打开 Nginx access/error 日志轮转

Debian 默认开启，无需额外配置。

## 12.3 启用 UFW（可选）

```bash
sudo apt install ufw
sudo ufw allow ssh
sudo ufw allow 80
sudo ufw allow 443
sudo ufw enable
```

---

# 13. 停止并卸载 weimo-server 与 weimo-web

以下操作仅针对 **systemd 中的 `weimo-server`、`weimo-web` 单元**（见 [§4](#4-使用-systemd-管理-weimo-服务)）。**不会**删除项目目录、构建产物、Nginx 站点或证书；若需一并撤掉反向代理，请自行禁用/删除 Nginx 配置并重载（见 [§6](#6-配置-nginx-反向代理--https)）。

## 13.1 仅临时停止（保留 unit、下次仍可 `enable`/`start`）

```bash
sudo systemctl stop weimo-server weimo-web
```

查看是否已停：

```bash
sudo systemctl status weimo-server weimo-web --no-pager
```

## 13.2 卸载 systemd 服务（取消开机自启并删除 unit 文件）

1. **停止并禁用**（避免仍被 `multi-user.target` 拉启）：

```bash
sudo systemctl stop weimo-server weimo-web
sudo systemctl disable weimo-server weimo-web
```

2. **删除 unit 文件**（与 [§4.1](#41-weimo-serverserviceaxum)、[§4.2](#42-weimo-webservicenextjs) 中写入的路径一致）：

```bash
sudo rm -f /etc/systemd/system/weimo-server.service \
         /etc/systemd/system/weimo-web.service
```

3. **重载 systemd 配置**（使单元从管理器中消失）：

```bash
sudo systemctl daemon-reload
sudo systemctl reset-failed weimo-server weimo-web 2>/dev/null || true
```

说明：

* `weimo-web` 的 unit 中曾配置 `Wants=weimo-server.service`；禁用并删除两者后，不再存在依赖关系问题。
* 若此前执行过 `systemctl enable`，`disable` 会移除指向 `multi-user.target` 的符号链接；删除 `.service` 文件后务必再执行 `daemon-reload`。
* 卸载服务后，**本机 3000 / 8000 端口不再有 Weimo 进程监听**；Nginx 若仍反代到这些端口，会出现 502，需按需调整或停用站点。

---

# 14. 手动启动 release 版 weimo-server 与 weimo-react（生产模式）

本节说明在 **shell 里直接运行** release 二进制与 Next.js **生产启动**（`next start` / `pnpm start`），**不是** `pnpm dev` / `next dev`。环境变量与监听地址与 [§4.1](#41-weimo-serverserviceaxum)、[§4.2](#42-weimo-webservicenextjs) 中 systemd 配置对齐，便于对照排查。

**前置条件：**

* 已按 [§3](#3-构建-weimo-后端与前端) 完成 `cargo build --release -p weimo-server` 与 `pnpm --dir weimo-react build`（缺后者则 `pnpm start` 会失败）。
* 若本机已通过 systemd 占用 8000 / 3000，请先 `sudo systemctl stop weimo-server weimo-web`（见 [§13.1](#131-仅临时停止保留-unit下次仍可-enablestart)），否则会 **端口冲突**。

以下变量与 [§4](#4-使用-systemd-管理-weimo-服务) 一致，可按实际路径修改：

```bash
export WEIMO_ROOT="$HOME/workspace/weimo"
export WEIMO_STORAGE="$HOME/workspace/memos"
```

## 14.1 启动 weimo-server（release 二进制）

在**第一个终端**（或先 `cd` 再后台运行）：

```bash
cd "$WEIMO_ROOT"
export RUST_LOG=info
export WEIMO_COOKIE_SECURE=true
./target/release/weimo-server --storage "$WEIMO_STORAGE"
```

默认监听 `127.0.0.1:8000`。另开终端可检查（Axum 直连为 `/health`；经 Nginx 时常为 `https://<主机>/api/health`，与 [§8](#8-部署验证) 一致）：

```bash
curl -sS http://127.0.0.1:8000/health
```

## 14.2 启动 weimo-react（生产 `pnpm start`，非 dev）

在**第二个终端**：

```bash
cd "$WEIMO_ROOT/weimo-react"
export NODE_ENV=production
export WEIMO_SERVER_URL=http://127.0.0.1:8000
export NEXT_PUBLIC_API_BASE_URL=/api
pnpm start --hostname 127.0.0.1 --port 3000
```

说明：

* **`pnpm start`** 对应 `package.json` 中的 `next start`，使用 `.next` 构建产物，属于生产模式；**不要**在此场景使用 `pnpm dev`。
* `WEIMO_SERVER_URL`、`NEXT_PUBLIC_API_BASE_URL` 与 systemd 版一致：浏览器经 Nginx 走 `/api`，服务端渲染或 BFF 请求仍直连本机 8000。

本机验证（未走 HTTPS 也可测通）：

```bash
curl -sS -o /dev/null -w "%{http_code}\n" http://127.0.0.1:3000/
```

对外访问仍依赖 [§6](#6-配置-nginx-反向代理--https) 的 Nginx 与证书；仅手动起进程时，需自行保证 Nginx 已 `reload` 且反代到上述端口。

## 14.3 结束进程

在前台运行的终端按 `Ctrl+C` 即可停止对应进程；若曾用 `nohup`、`*&` 等方式放到后台，用 `ss -ltnp | grep -E ':3000|:8000'` 查 PID 后 `kill`。

---

# ✔ 结语

本 v2 版手册比 v1 更：

* 结构化
* 可执行
* 更少坑
* 适合长期维护或交接
