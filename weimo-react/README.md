# weimo-react

`weimo-react` 是对现有 `weimo-web` 的 React 化重写版本，采用 `Next.js App Router + React 19 + TypeScript + Tailwind CSS + shadcn/ui + Zustand + TanStack Query` 作为核心技术栈。

## 当前页面

- 首页 `/`
- 登录 `/login`
- 注册 `/register`
- 受保护工作台 `/me`

## 当前能力

- access token 本地持久化 + refresh cookie 自动续期
- 基于 Axios 拦截器的 `401 -> /auth/refresh -> 重放请求`
- Markdown 笔记新建、编辑、删除
- Markdown 预览支持 GFM 与 KaTeX 数学公式
- 标签树筛选与统计热力图
- 响应式侧栏与亮 / 暗主题切换
- App Router 下的客户端工作台实现

## 环境要求

- Node.js `>= 20.19.0` 或 `>= 22.12.0`
- 仓库内 `.nvmrc` 当前指向 `22.16.0`

## 启动

```bash
nvm use
pnpm install
pnpm dev
```

默认开发地址：`http://localhost:3000`

如果后续需要固定使用指定版本的 Node 与 pnpm，可以在仓库根目录执行：

```bash
PATH="/Users/jwj/.nvm/versions/node/v22.16.0/bin:$PATH" \
/Users/jwj/.nvm/versions/node/v22.16.0/bin/pnpm --dir weimo-react install

PATH="/Users/jwj/.nvm/versions/node/v22.16.0/bin:$PATH" \
/Users/jwj/.nvm/versions/node/v22.16.0/bin/pnpm --dir weimo-react dev
```

上面的 `PATH` 前缀会让 `pnpm` 脚本通过 `/Users/jwj/.nvm/versions/node/v22.16.0/bin/node` 运行，避免依赖当前 shell 的 Node 版本。

## 其他命令

```bash
pnpm build
pnpm start
pnpm type-check
```

## API 地址与代理

默认情况下，浏览器会请求同源 `/api/*`，再由 Next.js rewrite 代理到 `WEIMO_SERVER_URL`。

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

如果你选择直连跨域 API，需要同时保证服务端的 CORS、Cookie 和 HTTPS 配置满足 refresh token 刷新流程。

## 主要目录

```text
src/
├── app/                         # App Router 页面入口，只负责接入 feature entry
├── features/
│   ├── auth/                    # 认证表单、schema、query、session store
│   ├── editor/                  # TipTap 编辑器、扩展、预览与交互 hook
│   ├── home/                    # 首页营销内容
│   ├── preferences/             # 主题等偏好设置
│   └── workspace/               # 工作台布局、筛选、列表、侧栏、统计、标签
├── components/
│   ├── layout/                  # 通用布局壳
│   ├── shared/                  # 跨 feature 的空态/错态/加载态
│   └── ui/                      # shadcn/ui 基础组件
├── hooks/                       # 通用交互 hook
├── lib/
│   ├── http/                    # axios client 与认证请求基础设施
│   ├── query/                   # React Query client
│   └── ...                      # constants、utils、mapper 等公共能力
└── store/                       # 向后兼容的旧路径包装层
```
