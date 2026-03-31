# weimo-react

`weimo-react` 是对现有 `weimo-web` 的 React 化重写版本，采用 `Next.js App Router + React 19 + TypeScript + Tailwind CSS v4 + shadcn 风格组件 + Zustand + TanStack Query` 作为核心技术栈。

## 当前页面

| 路由 | 说明 |
| --- | --- |
| `/` | 落地页；未登录用户在此通过对话框完成登录或注册 |
| `/me` | 受保护工作台；未登录时由客户端守卫重定向到 `/` |

已移除独立的 `/login`、`/register` 路由；认证 UI 由 `features/auth` 中的 `AuthDialog`（桌面端 Dialog / 触控端底部 Sheet）承载，由首页触发打开。

## 当前能力

- access token 本地持久化 + refresh cookie 自动续期
- 基于 Axios 拦截器的 `401 -> /auth/refresh -> 重放请求`
- Markdown 笔记新建、编辑、删除
- Markdown 预览支持 GFM 与 KaTeX 数学公式
- 标签树筛选与统计热力图
- 响应式侧栏与亮 / 暗主题切换
- 以客户端组件为主的工作台与编辑器实现（App Router 作路由与构建壳层）

## 环境要求

- Node.js `^20.19.0` 或 `>= 22.12.0`（与 `package.json` 的 `engines` 一致）
- 仓库内 `.nvmrc` 当前指向 `22.16.0`
- 包管理：`pnpm@10.32.1`（见 `packageManager` 字段）

## 启动

```bash
nvm use
pnpm install
pnpm dev
```

默认开发地址：`http://localhost:3000`

若需在本机固定 Node 版本再执行脚本，可先 `nvm use`（或等价方式）再运行 `pnpm`，确保与 `.nvmrc` 一致即可。

## 其他命令

```bash
pnpm build
pnpm start
pnpm type-check
```

当前未配置 `lint`、`test` 脚本。

## API 地址与代理

默认情况下，浏览器会请求同源 `/api/*`，再由 Next.js `rewrites` 代理到 `WEIMO_SERVER_URL`。

| 环境变量 | 默认值 | 用途 |
| --- | --- | --- |
| `WEIMO_SERVER_URL` | `http://127.0.0.1:8000` | Next.js 服务端 rewrite 的目标地址 |
| `NEXT_PUBLIC_API_BASE_URL` | `/api` | 浏览器实际请求的 API 基础地址 |

也就是说：

- 不设置 `NEXT_PUBLIC_API_BASE_URL` 时：浏览器请求 `/api/*`，由 Next.js 转发到 `WEIMO_SERVER_URL`
- 显式设置 `NEXT_PUBLIC_API_BASE_URL` 时：浏览器会直接请求该地址，不再走同源代理

示例：

```bash
# 使用默认同源代理
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm dev

# 直接请求远端或其他地址的 API
NEXT_PUBLIC_API_BASE_URL="http://localhost:8000" pnpm dev
```

若选择直连跨域 API，需同时保证服务端的 CORS、Cookie 和 HTTPS 配置满足 refresh token 刷新流程。

## 主要目录

```text
src/
├── app/                    # App Router：layout、全局样式入口、页面薄封装（仅 / 与 /me）
├── features/               # 按业务域拆分
│   ├── auth/               # 登录注册表单、AuthDialog、schema、Query、session store
│   ├── editor/             # TipTap、预览、扩展与编辑器相关 hook
│   ├── home/               # 首页与营销展示
│   ├── preferences/        # 主题等偏好
│   └── workspace/          # 工作台布局、筛选、列表、侧栏、统计、标签
├── shared/                 # 跨 feature 复用
│   ├── ui/                 # 基础 UI（shadcn 风格）
│   ├── layout/             # 通用布局壳（如 PageShell）
│   ├── providers/          # AppProviders（Query、动效、主题同步、Toaster 等）
│   ├── hooks/              # 通用交互 hook
│   ├── feedback/           # 空态 / 错态 / 加载态
│   └── motion/             # 动效预设
├── infra/                  # 与 UI 弱耦合的基础设施
│   ├── http/               # axios：apiClient / authClient
│   ├── query/              # React Query 默认 client
│   └── utils/              # cn、错误文案、safe redirect 等
└── styles/                 # 全局样式拆分（由 app/globals.css 聚合引入）
```

路径别名：`@/*` → `./src/*`（见 `tsconfig.json`）。业务代码优先从 `features/*` 与 `shared/*`、`infra/*` 引用，不再使用已迁走的顶层 `components/`、`lib/`、`hooks/`、`store/` 目录结构。
