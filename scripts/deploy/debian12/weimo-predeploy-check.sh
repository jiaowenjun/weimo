#!/usr/bin/env bash
# Weimo Debian 12 部署前自检 — 生成 weimo-deploy-check.env 供 weimo-deploy.sh 使用。
set -euo pipefail

SCRIPT_VERSION="1"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENV_FILE="${SCRIPT_DIR}/weimo-deploy-check.env"
LOG_FILE="${SCRIPT_DIR}/weimo-deploy-check.log"

WEB_PORT_MIN=3000
WEB_PORT_MAX=3010
API_PORT=8000

REQUIRED_APT_PKGS=(
  nginx openssl curl git ca-certificates
  build-essential pkg-config libssl-dev
)

log() { printf '%s\n' "$*"; }
log_detail() { printf '%s\n' "$*" >>"$LOG_FILE"; }
log_err() { printf '%s\n' "$*" >&2; }

# 第四列为 Local Address:Port（跳过表头 State ...）
_is_port_listening() {
  local port="$1"
  local line f4
  while IFS= read -r line; do
    [[ "$line" == State* ]] && continue
    f4="$(awk '{print $4}' <<<"$line")"
    [[ -z "$f4" ]] && continue
    [[ "$f4" =~ :${port}$ ]] && return 0
  done < <(ss -ltn 2>/dev/null || true)
  return 1
}

_port_listen_lines() {
  ss -ltn 2>/dev/null | grep -E ":${1}([[:space:]]|$)" || true
}

# 未监听 → 0；nginx 占用 → 0；非 nginx → 1；有监听但无法解析进程 → 2
_check_standard_http_port() {
  local port="$1"
  local matches
  _is_port_listening "$port" || return 0
  matches=$(ss -ltnp 2>/dev/null | grep -E ":${port}\\s|:${port}$" || true)
  if [[ -z "$matches" ]]; then
    return 2
  fi
  if grep -qi nginx <<<"$matches"; then
    return 0
  fi
  return 1
}

_resolve_weimo_root() {
  if [[ -n "${WEIMO_ROOT:-}" ]]; then
    if [[ -d "${WEIMO_ROOT}/weimo-server" && -d "${WEIMO_ROOT}/weimo-react" ]]; then
      printf '%s' "$WEIMO_ROOT"
      return 0
    fi
    log_err "错误: WEIMO_ROOT 已设置但缺少 weimo-server 或 weimo-react: ${WEIMO_ROOT}"
    return 1
  fi
  local candidate
  candidate="$(cd "${SCRIPT_DIR}/../../.." && pwd)"
  if [[ -d "${candidate}/weimo-server" && -d "${candidate}/weimo-react" ]]; then
    printf '%s' "$candidate"
    return 0
  fi
  log_err "错误: 无法推断仓库根。请设置环境变量 WEIMO_ROOT 指向含 weimo-server 与 weimo-react 的目录。"
  return 1
}

# --- 主流程 ---

: >"$LOG_FILE"
log "Weimo 部署前自检 (v${SCRIPT_VERSION})"
log "详细日志: ${LOG_FILE}"
log_detail "=== Weimo predeploy check ${SCRIPT_VERSION} $(date -Iseconds) ==="

# OS
OS_ID=""
OS_VERSION_ID=""
if [[ -f /etc/os-release ]]; then
  # shellcheck source=/dev/null
  source /etc/os-release
  OS_ID="${ID:-}"
  OS_VERSION_ID="${VERSION_ID:-}"
  log_detail "OS: ${OS_ID} ${OS_VERSION_ID}"
fi
DEBIAN12_OK=1
if [[ "${OS_ID}" != "debian" ]] || [[ "${OS_VERSION_ID}" != "12" ]]; then
  DEBIAN12_OK=0
  log "警告: 非 Debian 12（当前 ${OS_ID:-?} ${OS_VERSION_ID:-?}），脚本仍会继续自检。"
  log_detail "WARN: expected debian 12"
fi

# WEIMO_ROOT
WEIMO_ROOT_OK=0
RESOLVED_ROOT=""
if RESOLVED_ROOT="$(_resolve_weimo_root)"; then
  WEIMO_ROOT_OK=1
  WEIMO_ROOT="$RESOLVED_ROOT"
else
  WEIMO_ROOT="${WEIMO_ROOT:-}"
fi
log_detail "WEIMO_ROOT=${WEIMO_ROOT} OK=${WEIMO_ROOT_OK}"

WEIMO_USER="$(whoami)"
WEIMO_STORAGE="${WEIMO_STORAGE:-${HOME}/workspace/memos}"
WEIMO_PUBLIC_IP="${WEIMO_PUBLIC_IP:-192.168.0.4}"

# 端口
API_PORT_OK=1
if _is_port_listening "$API_PORT"; then
  API_PORT_OK=0
  log "阻塞: TCP ${API_PORT} 已被占用（weimo-server 固定监听该端口，需释放或改源码重编译）。"
  log_detail "PORT ${API_PORT} in use:"
  _port_listen_lines "$API_PORT" | while read -r x; do log_detail "  $x"; done
fi

WEB_PORT=""
WEB_PORT_OK=0
for ((p = WEB_PORT_MIN; p <= WEB_PORT_MAX; p++)); do
  if ! _is_port_listening "$p"; then
    WEB_PORT="$p"
    WEB_PORT_OK=1
    break
  fi
done
if [[ "$WEB_PORT_OK" -eq 0 ]]; then
  log "阻塞: ${WEB_PORT_MIN}-${WEB_PORT_MAX} 均无空闲 TCP 端口供 Next.js 使用。"
fi
log_detail "WEB_PORT=${WEB_PORT} WEB_PORT_OK=${WEB_PORT_OK}"

NGINX_PORTS_OK=1
NGINX_PORT_NOTE=""
for hp in 80 443; do
  if ! _is_port_listening "$hp"; then
    log_detail "port ${hp}: not listening (ok for new nginx)"
    continue
  fi
  rc=0
  _check_standard_http_port "$hp" || rc=$?
  if [[ "$rc" -eq 1 ]]; then
    NGINX_PORTS_OK=0
    NGINX_PORT_NOTE+=" ${hp}"
    log "警告: ${hp} 已被占用且进程疑似非 nginx，自动部署可能冲突。"
    _port_listen_lines "$hp" | while read -r x; do log_detail "  $x"; done
  elif [[ "$rc" -eq 2 ]]; then
    log "提示: ${hp} 已监听但无法解析进程（可重试 sudo 执行 ss -ltnp）；部署脚本将默认拒绝继续。"
    NGINX_PORTS_OK=0
    NGINX_PORT_NOTE+=" ${hp}(unknown)"
    log_detail "port ${hp}: listener present, process unknown"
  else
    log_detail "port ${hp}: nginx or free ok"
  fi
done

# APT（仅 Debian/apt 环境检测；无 dpkg-query 则跳过）
MISSING_APT=""
if command -v dpkg-query >/dev/null 2>&1; then
  for pkg in "${REQUIRED_APT_PKGS[@]}"; do
    if ! dpkg-query -W -f='${Status}' "$pkg" 2>/dev/null | grep -q "ok installed"; then
      MISSING_APT+="${MISSING_APT:+ }${pkg}"
    fi
  done
else
  log "提示: 未找到 dpkg-query，已跳过 APT 包检测（目标机应为 Debian/Ubuntu）。"
  log_detail "dpkg-query missing, skip APT scan"
fi
log_detail "MISSING_APT=${MISSING_APT}"

# Rust
RUST_OK=0
NEED_RUSTUP=0
if command -v rustc >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then
  RUST_OK=1
  log_detail "rustc: $(rustc -V 2>/dev/null || true)"
else
  NEED_RUSTUP=1
  log_detail "Rust: missing rustc/cargo -> NEED_RUSTUP=1"
fi

# Node
NODE_OK=0
NEED_NODE_SETUP=0
NODE_VERSION_LINE=""
if command -v node >/dev/null 2>&1; then
  NODE_VERSION_LINE="$(node -v 2>/dev/null || true)"
  log_detail "node: ${NODE_VERSION_LINE}"
  major="${NODE_VERSION_LINE#v}"
  major="${major%%.*}"
  if [[ "$major" =~ ^[0-9]+$ ]] && [[ "$major" -ge 22 ]]; then
    NODE_OK=1
  else
    NEED_NODE_SETUP=1
  fi
else
  NEED_NODE_SETUP=1
fi

# pnpm
PNPM_OK=0
NEED_PNPM_COREPACK=0
if command -v pnpm >/dev/null 2>&1; then
  PNPM_OK=1
  log_detail "pnpm: $(pnpm -v 2>/dev/null || true)"
else
  NEED_PNPM_COREPACK=1
fi

# CHECK_STATUS
CHECK_STATUS="ok"
if [[ "$WEIMO_ROOT_OK" -eq 0 ]] || [[ "$API_PORT_OK" -eq 0 ]] || [[ "$WEB_PORT_OK" -eq 0 ]]; then
  CHECK_STATUS="fail"
elif [[ "$NGINX_PORTS_OK" -eq 0 ]] || [[ "$DEBIAN12_OK" -eq 0 ]]; then
  CHECK_STATUS="warn"
fi

# 写入 .env（供 bash source；路径等用 %q 避免空格/特殊字符）
{
  echo "# weimo-deploy-check generated $(date -Iseconds) script_version=${SCRIPT_VERSION}"
  echo "CHECK_STATUS=${CHECK_STATUS}"
  echo "SCRIPT_VERSION=${SCRIPT_VERSION}"
  echo "OS_ID=${OS_ID}"
  echo "OS_VERSION_ID=${OS_VERSION_ID}"
  echo "DEBIAN12_OK=${DEBIAN12_OK}"
  echo "WEIMO_ROOT_OK=${WEIMO_ROOT_OK}"
  printf 'WEIMO_ROOT=%q\n' "$WEIMO_ROOT"
  echo "WEIMO_USER=${WEIMO_USER}"
  printf 'WEIMO_STORAGE=%q\n' "$WEIMO_STORAGE"
  echo "WEIMO_PUBLIC_IP=${WEIMO_PUBLIC_IP}"
  echo "API_PORT=${API_PORT}"
  echo "API_PORT_OK=${API_PORT_OK}"
  echo "WEB_PORT=${WEB_PORT}"
  echo "WEB_PORT_OK=${WEB_PORT_OK}"
  echo "NGINX_PORTS_OK=${NGINX_PORTS_OK}"
  printf 'NGINX_PORT_NOTE=%q\n' "$NGINX_PORT_NOTE"
  printf 'MISSING_APT=%q\n' "$MISSING_APT"
  echo "RUST_OK=${RUST_OK}"
  echo "NEED_RUSTUP=${NEED_RUSTUP}"
  echo "NODE_OK=${NODE_OK}"
  echo "NEED_NODE_SETUP=${NEED_NODE_SETUP}"
  printf 'NODE_VERSION_LINE=%q\n' "$NODE_VERSION_LINE"
  echo "PNPM_OK=${PNPM_OK}"
  echo "NEED_PNPM_COREPACK=${NEED_PNPM_COREPACK}"
} >"$ENV_FILE"

log ""
log "自检摘要:"
log "  CHECK_STATUS=${CHECK_STATUS}"
log "  WEIMO_ROOT=${WEIMO_ROOT} (ok=${WEIMO_ROOT_OK})"
log "  API_PORT=${API_PORT} (ok=${API_PORT_OK})  WEB_PORT=${WEB_PORT} (ok=${WEB_PORT_OK})"
log "  NGINX_PORTS_OK=${NGINX_PORTS_OK}${NGINX_PORT_NOTE:+ (note:${NGINX_PORT_NOTE})}"
log "  未安装 APT 包: ${MISSING_APT:-无}"
log "  Rust OK=${RUST_OK} NEED_RUSTUP=${NEED_RUSTUP}"
log "  Node OK=${NODE_OK} NEED_NODE_SETUP=${NEED_NODE_SETUP}"
log "  pnpm OK=${PNPM_OK} NEED_PNPM_COREPACK=${NEED_PNPM_COREPACK}"
log ""
log "已写入: ${ENV_FILE}"
log "下一步: ${SCRIPT_DIR}/weimo-deploy.sh"
exit 0
