# weimo-web

`weimo-web` 是 Weimo 的 Vue 3 Web 客户端，使用 `Vite + TypeScript + Pinia + Naive UI` 构建，并直接对接 [`weimo-server`](../weimo-server/README.md)。

如果你想看同一套后端上的 React 版本，请参考 [`weimo-react`](../weimo-react/README.md)。

## 当前页面

- `/`：首页
- `/login`：登录
- `/register`：注册
- `/me`：登录后的主工作台

## 当前能力

- access token 本地持久化 + refresh cookie 自动续期
- 基于 CodeMirror 6 的 Markdown 编辑器
- Markdown 实时预览，支持 KaTeX 数学公式
- 新建、编辑、删除笔记
- 层级标签树筛选
- 统计面板与热力图
- 深色模式与窄屏侧栏抽屉
- Vue Router 登录态守卫与重定向

## 环境要求

- Node.js `>= 20.19.0` 或 `>= 22.12.0`
- `pnpm` 10（推荐）

## 开发

```bash
pnpm install
pnpm dev
```

- 默认开发地址：`http://localhost:5173`
- 默认后端地址：`http://localhost:8000`

## 构建与检查

```bash
pnpm build       # type-check + vite build
pnpm preview     # 预览生产构建
pnpm test:unit   # Vitest
pnpm type-check  # vue-tsc --build
pnpm lint        # oxlint + eslint
pnpm format      # prettier --write src/
```

## 后端地址配置

当前 API 基础地址写在 [`src/service/url.ts`](./src/service/url.ts)：

```ts
export const API_BASE_URL = 'http://localhost:8000'
```

也就是说，`weimo-web` 目前没有额外的环境变量开关；如果后端不在本机 `8000` 端口，需要先修改这个文件再启动或打包。

## 鉴权模型

- 登录成功后，access token 保存在本地存储
- 请求通过 Axios 拦截器自动附带 `Authorization: Bearer <token>`
- 遇到 `401` 时会自动调用 `/auth/refresh`
- refresh 成功后重放原请求；失败时清除本地 token 并跳回登录页

## 目录概览

```text
src/
├── components/    # 视图组件（memo、md、stats、tagtree）
├── composables/   # 组合式逻辑
├── router/        # 路由与登录态守卫
├── service/       # API 调用层
├── stores/        # Pinia 状态
├── types/         # TypeScript 类型
├── utils/         # 工具函数
└── views/         # 页面级组件
```

## 主要实现点

- `src/components/md/`：编辑器、预览与标签高亮扩展
- `src/components/memo/`：笔记创建、详情展示、编辑与删除
- `src/components/tagtree/`：层级标签树
- `src/components/stats/`：统计卡片与热力图
- `src/service/`：认证、用户、笔记、标签、统计 API 封装
