# weimo-react

`weimo-react` 是 Weimo 的 Web 客户端，当前基于 `Next.js App Router + React 19 + TypeScript + Tailwind CSS v4 + TanStack Query + Zustand` 构建。

## 当前页面

| 路由 | 说明 |
| --- | --- |
| `/` | 首页与认证入口，登录/注册通过 `AuthDialog` 触发 |
| `/me` | 受保护工作台，承载 memo、标签、筛选、统计与编辑流程 |

当前没有独立的 `/login`、`/register` 页面；首页负责唤起认证对话框。

## 当前能力

- access token 本地持久化 + refresh cookie 自动续期
- 基于 Axios 拦截器的 `401 -> /auth/refresh -> 重放请求`
- memo 新建、编辑、删除与局部缓存同步
- 标签树筛选、标签重命名与统计面板
- 日期筛选、全文搜索与无限加载列表
- TipTap 富文本/Markdown 编辑器
- Markdown 预览支持 GFM、KaTeX、表格与任务列表
- 响应式对话框、底部 Sheet 和菜单体系
- 亮色 / 暗色主题与偏好持久化

## 环境要求

- Node.js `^20.19.0` 或 `>= 22.12.0`
- 仓库内 `.nvmrc` 当前为 `22.16.0`
- 包管理：`pnpm@10.32.1`

## 启动

```bash
nvm use
pnpm install
pnpm dev
```

默认开发地址：`http://localhost:3000`

## 常用命令

```bash
pnpm dev
pnpm build
pnpm start
pnpm type-check
pnpm lint
pnpm test
pnpm test:watch
```

## API 地址与代理

默认情况下，浏览器请求同源 `/api/*`，再由 Next.js `rewrites` 代理到 `WEIMO_SERVER_URL`。

| 环境变量 | 默认值 | 用途 |
| --- | --- | --- |
| `WEIMO_SERVER_URL` | `http://127.0.0.1:8000` | Next.js 服务端代理目标地址 |
| `NEXT_PUBLIC_API_BASE_URL` | `/api` | 浏览器实际请求的 API 基础地址 |

两种常见用法：

```bash
# 使用同源代理
WEIMO_SERVER_URL="http://127.0.0.1:8000" pnpm dev

# 直接请求远端或其他地址
NEXT_PUBLIC_API_BASE_URL="http://localhost:8000" pnpm dev
```

如果走跨域直连，需要同时满足服务端的 CORS、Cookie 与 HTTPS 要求。

## 主要目录

```text
src/
├── app/         # App Router 入口，仅保留 / 与 /me 薄页面
├── features/    # auth / editor / home / preferences / workspace
├── shared/      # 共享 UI、providers、hooks、feedback、motion
├── infra/       # HTTP、QueryClient、常量与工具函数
└── styles/      # 全局样式拆分文件
```

路径别名：`@/* -> ./src/*`

## 文档导航

- 项目专题索引：[`docs/README.md`](./docs/README.md)
- 文档规范：[`../docs/项目文档规范.md`](../docs/项目文档规范.md)
- 架构现状：[`docs/架构现状.md`](./docs/架构现状.md)
- UI 总规范：[`docs/UI规范.md`](./docs/UI规范.md)
- 移动端 UI 规范：[`docs/移动端UI规范.md`](./docs/移动端UI规范.md)
- 电脑端 UI 规范：[`docs/电脑端UI规范.md`](./docs/电脑端UI规范.md)
- 重构路线图：[`docs/重构路线图.md`](./docs/重构路线图.md)
- 仓库总览：[`../README.md`](../README.md)
- 关联项目：
  [`../weimo-server/README.md`](../weimo-server/README.md)、
  [`../weimo-cli/README.md`](../weimo-cli/README.md)、
  [`../weimo-mac/README.md`](../weimo-mac/README.md)
