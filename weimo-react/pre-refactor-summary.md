# weimo-react 重构前全面汇总

> 本文档基于当前仓库源码整理，供后续重构决策参考。  
> 生成时项目形态：**Next.js App Router**（非 Vite），无 `react-router`、无 `src/pages/` 传统路由目录。

---

## 1. 项目概览

| 项 | 说明 |
|----|------|
| **名称 / 版本** | `weimo-react` `0.1.0`（private） |
| **运行时** | Node `^20.19.0 \|\| >=22.12.0`；`.nvmrc` 为 `22.16.0` |
| **包管理** | `pnpm@10.32.1` |
| **框架** | Next.js 16（App Router）+ React 19 |
| **语言** | TypeScript 6（strict） |
| **产品定位** | 笔记 / 备忘录 Web 客户端：Markdown 编辑与预览、标签树、搜索与日期筛选、统计与热力图、登录注册与会话 |
| **后端对接** | 浏览器请求默认走 `/api`，由 Next `rewrites` 转发至 `WEIMO_SERVER_URL`（默认 `http://127.0.0.1:8000`） |

---

## 2. 技术栈总表

### 2.1 核心技术选型

| 领域 | 选型 |
|------|------|
| 框架与渲染 | Next.js 16 App Router、React 19 |
| 样式 | Tailwind CSS v4（`@tailwindcss/postcss`）、PostCSS、全局 CSS 变量（HSL） |
| 组件变体 | `class-variance-authority`（CVA）+ `clsx` + `tailwind-merge`（`cn()`） |
| 无头 UI | Radix UI（Dialog、DropdownMenu、Popover、ScrollArea、Slot） |
| 图标 | `lucide-react` |
| 服务端状态 | TanStack React Query v5 |
| 客户端状态 | Zustand v5 + `persist`（部分 store） |
| HTTP | Axios；双实例 + `apiClient` 401 刷新与请求重放 |
| 表单与校验 | `react-hook-form` + `@hookform/resolvers` + Zod v4 |
| 富文本 / Markdown 编辑 | TipTap v3（StarterKit、Markdown、Mathematics、Table、TaskList、Placeholder、BubbleMenu 等） |
| Markdown 预览 | `react-markdown` + `remark-gfm` + `remark-math` + `rehype-katex` |
| 数学公式样式 | `katex`（CSS 在 `globals.css` 引入） |
| 列表无限滚动 | `react-infinite-scroll-component` |
| 动效 | `framer-motion` v12（`LazyMotion` + `domAnimation` + `MotionConfig reducedMotion="user"`） |
| 全局提示 | `sonner` |

### 2.2 `dependencies`（`package.json` 声明区间）

- `@hookform/resolvers` ^5.2.2  
- `@radix-ui/react-dialog` ^1.1.15  
- `@radix-ui/react-dropdown-menu` ^2.1.16  
- `@radix-ui/react-popover` ^1.1.15  
- `@radix-ui/react-scroll-area` ^1.2.10  
- `@radix-ui/react-slot` ^1.2.4  
- `@tanstack/react-query` ^5.95.2  
- `@tiptap/core` ^3.20.5  
- `@tiptap/extension-bubble-menu` ^3.20.5  
- `@tiptap/extension-mathematics` ^3.20.5  
- `@tiptap/extension-placeholder` ^3.20.5  
- `@tiptap/extension-table` / `table-cell` / `table-header` / `table-row` ^3.20.5  
- `@tiptap/extension-task-item` / `task-list` ^3.20.5  
- `@tiptap/markdown` ^3.20.5  
- `@tiptap/pm` ^3.20.5  
- `@tiptap/react` ^3.20.5  
- `@tiptap/starter-kit` ^3.20.5  
- `axios` ^1.13.6  
- `class-variance-authority` ^0.7.1  
- `clsx` ^2.1.1  
- `framer-motion` ^12.38.0  
- `katex` ^0.16.43  
- `lucide-react` ^1.7.0  
- `next` ^16.2.1  
- `react` / `react-dom` ^19.2.4  
- `react-hook-form` ^7.72.0  
- `react-infinite-scroll-component` ^6.1.1  
- `react-markdown` ^10.1.0  
- `rehype-katex` ^7.0.1  
- `remark-gfm` ^4.0.1  
- `remark-math` ^6.0.0  
- `sonner` ^2.0.7  
- `tailwind-merge` ^3.5.0  
- `zod` ^4.3.6  
- `zustand` ^5.0.12  

### 2.3 `devDependencies`

- `@tailwindcss/postcss` ^4.2.2  
- `@types/node` ^25.5.0  
- `@types/react` ^19.2.14  
- `@types/react-dom` ^19.2.3  
- `autoprefixer` ^10.4.27  
- `postcss` ^8.5.8  
- `tailwindcss` ^4.2.2  
- `typescript` ^6.0.2  

### 2.4 配置文件要点

| 文件 | 作用 |
|------|------|
| [`next.config.ts`](next.config.ts) | `reactStrictMode`；`allowedDevOrigins`；`/api/:path*` → `WEIMO_SERVER_URL` |
| [`tsconfig.json`](tsconfig.json) | `paths`: `@/*` → `./src/*`；`strict`；`jsx: react-jsx` |
| [`tailwind.config.ts`](tailwind.config.ts) | `darkMode: "class"`；**自定义 `screens.lg: 768px`**；语义色映射到 `hsl(var(--*))` |
| [`postcss.config.mjs`](postcss.config.mjs) | 仅 `@tailwindcss/postcss` |
| [`components.json`](components.json) | shadcn 风格：`new-york`、`cssVariables`、`baseColor: neutral`、别名 `@/components`、`@/lib/utils` |

### 2.5 环境变量约定

| 变量 | 说明 |
|------|------|
| `WEIMO_SERVER_URL` | Next rewrites 目标，默认 `http://127.0.0.1:8000` |
| `NEXT_PUBLIC_API_BASE_URL` | Axios 基址，默认 `/api`（README 与代码一致） |

---

## 3. 目录结构与模块划分

### 3.1 顶层结构（源码与配置）

- **应用入口（RSC 树）**：[`src/app/layout.tsx`](src/app/layout.tsx)（`metadata`、`globals.css`、`AppProviders`）、各路由 [`page.tsx`](src/app/page.tsx) 等  
- **业务实现主战场**：[`src/features/`](src/features/) — 按域拆分  
- **可复用 UI 与薄封装**：[`src/components/`](src/components/) — 含 shadcn 风格 `ui/`、布局、providers；**大量文件为 re-export 到 `features`**  
- **通用 hooks**：[`src/hooks/`](src/hooks/) — 部分为聚合或 re-export  
- **基础设施**：[`src/lib/`](src/lib/) — HTTP、工具、类型 barrel、动效预设、QueryClient 工厂等  
- **兼容层**：[`src/store/`](src/store/) — 聚合或别名到 features 内 Zustand  

### 3.2 `src/features/` 子域

| 子域 | 职责概要 |
|------|----------|
| `auth/` | 登录注册 UI、Zod schema、session store、React Query（current user / login / register）、`useAuthGuard` |
| `editor/` | TipTap 编辑器壳、BubbleMenu、标签补全 Popover、`use-weimo-editor`、扩展（如 `save-keymap`） |
| `home/` | 落地页 feature、`HomeHeroMock` |
| `preferences/` | 主题偏好 store、`useResolvedTheme` |
| `workspace/` | 工作台布局、侧栏、筛选条、memo 列表/卡片/ composer、标签树、统计、filter/ui store、各类 query/mutation |

### 3.3 `src/lib/` 重点文件（非穷尽）

- `http/client.ts` / `http/auth-client.ts`：`apiClient` / `authClient`  
- `api/client.ts`、`api/auth.ts`、`api/weimo.ts`：再导出  
- `query/create-query-client.ts`：全局 Query 默认选项  
- `memo.ts`、`date-filter.ts`、`heatmap.ts`、`tag-completion.ts`、`error.ts`、`safe-redirect.ts`、`motion.ts`、`utils.ts`、`types.ts`、`constants.ts`  

---

## 4. 路由与页面结构

**未使用 `react-router`**；路由由 **Next App Router** 的 `src/app/**/page.tsx` 决定。

| URL | 入口文件 | 页面组件（feature） | 说明 |
|-----|----------|---------------------|------|
| `/` | `src/app/page.tsx` | `HomePageFeature` | 落地页 + 静态 Hero Mock |
| `/login` | `src/app/login/page.tsx` | `LoginPageFeature` → `LoginForm` | `Suspense` 包裹（`useSearchParams`） |
| `/register` | `src/app/register/page.tsx` | `RegisterPageFeature` → `RegisterForm` | 注册后链式登录 |
| `/me` | `src/app/me/page.tsx` | `WorkspacePageFeature` | 工作台；未登录由 `useAuthGuard` 重定向 `/login?redirect=...` |

**根布局**：[`src/app/layout.tsx`](src/app/layout.tsx) — `lang="zh-CN"`、`AppProviders`、全局 `Toaster` 等在 providers 内。

---

## 5. 页面布局系统

### 5.1 通用外壳

- **`PageShell`**（[`src/components/layout/page-shell.tsx`](src/components/layout/page-shell.tsx)）：`page-shell-frame` + 内层 `page-shell` — 最大宽约 1000px、圆角约 `2rem`、边框、`bg-panel/88`、`shadow-soft`、`backdrop-blur`。

### 5.2 认证页

- **`AuthPageShell`**（[`src/features/auth/components/auth-page-shell.tsx`](src/features/auth/components/auth-page-shell.tsx)）：基于 `PageShell`，内容区居中、`max-w-[28rem]`，品牌链到 `/`，标题区与表单区用 `framer-motion` 分步入场（`pagePrimaryRevealPreset` / `pageSecondaryRevealPreset`）。

### 5.3 工作台

- **`WorkspaceLayout`**（[`src/features/workspace/layout/workspace-layout.tsx`](src/features/workspace/layout/workspace-layout.tsx)）：  
  - 外层 `page-shell-frame-tight`、`min-h-dvh`  
  - 可选 **桌面侧栏**（`lg:sticky`、`w-[318px]`，与主区 `border-r` 分割）  
  - 主列：`header` → 可选 `composer` → `content`  
- **`workspace-header.ts`**：仅导出 header 相关 **Tailwind class 常量**（非组件）。

### 5.4 响应式与叠加层

- **窄屏**：侧栏通过 **`Sheet`**（左侧）呈现；顶栏可打开侧栏 / 新建。  
- **紧凑布局**（`useWorkspacePage` 内逻辑）：composer 可改为 **`Dialog`「新建笔记」**，列表区 `composerEntryMode` 等 props 联动。  
- **加载态**：`WorkspacePageFeature` 在未 `hydrated` 时展示与工作台结构一致的 **Skeleton**。

---

## 6. 样式管理系统

### 6.1 技术组合

- **Tailwind v4**：在 [`src/app/globals.css`](src/app/globals.css) 中 `@import "tailwindcss"` + `@config "../../tailwind.config.ts"`。  
- **无 CSS Modules、无 styled-components**；组件内以 **Tailwind 类名字符串** 为主。  
- **KaTeX**：`@import "katex/dist/katex.min.css"`。  

### 6.2 设计 Token（CSS 变量）

- `:root` / `.dark` 在 `@layer base` 中定义 **HSL 分量**（无 `hsl()` 包装），供 Tailwind `hsl(var(--primary))` 等使用。  
- 圆角 `--radius`、动效 `--motion-duration-*`、`--motion-ease-*`。  
- `html` 上定义 `--font-sans` / `--font-serif`（系统字体栈）。  
- `body`：渐变背景、暗色覆盖、选区高亮等。

### 6.3 主题与暗色模式

- **Tailwind**：`darkMode: "class"`。  
- **用户偏好**：`features/preferences/store/theme.store.ts` 持久化 `light | dark | system`。  
- **`useResolvedTheme`**：解析 `system`（`prefers-color-scheme`）。  
- **`ThemeSync`**（[`app-providers.tsx`](src/components/providers/app-providers.tsx)）：对 `document.documentElement` 切换 `light` / `dark` class。

### 6.4 `globals.css` 中的大块「工具 / 领域」类

- **首页**：`.home-root`、`.home-shell`、`.home-nav`、`.home-hero*`、`.home-hero-mock*`（含侧栏 mock、热力 mock、标签树 mock）；多段 `@media (min-width: 768px)` / `max-width: 767px` 与中间宽度特例。  
- **通用布局**：`.page-shell`、`.page-shell-frame`、`.page-shell-frame-tight`。  
- **窄屏辅助**：`.narrow-window-*`（隐藏/显示/ flex 切换）。  
- **交互过渡**：`.transition-interactive*`、`.transition-surface`。  
- **性能**：`.content-auto-list`、`.content-auto-card`（`content-visibility` 等）。  
- **Markdown / 编辑器**：`:where(.markdown-body, .tiptap)` 起大段排版规则；表格横向滚动 `.markdown-scroll-block`；任务列表与 TipTap `taskList` 对齐样式；KaTeX display 横向滚动。  
- **热力图**：`.heat-cell`、`.heat-level-0`…`4`、`.heat-cell-active`；暗色覆盖。  
- **`prefers-reduced-motion: reduce`**：缩短过渡、禁用热力 hover 缩放等。

### 6.5 组件侧样式抽象

- **[`src/components/ui/popup-styles.ts`](src/components/ui/popup-styles.ts)**：CVA 统一 Popover/Dropdown/建议面板表面与菜单项 `tone`、`state` 等，供 `dropdown-menu`、`popover`、标签补全等引用。  
- **`cn()`**：[`src/lib/utils.ts`](src/lib/utils.ts) — `twMerge(clsx(...))`。

---

## 7. UI/UX 系统

### 7.1 组件库形态

- **Radix + 自定义样式**：典型 **shadcn/ui** 组合（`components.json` 为 new-york + cssVariables）。  
- **已实现 primitives**：Button、Input、Textarea、Card、Dialog、Sheet、DropdownMenu、Popover、ScrollArea、Separator、Skeleton 等。

### 7.2 动效语言

- **全局**：`LazyMotion` + `MotionConfig reducedMotion="user"`。  
- **预设**：[`src/lib/motion.ts`](src/lib/motion.ts) — `motionDuration` / `motionEase`、`pagePrimaryRevealPreset`、`overlayFadePreset`、`dialogContentPreset`、`createSheetSlidePreset`、`filterRevealPreset`、`collapsePreset` 等。  
- **用途**：认证页入场、Dialog/Sheet 内容与遮罩、筛选 chips、编辑器壳高度动画、标签树折叠等。

### 7.3 反馈与空态

- **Toast**：`sonner`，在 `AppProviders` 中定制圆角与 `panel` 背景类。  
- **列表/区块**：`LoadingBlock`、`ErrorState`、`EmptyState`（[`src/components/shared/`](src/components/shared/)）。  
- **错误文案**：[`src/lib/error.ts`](src/lib/error.ts) `toUserMessage` — Axios 响应体 / HTTP 状态 / 网络错误 → 中文提示。

### 7.4 可读性与无障碍（现状摘要）

- 部分 `Sheet`/`Dialog` 使用 `sr-only` 标题与描述。  
- 热力格子 `focus-visible` ring。  
- 动效与 `prefers-reduced-motion` 在 CSS 层有降级；Framer 层使用 `reducedMotion="user"`。

---

## 8. 功能模块详解

### 8.1 认证（`features/auth`）

- **表单**：`react-hook-form` + Zod（`login.schema` / `register.schema`）。  
- **API**：`auth.service.ts` — `registerUser`、`loginUser`（`authClient`）、`getCurrentUser`、`refreshAccessToken`（含模块级 `refreshPromise` 去重）。  
- **Session**：`session.store.ts` — `accessToken`、`hydrated`、`setSession` / `clearSession`；**persist** key `weimo-react.auth`。  
- **登录成功**：写入 session、`invalidateQueries`；支持 `?redirect=` + [`safe-redirect.ts`](src/lib/safe-redirect.ts) 防开放重定向。  
- **注册成功**：先注册再自动登录，跳转 `/me`。  
- **守卫**：`use-auth-guard.ts` — `hydrated && !accessToken` 时 `router.replace('/login?redirect=...')`。

### 8.2 编辑器（`features/editor`）

- **`use-weimo-editor`**：集中配置 TipTap extensions（StarterKit、Markdown、Mathematics、Table*、TaskList、Placeholder、自定义 SaveKeymap 等）；与 `lib/tag-completion` 深度集成实现 **`#` 标签补全**；体量约 **670 行**，重构时可优先拆分。  
- **UI**：`EditorShell`、`EditorBubbleMenu`、`TagCompletionPopover`；与 `features` / `components` 下 `markdown-editor`、`markdown-preview` 协同（存在 re-export）。  
- **预览**：`react-markdown` + GFM + math + KaTeX，`className="markdown-body"`。

### 8.3 工作台（`features/workspace`）

- **页面 VM**：`use-workspace-page.ts` — 聚合：鉴权、用户信息、标签树、筛选 store、无限列表 memo、侧栏开关、桌面侧栏折叠、composer 展开/滚动收起、Dialog/Sheet 状态等。  
- **Memo**：`memo.service.ts` — `POST /memo/search` 分页（cursor）、`GET/PUT/DELETE /memo/:id`、`POST /memo/batch` 等；`use-memo-infinite-list`、`use-memo-mutations`、`use-memo-query`；列表用 `react-infinite-scroll-component`。  
- **筛选**：`filter.store`（持久化）— 选中标签、搜索草稿、日期模式与值；`MemoFilterBar`、`ActiveFilterChips`；日期标签与 payload 由 `lib/date-filter` 构建。  
- **标签**：`tag.service.ts` — `GET /tag/meta`、`PUT /tag/...` 重命名；`TagTree` + `useRenameTagMutation`；可能与筛选选中标签联动失效。  
- **统计**：`stats.service.ts` — `GET /me/stats`；`StatsPanel` + `lib/heatmap` 生成热力数据；格子样式用 `.heat-*`。  
- **侧栏**：用户昵称、主题切换、登出（清 session + 回首页）、统计、标签树、桌面「收起」等。

### 8.4 首页（`features/home`）

- **HomePageFeature**：营销文案、CTA（已登录 → `/me`，未登录 → `/login` / `/register`）；`useReducedMotion` 分支；视觉依赖 `globals.css` 中 `.home-*`。  
- **HomeHeroMock**：纯静态演示（假用户、热力、标签、composer、列表），**不接真实 API**。

### 8.5 偏好（`features/preferences`）

- **主题**：`theme.store`（persist key `weimo-react.theme`）、`useResolvedTheme`、`ThemeSync`。

---

## 9. 数据流与 API 层

### 9.1 请求路径

```mermaid
flowchart LR
  Browser[Browser Axios]
  NextAPI["Next /api/*"]
  Backend["WEIMO_SERVER_URL"]
  Browser -->|"baseURL NEXT_PUBLIC_API_BASE_URL or /api"| NextAPI
  NextAPI -->|rewrites| Backend
```

- 默认浏览器请求：`/api/me` → Next rewrite → 后端 **`/me`**（注意不是 `/api/me` 打到后端）。

### 9.2 Axios 双实例

| 实例 | 文件 | 行为 |
|------|------|------|
| `authClient` | `lib/http/auth-client.ts` | `withCredentials: true`；**无** Bearer 拦截器 |
| `apiClient` | `lib/http/client.ts` | 请求头注入 Bearer；**401** 时尝试 `refreshAccessToken`，成功则重放请求，失败则 `clearSession` |

### 9.3 主要 HTTP 端点（前端调用视角）

| 领域 | 方法 | 路径（相对 `API_BASE_URL`） |
|------|------|-----------------------------|
| 注册 | POST | `/auth/register` |
| 登录 | POST | `/auth/login` |
| 刷新 | POST | `/auth/refresh` |
| 当前用户 | GET | `/me` |
| 统计 | GET | `/me/stats` |
| Memo 搜索分页 | POST | `/memo/search` |
| Memo CRUD | GET/PUT/DELETE | `/memo/:id` |
| Memo 批量 | POST | `/memo/batch` |
| 标签树 | GET | `/tag/meta` |
| 标签重命名 | PUT | `/tag/:encodedOldTag` |

### 9.4 React Query 策略

- **工厂**：[`create-query-client.ts`](src/lib/query/create-query-client.ts) — queries 最多重试 1 次；`error.message` 含 `401` 不重试；`refetchOnWindowFocus: false`；mutations 不重试。  
- **失效**：[`invalidate-workspace.ts`](src/features/workspace/query/invalidate-workspace.ts) 等 — 统计、标签树、memo 列表前缀等。  
- **无限列表**：`useInfiniteQuery`，`initialPageParam: null`，下一页 `nextCursor`；详情缓存预热等逻辑在对应 hook 内。

### 9.5 DTO 与映射

- 主要映射在 [`src/lib/memo.ts`](src/lib/memo.ts)（如 `mapMemo`、`mapMemoSearchPage`、时间数组转 ISO）、与 `features/workspace/model/workspace.types.ts` 类型配合。

---

## 10. 状态管理架构

### 10.1 Zustand Stores（features 内）

| Store | 文件 | 持久化 key | 内容摘要 |
|-------|------|------------|----------|
| Session | `features/auth/store/session.store.ts` | `weimo-react.auth` | `accessToken`、`hydrated`、setter / clear |
| Theme | `features/preferences/store/theme.store.ts` | `weimo-react.theme` | `theme` preference |
| Workspace 筛选 | `features/workspace/store/filter.store.ts` | `weimo-react.workspace.filters` | 标签、搜索草稿、日期模式与值 |
| Workspace UI | `features/workspace/store/ui.store.ts` | 无 | 侧栏开关、桌面侧栏折叠、composer Dialog 等 |

### 10.2 兼容 / 聚合层

- [`src/store/ui-store.ts`](src/store/ui-store.ts)：`useUiStore` 将 **filter + workspace ui + theme** 拼成旧式 API。  
- [`src/store/auth-store.ts`](src/store/auth-store.ts)：`useAuthStore` → `useSessionStore` 别名。

### 10.3 服务端状态

- 列表、详情、标签树、统计、`/me` 等均以 **React Query** 管理；与 Zustand 的 `enabled: hydrated && token` 等条件配合。

### 10.4 局部 React Context

- **Dialog**：[`dialog.tsx`](src/components/ui/dialog.tsx) 内 `DialogOpenContext`（配合 Radix + `AnimatePresence` 需要知晓 `open`）。  
- **Sheet**：[`sheet.tsx`](src/components/ui/sheet.tsx) 内 `SheetOpenContext`。

### 10.5 全局 Provider 组合

[`AppProviders`](src/components/providers/app-providers.tsx)：`QueryClientProvider` → `LazyMotion` → `MotionConfig` → `EnsureHydrated` + `ThemeSync` + `children` + `Toaster`。

**说明**：`EnsureHydrated` 在 `useEffect` 中若 `!hydrated` 则 `setHydrated(true)`，与 persist 的 `onRehydrateStorage` 形成「双保险」；重构时若调整水合时序，需统一评审与接口调用的竞态。

---

## 11. 值得关注的架构特征与潜在重构点

1. **双轨组件路径**：`src/components/**` 大量 **re-export** `src/features/**`，阅读与 import 路径易混淆；重构可统一「唯一实现目录」或生成规范文档。  
2. **hooks / store 兼容层**：`src/hooks/`、`src/store/` 的聚合与 re-export 可评估是否仍需要。  
3. **`globals.css` 体量**：约 **1100 行**，首页、markdown、热力、动效降级混在同一文件；可按域拆分为多个 CSS 片段或 CSS Modules（若引入需评估与 Tailwind 的配合）。  
4. **`use-weimo-editor.ts` 职责密集**：扩展注册、标签补全、高度与空状态、快捷键等耦合；适合拆分为 extensions 工厂、completion 控制器、props 适配层等。  
5. **断点语义**：Tailwind 仅显式扩展了 **`lg: 768px`**，与常见 `lg=1024px` 习惯不一致，团队协作与文档需强调。  
6. **无根级 `middleware.ts`**：鉴权全靠客户端路由与请求拦截；若未来要做 SSR 保护或 Cookie 会话，需单独设计。  
7. **仓库内未见 ESLint/Prettier 配置文件**（以当前树为准）：重构时可补全统一格式化与 lint 规则。  

---

## 12. 附录：关键文件索引

| 用途 | 路径 |
|------|------|
| 全局样式与排版 | `src/app/globals.css` |
| 根布局 | `src/app/layout.tsx` |
| 全局 Provider | `src/components/providers/app-providers.tsx` |
| HTTP 与刷新 | `src/lib/http/client.ts` |
| Query 默认选项 | `src/lib/query/create-query-client.ts` |
| 动效预设 | `src/lib/motion.ts` |
| 工作台页面组合 | `src/features/workspace/page/workspace-page-feature.tsx` |
| 工作台 VM | `src/features/workspace/page/use-workspace-page.ts` |
| 编辑器核心 hook | `src/features/editor/hooks/use-weimo-editor.ts` |

---

*文档结束。后续重构请以本文与当时仓库差异为准。*
