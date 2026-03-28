#!/usr/bin/env bash
# Weimo Debian 12 自动部署 — 依赖同目录下 weimo-deploy-check.env（由 weimo-predeploy-check.sh 生成）。
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENV_FILE="${SCRIPT_DIR}/weimo-deploy-check.env"
PNPM_PREPARE_VERSION="10.32.1"

log_step() { printf '\n>>> %s\n' "$*"; }
log_ok() { printf '    [OK] %s\n' "$*"; }
log_warn() { printf '    [WARN] %s\n' "$*"; }
die() { printf '    [ERR] %s\n' "$*" >&2; exit 1; }

FORCE=0
for a in "$@"; do
  [[ "$a" == "--force" ]] && FORCE=1
done

[[ -f "$ENV_FILE" ]] || die "缺少 ${ENV_FILE}，请先运行 weimo-predeploy-check.sh"

# shellcheck source=/dev/null
set -a
source "$ENV_FILE"
set +a

[[ "${CHECK_STATUS:-fail}" != "fail" ]] || die "CHECK_STATUS=fail，请先解决 weimo-predeploy-check 报告的问题。"
[[ "${WEIMO_ROOT_OK:-0}" == "1" ]] || die "WEIMO_ROOT 无效（WEIMO_ROOT_OK!=1）。"
[[ "${API_PORT_OK:-0}" == "1" ]] || die "API 端口不可用（weimo-server 固定使用 ${API_PORT:-8000}）。"
[[ "${WEB_PORT_OK:-0}" == "1" ]] || die "WEB 端口不可用，无可用 Next.js 端口。"

if [[ "${NGINX_PORTS_OK:-0}" != "1" ]] && [[ "$FORCE" -eq 0 ]]; then
  die "NGINX 相关端口检查未通过（NGINX_PORTS_OK=0${NGINX_PORT_NOTE:+:${NGINX_PORT_NOTE}}）。确认 80/443 无冲突或使用 --force 强制继续（风险自负）。"
fi

if [[ "${CHECK_STATUS:-}" == "warn" ]]; then
  log_warn "CHECK_STATUS=warn，继续部署（请确认已了解自检警告）。"
fi

command -v sudo >/dev/null 2>&1 || die "需要 sudo。"
command -v apt-get >/dev/null 2>&1 || die "需要 apt-get（目标系统应为 Debian/Ubuntu）。"

log_step "使用自检参数"
log_ok "WEIMO_ROOT=${WEIMO_ROOT}"
log_ok "WEIMO_USER=${WEIMO_USER} WEIMO_STORAGE=${WEIMO_STORAGE}"
log_ok "WEIMO_PUBLIC_IP=${WEIMO_PUBLIC_IP} API_PORT=${API_PORT} WEB_PORT=${WEB_PORT}"

log_step "确保数据存储目录存在"
mkdir -p "${WEIMO_STORAGE}"
log_ok "${WEIMO_STORAGE}"

if [[ -n "${MISSING_APT:-}" ]]; then
  log_step "安装缺失的 APT 包: ${MISSING_APT}"
  sudo apt-get update
  # shellcheck disable=SC2086
  sudo apt-get install -y ${MISSING_APT}
  log_ok "APT 安装完成"
else
  log_step "APT 依赖无缺失记录，跳过 apt install（若首次部署请确认已按手册安装 nginx 等）"
fi

if [[ "${NEED_RUSTUP:-0}" == "1" ]]; then
  log_step "安装 Rust（rustup，默认 -y）"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  log_ok "rustup 安装脚本已执行"
fi

if [[ -f "${HOME}/.cargo/env" ]]; then
  # shellcheck source=/dev/null
  source "${HOME}/.cargo/env"
fi
command -v cargo >/dev/null 2>&1 || die "cargo 不可用。若刚安装 rustup，请重新登录 shell 后重试。"

if [[ "${NEED_NODE_SETUP:-0}" == "1" ]]; then
  log_step "安装 Node.js 22.x（NodeSource + apt）"
  curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
  sudo apt-get install -y nodejs
  log_ok "Node.js 已安装"
fi
command -v node >/dev/null 2>&1 || die "node 不可用。"

if [[ "${NEED_PNPM_COREPACK:-0}" == "1" ]]; then
  log_step "启用 corepack 并激活 pnpm ${PNPM_PREPARE_VERSION}"
  sudo corepack enable
  sudo corepack prepare "pnpm@${PNPM_PREPARE_VERSION}" --activate
  log_ok "pnpm 已激活"
fi
command -v pnpm >/dev/null 2>&1 || die "pnpm 不可用。"

PNPM_DIR="$(dirname "$(command -v pnpm)")"
log_ok "PNPM_DIR=${PNPM_DIR}"

log_step "编译 weimo-server（cargo build --release -p weimo-server）"
cd "${WEIMO_ROOT}"
cargo build --release -p weimo-server
log_ok "后端构建完成: ${WEIMO_ROOT}/target/release/weimo-server"

log_step "安装并构建 weimo-react（pnpm install --frozen-lockfile + build）"
pnpm --dir "${WEIMO_ROOT}/weimo-react" install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:${API_PORT}" pnpm --dir "${WEIMO_ROOT}/weimo-react" build
log_ok "前端构建完成"

log_step "写入 systemd 单元 weimo-server.service"
sudo tee /etc/systemd/system/weimo-server.service >/dev/null <<EOF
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
log_ok "/etc/systemd/system/weimo-server.service"

log_step "写入 systemd 单元 weimo-web.service（Next.js 端口 ${WEB_PORT}）"
sudo tee /etc/systemd/system/weimo-web.service >/dev/null <<EOF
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
Environment=WEIMO_SERVER_URL=http://127.0.0.1:${API_PORT}
Environment=NEXT_PUBLIC_API_BASE_URL=/api
ExecStart=/usr/bin/env pnpm start --hostname 127.0.0.1 --port ${WEB_PORT}
Restart=always
RestartSec=3
LimitNOFILE=65535

[Install]
WantedBy=multi-user.target
EOF
log_ok "/etc/systemd/system/weimo-web.service"

log_step "生成自签名证书（CN/SAN: ${WEIMO_PUBLIC_IP}）"
sudo mkdir -p /etc/nginx/ssl/weimo
sudo openssl req -x509 -nodes -newkey rsa:2048 -sha256 -days 825 \
  -keyout /etc/nginx/ssl/weimo/weimo-selfsigned.key \
  -out /etc/nginx/ssl/weimo/weimo-selfsigned.crt \
  -subj "/C=CN/ST=Shanghai/L=Shanghai/O=Weimo/OU=SelfSigned/CN=${WEIMO_PUBLIC_IP}" \
  -addext "subjectAltName = IP:${WEIMO_PUBLIC_IP}"
log_ok "/etc/nginx/ssl/weimo/weimo-selfsigned.{crt,key}"

log_step "写入 Nginx 站点 weimo.conf（反代 API:${API_PORT} 前端:${WEB_PORT}）"
sudo tee /etc/nginx/sites-available/weimo.conf >/dev/null <<NGX_EOF
server {
    listen 80;
    server_name ${WEIMO_PUBLIC_IP};
    return 301 https://\$host\$request_uri;
}

server {
    listen 443 ssl http2;
    server_name ${WEIMO_PUBLIC_IP};

    ssl_certificate     /etc/nginx/ssl/weimo/weimo-selfsigned.crt;
    ssl_certificate_key /etc/nginx/ssl/weimo/weimo-selfsigned.key;

    client_max_body_size 20m;

    location /api/ {
        proxy_pass http://127.0.0.1:${API_PORT}/;
        proxy_http_version 1.1;
        proxy_set_header Host \$host;
        proxy_set_header X-Forwarded-Proto https;
        proxy_set_header X-Real-IP \$remote_addr;
        proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    }

    location / {
        proxy_pass http://127.0.0.1:${WEB_PORT};
        proxy_http_version 1.1;
        proxy_set_header Upgrade \$http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host \$host;
        proxy_set_header X-Forwarded-Proto https;
        proxy_set_header X-Real-IP \$remote_addr;
        proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    }
}
NGX_EOF

sudo ln -sf /etc/nginx/sites-available/weimo.conf /etc/nginx/sites-enabled/weimo.conf
sudo rm -f /etc/nginx/sites-enabled/default
log_ok "sites-enabled/weimo.conf 已链接，default 已移除"

log_step "systemctl daemon-reload 并 enable --now weimo-server weimo-web nginx"
sudo systemctl daemon-reload
sudo systemctl enable --now weimo-server weimo-web nginx
log_ok "服务已启动"

log_step "nginx -t 并重载 nginx"
sudo nginx -t
sudo systemctl reload nginx
log_ok "Nginx 配置有效且已 reload"

log_step "部署后的验证命令（手册 §8）"
printf '    curl -k https://%s/api/health\n' "${WEIMO_PUBLIC_IP}"
printf '    curl -kI https://%s\n' "${WEIMO_PUBLIC_IP}"
printf '    sudo systemctl status weimo-server weimo-web nginx --no-pager\n'

if command -v curl >/dev/null 2>&1; then
  log_step "尝试 curl（忽略证书）访问 /api/health"
  if out=$(curl -sfk --connect-timeout 8 "https://${WEIMO_PUBLIC_IP}/api/health" 2>/dev/null); then
    log_ok "响应: ${out:0:200}"
  else
    log_warn "暂未收到成功响应（服务可能仍在启动，或本机无法访问 ${WEIMO_PUBLIC_IP}）"
  fi
fi

printf '\n全部步骤执行完毕。\n'
