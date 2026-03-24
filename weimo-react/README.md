# weimo-react

`weimo-react` 是对现有 `weimo-web` 的 React 化重写版本，采用 `Next.js + React + TypeScript + Tailwind CSS + shadcn/ui + Zustand + TanStack Query` 作为核心技术栈。

## 已实现范围

- 首页 `/`
- 登录 `/login`
- 注册 `/register`
- 受保护工作台 `/me`
- Markdown 笔记新建、编辑、删除
- 标签树筛选
- 统计面板与热力图
- access token 本地持久化 + refresh cookie 自动续期
- 亮 / 暗主题切换

## 启动

```bash
nvm use
pnpm install
pnpm dev
```

默认后端接口地址为 `http://localhost:8000`，可通过 `NEXT_PUBLIC_API_BASE_URL` 覆盖。

默认情况下，浏览器会请求同源 `/api/*`，再由 Next.js 重写代理到 `WEIMO_SERVER_URL`（默认 `http://127.0.0.1:8000`）。只有在你显式设置 `NEXT_PUBLIC_API_BASE_URL` 时，前端才会直连其他 API 地址。
