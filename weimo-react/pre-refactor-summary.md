# weimo-react 重构前汇总

> 基于 2026-03-31 当前源码整理，作为下一步重构前的现状对齐文档。  
> 本文档以仓库真实代码、当前文件结构和一次实际 `pnpm --dir weimo-react type-check` 结果为准。

## 1. 执行摘要

`weimo-react` 当前是一套运行在 **Next.js 16 App Router** 上、但主体实现方式仍偏 **客户端 SPA** 的笔记应用前端。

和上一版认知相比，有 3 个关键变化需要先同步：

1. **`/login` 和 `/register` 路由页面已移除**，认证入口改为首页内的 `AuthDialog` 对话框。
2. **标签补全功能已移除**，编辑器域不再包含 `use-tag-completion` / `tag-completion` 这类复杂补全逻辑。
3. **`type-check` 当前已恢复为绿色**，可以作为下一轮重构的健康基线。

基于当前代码，项目的整体判断是：

- 分层方向是对的，主干为 `app -> features -> shared / infra`
- `workspace` 仍然是绝对核心域，也是后续最值得优先拆分的区域
- 由于标签补全已下线，编辑器复杂度明显下降，复杂度热点进一步集中到工作台相关组件
- 认证能力仍然存在，但入口与重定向路径已经从独立 auth 页面切换到首页弹层流转
- 文档仍然存在漂移风险，尤其是旧文档里关于路由和编辑器能力的描述已经失效

## 2. 项目现状概览

| 项目 | 现状 |
| --- | --- |
| 框架 | Next.js 16.2.1（App Router） |
| UI 运行时 | React 19.2.4 |
| 语言 | TypeScript 6，`strict: true` |
| 包管理 | `pnpm@10.32.1` |
| 样式 | Tailwind CSS v4 + 全局 CSS variables + 职责拆分的样式文件 |
| 状态管理 | Zustand + TanStack Query |
| HTTP | Axios 双实例（`apiClient` / `authClient`） |
| 编辑器 | TipTap v3 + Markdown + KaTeX + 表格 + Task List |
| Markdown 预览 | `react-markdown` + `remark-gfm` + `remark-math` + `rehype-katex` |
| 当前路由 | `/`、`/me` |
| 认证入口 | 首页 `AuthDialog` |
| 后端接入 | 浏览器默认请求 `/api`，由 Next `rewrites` 代理到 `WEIMO_SERVER_URL` |

补充统计：

- `src/` 下共有 **107** 个 `.ts/.tsx` 文件
- 其中显式声明 `"use client"` 的有 **68** 个
- `workspace` 子域文件数 **39**，是规模最大的业务域
- `auth` 子域文件数 **15**
- `editor` 子域文件数 **9**
- 仓库中未发现 `test/spec` 文件

这意味着：虽然项目仍跑在 Next App Router 上，但当前并没有深入利用服务端组件、Route Handler 或 Server Action，主业务依然是客户端应用模型。

## 3. 当前产品入口与路由

### 3.1 当前页面

当前 `src/app` 下只剩 2 个业务页面入口：

- `/` -> `HomePageFeature`
- `/me` -> `WorkspacePageFeature`

此外还有：

- `layout.tsx`
- `globals.css`

已不存在：

- `/login`
- `/register`

### 3.2 认证入口的变化

认证能力没有被删除，但入口形式已经变化：

- 首页 `HomePageFeature` 内部维护 `authMode`
- 点击首页 CTA 后打开 `AuthDialog`
- `AuthDialog` 内部在 `login` / `register` 两种模式间切换
- `LoginForm` / `RegisterForm` 现在是对话框内容组件，而不是独立路由页面内容

### 3.3 受保护页面的重定向逻辑

`useAuthGuard()` 的行为也已经变了：

- 旧路径是“未登录 -> 跳 `/login?redirect=...`”
- 当前路径是“未登录 -> 直接跳 `/`”

也就是说，**首页已经成为统一认证入口**，`/me` 只负责工作台本身。

## 4. 真实目录结构与职责边界

当前源码主结构如下：

```text
src/
├── app/                    # Next App Router 入口，仅负责接入页面 feature
├── features/
│   ├── auth/               # 登录注册表单、auth dialog、session、query
│   ├── editor/             # TipTap 编辑器与 Markdown 预览
│   ├── home/               # 首页与首页 mock
│   ├── preferences/        # 主题偏好
│   └── workspace/          # 工作台、筛选、列表、标签树、统计
├── infra/                  # HTTP、QueryClient、常量、工具函数
├── shared/                 # 共享 hooks / ui / providers / layout / motion
└── styles/                 # 全局样式拆分文件
```

各层职责可概括为：

- `src/app`
  - 很薄，只负责把路由接到 feature entry
- `src/features`
  - 业务主战场
- `src/shared`
  - 跨域共享 UI、hooks、providers、动效、feedback
- `src/infra`
  - 偏基础设施层，放 Axios、QueryClient、常量和工具函数
- `src/styles`
  - 设计 token、基础样式、Markdown 排版、交互样式等拆分文件

需要特别记录一条：README 以及旧版汇总文档里的某些结构描述仍然落后于现状，尤其是认证页面和编辑器补全能力部分。

## 5. 运行架构与请求链路

### 5.1 App 入口

`RootLayout` 主要负责：

- 注入 `globals.css`
- 提供 metadata
- 用 `AppProviders` 包裹整个应用

### 5.2 AppProviders

`src/shared/providers/app-providers.tsx` 当前统一承载：

- `QueryClientProvider`
- `LazyMotion` + `MotionConfig reducedMotion="user"`
- 主题 class 同步（`ThemeSync`）
- session hydration 标记（`EnsureHydrated`）
- `sonner` 全局 toast

这里仍有一个重构点：

- `session.store` 在 `onRehydrateStorage` 中会把 `hydrated` 设为 `true`
- `AppProviders` 中的 `EnsureHydrated` 也会尝试再次设置 `hydrated`

也就是说，hydration 完成时机的责任仍然是重复定义的。

### 5.3 HTTP 与认证刷新

HTTP 层仍分成两个 Axios 实例：

- `authClient`
  - 用于 `/auth/login`、`/auth/register`、`/auth/refresh`
- `apiClient`
  - 访问业务 API
  - 请求阶段从 `session.store` 注入 `Authorization`
  - 响应阶段遇到 `401` 时尝试刷新并重放原请求

当前刷新链路特点：

- refresh 调用有 `refreshPromise` 去重
- refresh 失败后会清空本地 session
- 刷新依赖 cookie，所以两个 client 都启用了 `withCredentials`

这部分依然是前端认证的核心基础设施，整体思路清晰。

## 6. 核心业务模块梳理

### 6.1 auth

关键文件：

- `features/auth/api/auth.service.ts`
- `features/auth/store/session.store.ts`
- `features/auth/components/auth-dialog.tsx`
- `features/auth/components/login-form.tsx`
- `features/auth/components/register-form.tsx`
- `features/auth/hooks/use-auth-guard.ts`
- `features/auth/query/use-login-mutation.ts`
- `features/auth/query/use-register-mutation.ts`
- `features/auth/query/use-current-user-query.ts`

职责：

- 登录、注册、refresh token、拉取当前用户
- 本地持久化 access token
- 首页认证对话框切换
- 工作台守卫与未登录回首页

当前 auth 域的特征：

- `LoginForm` / `RegisterForm` 已从“路由页表单”变成“弹层表单”
- 登录成功后统一跳转 `/me`
- 注册成功后仍然是“先注册，再自动登录，再跳 `/me`”
- `safe-redirect.ts` 仍在 `infra/utils` 中，但当前源码里已无实际引用，属于可清理候选项

### 6.2 workspace

工作台仍然是当前最重的业务域。

页面层组织方式：

- `WorkspacePageFeature`
  - 负责页面骨架、桌面侧栏、移动端 `Sheet`、新建 `Dialog/BottomSheet`
- `useWorkspacePage`
  - 聚合 `auth`、`filters`、`memos`、`layout`

当前页面逻辑主链路：

1. `useWorkspaceAuth()` 先做登录态判断
2. 已登录时拉取当前用户与标签树
3. `useWorkspaceFilters()` 维护标签/搜索/日期筛选
4. `useWorkspaceMemos()` 根据筛选条件拉无限列表
5. `useWorkspaceLayout()` 负责响应式布局与弹层状态

虽然 `type-check` 已恢复绿色，但 `workspace` 仍然是复杂度最集中的区域。

### 6.3 editor

编辑器域的结构已经明显收敛，当前文件只剩：

- `components/editor-bubble-menu.tsx`
- `components/editor-shell.tsx`
- `components/markdown-editor.tsx`
- `components/markdown-preview.tsx`
- `extensions/create-extensions.ts`
- `extensions/save-keymap.ts`
- `hooks/use-editor-instance.ts`
- `model/editor.types.ts`

已经移除的内容：

- `use-tag-completion.ts`
- `tag-completion.ts`
- `tag-completion-popover.tsx`
- 相关补全状态与补全弹层逻辑

当前编辑器能力主要是：

- TipTap 实例管理
- Markdown 输入
- BubbleMenu
- 保存 / 取消交互
- Markdown 预览
- 表格、任务列表、数学公式等扩展

这意味着编辑器重构难度相较之前明显下降，当前更像一个“中等复杂度的统一编辑器组件”，而不是一个自带补全子系统的复杂编辑域。

### 6.4 home

首页现在除了营销内容，还承担了认证入口职责：

- `HomePageFeature` 内部维护 `authMode`
- 首页按钮不再跳路由，而是直接打开认证弹层
- `AuthDialog` 挂在首页根节点下方

所以首页现在不仅是 landing page，也承担了部分 auth flow orchestration 的职责。

### 6.5 preferences

偏好设置目前仍然比较稳定：

- `theme.store.ts` 持久化 `light | dark | system`
- `useResolvedTheme()` 解析系统主题
- `ThemeSync` 负责往 `<html>` 上同步 class

## 7. 状态管理与数据流

当前状态分工如下：

| 类型 | 方案 | 当前用途 |
| --- | --- | --- |
| 会话状态 | Zustand + persist | `accessToken`、`hydrated` |
| UI 偏好 | Zustand + persist | 主题 |
| 工作台筛选 | Zustand + persist | `selectedTag`、`searchDraft`、`dateMode`、`dateValue` |
| 工作台 UI 状态 | Zustand | 侧栏开关、桌面侧栏收起、新建弹窗开关 |
| 服务端状态 | React Query | 当前用户、标签树、统计、memo 列表、memo 详情 |
| 组件局部状态 | React state | 认证对话框模式、编辑草稿、弹层状态等 |

当前值得注意的点：

- `auth enabled` 条件仍在多个 query hook 中重复判断
- 工作台筛选是持久化的，但新建草稿仍只保留在页面级局部 state 中
- 认证入口状态不在全局 store，而在首页本地 state 中维护，这有助于收敛影响范围，但也让首页承担了额外流程编排责任

## 8. 工作台当前主链路

### 8.1 进入 `/me`

1. `WorkspacePageFeature` 调用 `useWorkspacePage()`
2. `useWorkspaceAuth()` 内部用 `useAuthGuard()` 判断是否登录
3. 未登录则直接回首页 `/`
4. 已登录时并行拉取当前用户与标签树
5. `StatsPanel` 单独拉统计数据
6. `useWorkspaceMemos()` 基于筛选条件做无限列表查询

### 8.2 memo 查询与更新

查询：

- `memoService.search()` 走 `POST /memo/search`
- React Query 用 `useInfiniteQuery()` 拉分页
- 每页返回后会把单条 memo 写入 detail cache
- 列表展示使用 `react-infinite-scroll-component`

更新：

- create / update / delete 都在 `use-memo-mutations.ts`
- 成功后统一调用 `invalidateWorkspace()`
- `invalidateWorkspace()` 会同时失效 `stats`、`tagTree` 和所有 memo query

这套流程仍然简单直接，但 invalidation 粒度偏粗的问题没有变化。

### 8.3 筛选条件

`useWorkspaceFilters()` 当前仍负责：

- 搜索词 `120ms` debounce
- 标签筛选
- 日期筛选模式切换：`day | month | year`
- 生成 `memoSearch` 查询对象
- 生成筛选文案 `dateLabel`
- 生成热力图联动用的 `activeHeatmapDate`

这部分结构仍然合理，适合在重构时继续保留为领域 hook。

## 9. 样式与设计系统现状

当前样式系统仍然由这几组文件组成：

- `tokens.css`
- `base.css`
- `layout.css`
- `utilities.css`
- `prose.css`
- `tiptap.css`
- `interaction.css`
- `components.css`
- `home.css`

整体特点没有本质变化：

- 使用 CSS variables + Tailwind 语义色
- 没有 CSS Modules
- 大量组件直接写 Tailwind class
- Markdown / TipTap 视觉规则集中在全局样式
- 首页视觉与工作台视觉已经形成较统一的暖色调体系

这一块是当前项目相对成熟的部分，后续重构应尽量保留它的稳定性。

## 10. 重构前先确定的 UI 设计规范

这一节不是“现状描述”，而是**重构时必须遵守的约束**。后续所有 UI 重构、组件抽象和交互统一，都应以这些规则为准；如果现有代码不符合，则应在重构过程中顺手纠正，而不是继续保留旧分叉。

### 10.1 覆盖类型与设备映射

先定义几类常见覆盖层：

- `Dialog`：需要中断当前流程、承载表单或确认动作的模态层
- `Bottom Sheet`：移动端承载表单、创建、编辑、筛选等任务型内容的主形态
- `Side Sheet / Drawer`：移动端导航、侧栏或上下文面板
- `Popover / Dropdown Menu`：轻量菜单、轻量选择器、依附触发器的小面板

统一规则：

- 电脑端所有任务型 `Dialog`，在移动端统一切换为 `Bottom Sheet`
- 电脑端侧边栏/抽屉型面板，在移动端继续使用 `Sheet/Drawer`，不强行改成 bottom sheet
- 电脑端的轻量菜单，在移动端仍保持弹出式菜单，不改造成 action sheet
- 只有在内容包含输入、长列表、明显编辑任务，且需要更大操作空间时，才允许移动端使用 `Bottom Sheet`

换句话说：

- `Dialog <-> Bottom Sheet` 是任务型覆盖层的统一映射
- `Menu/Popover <-> Menu/Popover` 是轻量交互的统一映射
- `Sidebar <-> Drawer` 是导航型覆盖层的统一映射

### 10.2 移动端 Bottom Sheet 规范

所有带输入或按钮的移动端 bottom sheet，必须满足：

- 使用统一的 `ResponsiveBottomSheet` 能力，而不是手写 `Sheet side=\"bottom\"`
- 适配软键盘，输入框、CTA、底部操作区都不能被软键盘遮挡
- bottom sheet 背景色必须延伸到软键盘顶部以下，不能在面板与软键盘之间留下空白缝隙
- 必须包含安全区底部内边距
- 内容滚动应发生在 sheet 内部，不允许靠页面整体滚动去“躲开键盘”
- 表单类 sheet 的标题、关闭路径和提交路径必须清晰可见

当前项目已经有可复用基础：

- `src/shared/ui/responsive-sheet-content.tsx`
- `src/shared/hooks/use-keyboard-avoidance.ts`

后续应把这套能力视为移动端任务型覆盖层的唯一标准实现。

### 10.3 菜单与轻量选择器规范

菜单类交互需要区分“轻量菜单”和“任务型选择器”：

- 轻量菜单：操作数少、无需输入、无需大面积阅读
- 任务型选择器：需要输入、搜索、滚动树、复杂选择

统一规则：

- 轻量菜单在桌面和移动端都保持为锚定式弹出菜单
- 任务型选择器如果含输入/长列表，可在移动端升级为 bottom sheet
- 所有菜单项 hover / active / destructive 状态必须使用共享样式，而不是每个组件各写一套

当前可以复用的基础样式：

- `popupSurfaceVariants`
- `popupMenuItemVariants`
- `popupListItemVariants`

### 10.4 可点击组件状态规范

所有可点击组件必须同时考虑：

- 默认态
- hover 态
- focus-visible 态
- active / selected 态
- disabled / loading 态

桌面端要求：

- 所有按钮和可点击行项必须有 hover 样式
- 同类按钮的 hover 反馈必须统一
- 同类列表项的 hover 反馈必须统一

移动端要求：

- 不依赖 hover 才能发现关键操作
- hover-only 的辅助按钮在触屏设备必须默认可见
- 粗指针场景下最小点击尺寸不小于 `44x44`

### 10.5 Hover 与“自动隐藏操作”规范

允许在桌面端对次级操作做 hover reveal，但必须遵守：

- 不能把关键路径操作藏在 hover 下
- 触屏设备上这些按钮必须直接显示
- hover reveal 只适用于“附属操作”，不适用于核心操作

当前项目里 `.hover-reveal-target` + `@media (hover: none)` 已经提供了较好的基础模式，后续应继续沿用，而不是各自手写显隐逻辑。

### 10.6 主题适配规范

所有新旧 UI 都必须同时满足亮色和暗色主题适配：

- 优先使用语义 token：`background`、`panel`、`panel-soft`、`foreground`、`muted`、`border`、`primary`、`destructive`
- 避免直接写死 `black` / `white` / 亮色背景上的固定文本色
- 允许为阴影、遮罩、极少数高光使用原始 RGBA，但必须确认亮暗主题下都成立
- 所有 hover / focus / selected / destructive 状态都必须在亮暗主题下保持足够对比度

### 10.7 输入组件规范

输入框、文本域、带输入的组合组件需要遵守：

- 统一高度、圆角、边框、聚焦 ring 风格
- 输入容器和输入本体的分工要清晰，不允许为了局部效果大面积关闭 focus 态而无替代方案
- 在移动端 bottom sheet 中使用时，默认假设会弹软键盘
- 按钮、清除按钮、辅助说明不能挤压输入区到不可用

### 10.8 表面层级与圆角规范

目前项目已经形成一套较稳定的表面语义，重构时应保持：

- 页面主壳：大圆角、弱边框、半透明 panel
- 卡片/内容块：中大圆角、轻边框、较浅背景
- Dialog / Sheet：更强的 panel 感与更明确的边界
- Chip / Tag / Toolbar 按钮：圆角 pill 形态

新组件不应该随意发明新的圆角层级和表面风格，优先落回现有语义表面。

### 10.9 动效与降级规范

所有新增交互动效需遵守：

- 优先复用 `shared/motion/presets.ts`
- CSS 过渡优先复用 `transition-interactive*` 与 `transition-surface`
- 必须适配 `prefers-reduced-motion`
- 动效服务于层级变化、状态切换和空间过渡，不做装饰性堆砌

### 10.10 无障碍与语义规范

所有覆盖层和交互组件应满足：

- `Dialog` / `Sheet` 必须提供标题，必要时用 `sr-only`
- 需要时补描述文案
- 关闭路径明确，Esc / 点击遮罩 / 显式按钮逻辑一致
- 菜单、树、chip、图标按钮要有可理解的 `aria-label`
- 键盘可达性至少覆盖核心流程

## 11. 当前已知不符合上述规范的地方

以下是当前源码里已经能明确指出的偏差项，建议在重构过程中一并修正：

### 11.1 移动端轻量菜单被改成了 bottom sheet

当前 [responsive-action-menu.tsx](/Users/jwj/workspace/weimo/weimo-react/src/shared/ui/responsive-action-menu.tsx) 在 `useSheet=true` 时，会把操作菜单渲染为底部 `Sheet`。

如果采用本节确定的新规范，这里就不再合规，因为：

- 它属于轻量操作菜单
- 没有输入需求
- 没有必要升级为 bottom sheet

重构建议：

- 让轻量 action menu 在移动端也保持弹出式菜单
- bottom sheet 只留给真正的任务型交互

### 11.2 部分桌面 Dialog 没有做移动端 bottom sheet 映射

当前至少有两处仍是“所有设备都用 `Dialog`”：

- [memo-card.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/memos/components/memo-card.tsx) 中的“删除笔记”确认框
- [tag-tree.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/tags/components/tag-tree.tsx) 中的“编辑标签名称”弹窗

这两处都应按新规范处理：

- 桌面继续使用 `Dialog`
- 移动端改为 `ResponsiveBottomSheet`
- 对带输入的标签重命名流程，还要确保软键盘适配

### 11.3 可点击组件的 hover 样式仍存在手写漂移

当前很多按钮和列表项已经能复用 `Button` 或 `popup*` 样式，但仍有较多业务组件在各自手写 hover 方案，例如：

- [tag-tree.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/tags/components/tag-tree.tsx)
- [tag-picker-tree.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/tags/components/tag-picker-tree.tsx)
- [memo-tag-bar.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/memos/components/memo-tag-bar.tsx)
- [workspace-sidebar.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/sidebar/components/workspace-sidebar.tsx)
- [active-filter-chips.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/filters/components/active-filter-chips.tsx)

这会导致：

- 同类交互反馈不完全一致
- hover / selected / muted 态语义容易漂移
- 亮暗主题下的细节维护成本变高

重构建议：

- 把“树节点行项”“chip 行为”“侧栏导航项”“轻量操作按钮”各自收敛成共享变体

### 11.4 个别组件仍依赖业务内联样式决定输入容器焦点表现

例如 [memo-filter-bar.tsx](/Users/jwj/workspace/weimo/weimo-react/src/features/workspace/filters/components/memo-filter-bar.tsx) 中的搜索容器，会通过局部组合样式把输入框的默认 `focus-visible` 行为改写为容器级表现。

这不一定错误，但后续需要统一规则：

- 是输入框自己负责 ring
- 还是组合容器负责 ring

二者只能保留一个主要视觉来源，避免每个业务区都自己拼一套。

### 11.5 原始颜色仍零散存在

当前项目大部分颜色已走 token，但仍可见一些原始颜色表达，例如：

- `hover:bg-black/5 dark:hover:bg-white/5`
- 各类 box-shadow / inset shadow 的手写 RGBA

这些不一定立刻要删除，但后续应遵守：

- 普通交互态优先走 token
- 原始颜色只保留在遮罩、阴影、极少数特效场景

## 12. 当前健康度

### 12.1 `type-check` 当前为绿色

实际执行：

```bash
pnpm --dir weimo-react type-check
```

结果：通过。

这意味着：

- 当前已经具备最基本的 TypeScript 健康基线
- 下一步可以把注意力更多放在结构拆分和职责收敛上
- 后续重构中，至少应保证 `type-check` 持续保持绿色

### 12.2 自动化基线仍然薄弱

当前仍未发现：

- 单元测试
- 组件测试
- 集成测试
- `lint` 脚本

所以虽然 `type-check` 已经修绿，但项目的回归保护仍然偏弱。

### 12.3 文档仍有漂移风险

已确认的旧结论包括：

- `/login` 和 `/register` 页面仍被旧文档写作存在
- 编辑器标签补全仍被旧文档写作核心复杂模块
- 旧 auth flow 仍被描述为独立路由页跳转

这些都已经不再符合当前代码。

## 13. 当前复杂度热点

按当前文件行数与职责耦合情况，最值得关注的热点如下：

| 文件 | 行数 | 当前复杂度来源 |
| --- | ---: | --- |
| `src/features/workspace/tags/components/tag-tree.tsx` | 347 | 递归树、选中态、展开、菜单、重命名弹窗集中在一个组件 |
| `src/features/workspace/filters/components/memo-filter-bar.tsx` | 336 | 顶栏、搜索、日期筛选、移动端弹层行为耦合 |
| `src/features/workspace/memos/components/memo-card.tsx` | 332 | 展示、编辑、删除、桌面/移动双交互模式混合 |
| `src/features/workspace/memos/components/memo-tag-bar.tsx` | 222 | 标签展示、添加、替换、弹层、视图切换共存 |
| `src/features/editor/hooks/use-editor-instance.ts` | 209 | TipTap 生命周期、focus、expanded、保存联动仍较重 |
| `src/shared/motion/presets.ts` | 208 | 全局动效预设集中 |
| `src/features/workspace/tags/components/tag-picker-tree.tsx` | 199 | 树/list 双模式与排除逻辑并存 |
| `src/features/workspace/memos/components/memo-composer.tsx` | 199 | 新建逻辑、TagBar、编辑器接入耦合 |
| `src/features/workspace/page/workspace-page-feature.tsx` | 196 | 页面装配与弹层编排较重 |

和上一版相比，**编辑器补全相关文件已经不再是复杂度来源**，复杂度热点几乎全部收缩到 `workspace` 域。

## 14. 当前重构风险清单

### 14.1 `workspace` 仍然过重

虽然类型错误已清理，但 `workspace` 仍然是：

- 文件数最多的业务域
- 大组件最集中的区域
- 页面编排层最重的区域

这说明后续重构第一优先级仍然应该放在工作台，而不是编辑器。

### 14.2 UI 规范如果不先定下来，组件重构会继续分叉

现在最容易出现的问题不是“不会写组件”，而是：

- 同类覆盖层在不同模块用不同设备映射
- 同类按钮和列表项 hover 方案各写一套
- 移动端菜单与任务面板边界不清
- 带输入的弹层未必都自动继承键盘适配能力

如果这些规则不先写死，越重构越容易制造新的分叉。

### 14.3 认证入口已经迁移，但配套清理尚未完全完成

当前 auth 已从“独立路由页”改为“首页弹层”，但仍有一些伴随现象值得注意：

- `safe-redirect.ts` 仍保留但未被使用
- auth 相关组件仍然很多，只是载体从 page 变成了 dialog
- 首页承担了额外 auth flow orchestration 职责

这不是问题本身，但说明 auth 域正处于重构过渡后的稳定期，需要补一次文档和边界收口。

### 14.4 编辑器复杂度下降，但还未彻底轻量化

标签补全删除后，编辑器明显简化了；但 `use-editor-instance.ts` 仍然同时处理：

- TipTap 初始化
- focus / expanded / empty state
- markdown 同步
- 保存交互

如果后续还要继续演进编辑器，仍建议把“实例管理”和“UI 状态管理”进一步拆开。

### 14.5 缺少测试与 lint

`type-check` 通过只是基础条件，不足以覆盖：

- 行为回归
- 复杂筛选与编辑流程回归
- 认证对话框切换与跳转回归
- UI 规范收敛过程中的视觉和交互回归

## 15. 建议的重构切入顺序

### 阶段 0：保持绿色基线并补 UI 规范基线

当前已具备的基线：

- `type-check` 通过

建议立刻补上的基线：

- 增加 `lint`
- 给 `date-filter.ts`、`memo-mapper.ts` 这类纯逻辑补第一批测试
- 给 auth dialog 与 workspace 基本路径补轻量回归验证
- 先按第 10 节写定覆盖层、菜单、hover、主题的统一规则

### 阶段 1：先修 UI 规范层面的明显偏差

建议优先处理：

1. `ResponsiveActionMenu` 的移动端呈现方式
2. `memo-card.tsx` 的删除确认移动端映射
3. `tag-tree.tsx` 的重命名移动端映射与键盘适配
4. 手写 hover/list item/chip 样式的第一轮收敛

这是一次风险低、但收益很高的统一动作。

### 阶段 2：收紧首页与 auth 边界

建议先明确：

- 首页是否长期承担认证入口
- `AuthDialog` 是否继续留在 `home` 页面内编排
- `safe-redirect.ts` 这类旧路由时代遗留是否需要删除

### 阶段 3：优先拆 `workspace`

建议优先处理这些组件：

1. `memo-card.tsx`
2. `memo-filter-bar.tsx`
3. `tag-tree.tsx`
4. `memo-tag-bar.tsx`
5. `memo-composer.tsx`

拆分原则仍然建议是：

- 先抽行为 hook
- 再抽无状态视图组件
- 最后再调整目录与命名

### 阶段 4：整理编辑器域

虽然补全已删除，但编辑器仍适合做一次轻量整理：

- 收紧 `useWeimoEditor()` 的职责
- 明确 editor state 与外部 props 的边界
- 判断是否还需要进一步减少 `MarkdownEditor` 的 props surface

### 阶段 5：统一数据访问与 invalidation 策略

后续可考虑：

- 减少广泛 `invalidateQueries()`
- 收窄 `invalidateWorkspace()` 的影响范围
- 统一 auth-aware query 的启用条件

## 16. 对下一步重构的建议结论

如果只给一个务实结论，当前最适合的顺序是：

1. 先把 UI 规范写死，并先修最明显的不符合项
2. 再补最小回归保障，而不是继续只靠 `type-check`
3. 然后做 auth/home 边界清理
4. 最后把主要精力投到 `workspace` 域的大组件拆分

当前项目并不是需要推倒重来。相反，它已经完成了两步重要收敛：

- auth 从路由页切到统一入口弹层
- editor 从复杂补全子系统收缩回统一编辑器组件

接下来最值得做的，是把“覆盖层规范、交互状态规范、主题规范”先统一，再顺着这个方向把 `workspace` 做成职责更稳定的子系统。
