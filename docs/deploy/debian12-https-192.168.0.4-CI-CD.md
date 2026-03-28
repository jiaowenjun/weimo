# Weimo 自动部署指南（192.168.0.4）

**（Debian 12 + HTTPS 自签名 — 与手工指南配套）**

本指南在 **已完成** [手工部署 v2](debian12-https-192.168.0.4.md)（该文档 §1–§8，可选 §11 加固）的前提下，将 [手工升级流程 §9](debian12-https-192.168.0.4.md#9-更新代码后的手工升级流程) 固化为可重复执行的脚本，并说明常见触发方式（定时任务、自托管执行器、外网 CI 经 SSH）。

**不替代** 手工文档：首次安装依赖、`systemd` 单元、`Nginx`、证书与端口规划仍以 [debian12-https-192.168.0.4.md](debian12-https-192.168.0.4.md) 为准。拓扑与端口与手工版一致：`https://192.168.0.4` → Nginx → `127.0.0.1:8000`（API）/ `127.0.0.1:3000`（前端）。

当前仓库常见远程为 **Gitee**；流水线产品（个人版/企业版）能力不同，下文以 **可在目标机或能访问内网的 Runner 上执行的 shell** 为实质步骤，避免绑定单一商业 CI 细节。

---

## 1. 自动化前提检查清单

在运行自动部署前，确认：

- [ ] `weimo-server`、`weimo-web`、`nginx` 已按手工文档安装并至少成功启动过一次。
- [ ] `WEIMO_ROOT`、`WEIMO_USER`、`WEIMO_STORAGE` 与手工文档 [§4](debian12-https-192.168.0.4.md#4-使用-systemd-管理-weimo-服务) 一致（默认示例：`WEIMO_ROOT=~/workspace/weimo`，存储目录与 `weimo-server.service` 中 `--storage` 一致）。
- [ ] 运行脚本的用户对仓库有 **`git fetch` / `git pull` 权限**（SSH 部署密钥或 HTTPS + 凭据；私库勿把 token 写进可被全局读取的日志）。
- [ ] 本机已具备 **Rust / Node / pnpm** 与手工文档 [§2–§3](debian12-https-192.168.0.4.md#2-安装必需依赖nginx--rust--nodejs) 一致；`pnpm` 在 **非交互** 环境下可用（与手工 [§4.2](debian12-https-192.168.0.4.md#42-weimo-webservicenextjs) 同理：cron/Runner 的 `PATH` 可能不含用户目录下的 pnpm）。
- [ ] 若脚本内使用 `sudo systemctl restart ...`，已决定采用 **交互式 sudo**、**NOPASSWD 有限授权**（见下文 §5）或 **以 root 跑脚本**（不推荐，除非隔离环境）。

---

## 2. 核心脚本：`deploy-weimo.sh`（与手工 §9 等价）

将下列内容保存为可执行文件（例如 `~/bin/deploy-weimo.sh`），并按实际用户与路径修改顶部变量。

**行为概要：**

- `set -euo pipefail`，任一步失败即非零退出。
- 默认在 `WEIMO_ROOT` 下执行 `git fetch` 后 **`git pull --ff-only origin <GIT_REF>`**（避免非快进合并静默改历史；若需固定提交可改为 `git checkout <sha>` 并文档化）。
- 若工作区有未提交修改，`git pull --ff-only` 会失败，防止覆盖本地改动（部署前应提交或 stash，或改用你认可的策略）。
- 构建命令与手工 §9 一致；最后重启 `weimo-server` 与 `weimo-web`。
- 可选：对 `https://192.168.0.4/api/health` 做一次 `curl -k` 探测（需本机已监听 443 且 Nginx 已反代）。

```bash
#!/usr/bin/env bash
set -euo pipefail

# --- 按环境修改 ---
WEIMO_ROOT="${WEIMO_ROOT:-$HOME/workspace/weimo}"
GIT_REF="${GIT_REF:-main}"
RUN_HEALTH_CHECK="${RUN_HEALTH_CHECK:-1}"

cd "$WEIMO_ROOT"

git fetch origin "$GIT_REF"
git pull --ff-only "origin" "$GIT_REF"

cargo build --release -p weimo-server

pnpm --dir weimo-react install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm --dir weimo-react build

sudo systemctl restart weimo-server weimo-web

if [[ "$RUN_HEALTH_CHECK" == "1" ]]; then
  curl -kfsS "https://192.168.0.4/api/health" >/dev/null
  echo "deploy-weimo: health check OK"
fi

echo "deploy-weimo: done"
```

赋权并试跑：

```bash
chmod +x ~/bin/deploy-weimo.sh
~/bin/deploy-weimo.sh
```

**说明：**

- 若 `cargo` / `pnpm` 仅在登录 shell 的 `PATH` 中，在 cron 或 systemd service 里调用脚本时，请在调用方环境中 **显式 `source ~/.cargo/env`** 并设置与手工 §4.2 一致的 **`PATH`**（含 `pnpm` 所在目录）。
- `curl` 健康检查失败时，服务可能已重启但上游仍异常，应结合 [手工 §10](debian12-https-192.168.0.4.md#10-故障排查v2-版) 查 `journalctl`。

---

## 3. 触发方式（内网友好）

### 方案 A（推荐）：`systemd` timer 或 `cron`（目标机 192.168.0.4）

适合 **可接受延迟发布**（例如每 15 分钟或每天一次拉取构建）。

**cron 示例**（注意 `PATH` 与 `WEIMO_ROOT`）：

```cron
*/15 * * * * WEIMO_ROOT=/home/你的用户/workspace/weimo PATH=/home/你的用户/.cargo/bin:/usr/bin:/bin /home/你的用户/bin/deploy-weimo.sh >> /home/你的用户/logs/weimo-deploy.log 2>&1
```

**systemd timer 思路**：`Service` 单元 `Type=oneshot`，`ExecStart=/path/to/deploy-weimo.sh`；`Timer` 单元 `OnCalendar=` 设定周期；对用户单元使用 `loginctl enable-linger` 若需无登录定时跑（按需）。

### 方案 B：自托管 Runner（跑在 192.168.0.4 或同一内网）

前提：Runner 进程能 **访问 Gitee**（或你的 `origin`）且能执行与 §2 相同的 shell（含 `cargo`、`pnpm`、`sudo` 若需要）。

流水线 YAML 因平台而异；**job 的实质步骤** 即 §2 脚本中的命令。下面给出 **结构级示例**（`runs-on`、触发器、检出步骤需按 Gitee / 其他产品文档替换）：

```yaml
# 示例：伪结构，请勿直接当作某一产品的唯一合法语法
on:
  push:
    branches: [main]

jobs:
  deploy:
    runs-on: self-hosted   # 或平台提供的「自托管」标签
    steps:
      - uses: actions/checkout@v4   # 或平台等价「检出」
      - name: Build and restart
        run: |
          ./deploy-weimo.sh   # 或将 §2 内联于此
```

将 `deploy-weimo.sh` 放在仓库中 **或** 在 Runner 机器固定路径维护同内容，并在流水线里调用该路径。

### 方案 C：外网 CI → SSH 到 192.168.0.4

`192.168.0.4` 为内网地址时，**公网 CI 无法直连**，除非：

- 使用 **VPN / 跳板机**，或  
- CI 实际跑在 **同网段可 SSH 到该主机** 的环境上。

模式：CI  job 仅执行：

```bash
ssh -o StrictHostKeyChecking=yes deploy@192.168.0.4 '/home/deploy/bin/deploy-weimo.sh'
```

**密钥管理：** 使用专用部署密钥、限制 `authorized_keys` 的 `command=` 仅允许执行上述脚本（若平台支持），私钥放在 CI 密钥库，**禁止** 打印进日志。

---

## 4. 安全与运维

### 4.1 部署用户与 sudo

推荐单独部署用户（与手工 [§11.1](debian12-https-192.168.0.4.md#111-建议最小权限运行) 一致），仅赋予重启两个 unit 的权限，例如通过 `sudoers`（用 `visudo` 编辑）：

```sudoers
deploy ALL=(root) NOPASSWD: /bin/systemctl restart weimo-server.service, /bin/systemctl restart weimo-web.service
```

脚本中的 `sudo systemctl restart ...` 即与此配合。

### 4.2 凭据

- **Gitee SSH**：`~/.ssh` 权限 `700`，私钥不外泄；私库使用只读部署 key 或受限账号。  
- **HTTPS**：优先使用带过期策略的 token，勿写入世界可读文件。  
- 流水线日志中关闭或过滤可能泄露机密的 `git`/`curl` 调试输出。

### 4.3 回滚

与升级相同工具链，将仓库指回上一提交后重复构建与重启：

```bash
cd ~/workspace/weimo
git fetch origin
git checkout <previous_sha>
cargo build --release -p weimo-server
pnpm --dir weimo-react install --frozen-lockfile
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm --dir weimo-react build
sudo systemctl restart weimo-server weimo-web
```

生产环境可为此单独写 `rollback-weimo.sh` 或用手工文档 §9 命令逐行执行。

---

## 5. 故障排查

- **服务与 Nginx、Cookie、端口**：仍以 [手工 §10](debian12-https-192.168.0.4.md#10-故障排查v2-版) 为主。  
- **自动化特有**：  
  - 脚本非零退出：检查上一步命令输出（`git`、`cargo`、`pnpm`、`sudo`）。  
  - **cron 下找不到 `pnpm` / `cargo`**：与手工 §4.2 同源，在 crontab 或 wrapper 里设置完整 `PATH` 并必要时 `source ~/.cargo/env`。  
  - **sudo 在定时任务中挂起**：未配置 `NOPASSWD` 时 `sudo` 等待密码；应使用 §4.1 的有限免密或改用 root timer（权衡风险）。

---

## 6. 结语

- **首次装机与长期基线配置** → [debian12-https-192.168.0.4.md](debian12-https-192.168.0.4.md)。  
- **本文** → 将「拉代码、构建、重启」自动化，并给出在内网 IP `192.168.0.4` 场景下可行的触发与安全要点。  
- 未引入 Docker；若后续容器化，需另行统一端口、卷与 `systemd`/编排方式。

若希望将 `deploy-weimo.sh` **正式入库**（例如 `scripts/deploy-weimo.sh`），可在仓库中单开变更，并在本文中把路径示例改为仓库内相对路径。
