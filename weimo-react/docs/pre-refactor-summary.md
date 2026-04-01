# weimo-react 重构现状总览

> 基于 2026-04-01 当前源码整理。本文档只回答三件事：当前代码的现状、当前主要问题、下一步重构的主要任务。

## 1. 一句话结论

`weimo-react` 已经从“基础设施不稳”阶段进入“热点继续收口”阶段：

- 路由、认证入口、响应式覆盖层和第一批工作台拆分已经稳定
- 主要复杂度仍集中在 `workspace`、编辑器内部职责和数据失效策略
- 现阶段不需要推倒重来，更适合围绕现有结构继续压缩热点

## 2. 当前代码现状

| 项目 | 现状 |
| --- | --- |
| 框架 | Next.js 16 App Router，主体仍以客户端组件和客户端数据流为主 |
| 当前页面 | `/`、`/me` |
| 认证入口 | 首页 [`AuthDialog`](../src/features/auth/components/auth-dialog.tsx)，无独立 `/login`、`/register` |
| 目录结构 | `app -> features -> shared / infra / styles` |
| 源码规模 | `154` 个 `src/**/*.ts(x)` 文件 |
| 客户端组件 | `96` 个 `"use client"` 文件 |
| 最大业务域 | `workspace` `73` 个文件 |
| 其它核心子域 | `auth` `18` 个文件，`editor` `12` 个文件 |
| 测试基线 | `13` 个测试文件、`36` 个测试用例；2026-04-01 当日 `type-check`、`lint`、`test` 通过 |

当前已经可以明确的事实：

- auth-aware query 的启用条件已经统一收敛到 [`useAuthQueryEnabled()`](../src/features/auth/hooks/use-auth-query-enabled.ts)
- 响应式覆盖层已经形成稳定入口：
  [`ResponsiveDialog`](../src/shared/ui/responsive-dialog.tsx)、
  [`ResponsiveAnchoredSurface`](../src/shared/ui/responsive-anchored-surface.tsx)、
  [`ResponsiveActionMenu`](../src/shared/ui/responsive-action-menu.tsx)、
  [`ResponsiveEditorOverlay`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)
- 工作台第一轮拆分已经完成，`memo-card`、`tag-tree`、`memo-filter-bar`、`workspace-sidebar`、`memo-composer` 都不再是单文件全包
- 组合输入壳层已经开始统一到 [`InputShell`](../src/shared/ui/input-shell.tsx)

## 3. 当前主要问题

| 问题 | 当前表现 | 影响 |
| --- | --- | --- |
| hydration 责任重复 | [`session.store.ts`](../src/features/auth/store/session.store.ts) 和 [`app-providers.tsx`](../src/shared/providers/app-providers.tsx) 都会设置 `hydrated` | 会话初始化链路不够单一，后续维护容易继续分叉 |
| 数据失效策略偏粗 | [`invalidateWorkspace()`](../src/features/workspace/query/invalidate-workspace.ts) 虽支持 scope，但默认 mutation 仍一起失效 `memos / stats / tagTree` | 额外刷新过多，不利于局部回写和性能优化 |
| `workspace` 仍是复杂度中心 | [`memo-card.tsx`](../src/features/workspace/memos/components/memo-card.tsx)、[`tag-picker-tree.tsx`](../src/features/workspace/tags/components/tag-picker-tree.tsx)、[`memo-date-filter-panel.tsx`](../src/features/workspace/filters/components/memo-date-filter-panel.tsx) 仍承担较重编排 | UI 热点仍集中在同一子域，后续改动风险较高 |
| 编辑器 hook 仍偏厚 | [`use-editor-instance.ts`](../src/features/editor/hooks/use-editor-instance.ts) 仍集中实例生命周期、expanded state、toolbar state 和保存行为 | 编辑器继续演进时容易把更多职责重新堆回一个入口 |
| UI 语义仍有漂移 | 交互变体分散在 `interactive-styles.ts`、`tag-item-styles.ts`、`workspace-ui-styles.ts` | 同类 hover / selected / muted 语义仍有继续偏离的空间 |
| 回归覆盖仍偏薄 | 现有测试以组件和装配层为主，缺少跨侧栏 / 筛选 / 编辑 / 删除的工作流回归 | 不适合无保护地做较大步 UI 重构 |

## 4. 下一步重构的主要任务

1. 收窄 `workspace` 数据失效范围，并逐步引入局部 cache write-back
2. 继续拆薄 [`useWeimoEditor()`](../src/features/editor/hooks/use-editor-instance.ts)，把实例管理、交互状态、保存流程继续分开
3. 继续把 [`memo-card.tsx`](../src/features/workspace/memos/components/memo-card.tsx) 的 state / mutation 编排下沉到行为 hook
4. 简化 [`tag-picker-tree.tsx`](../src/features/workspace/tags/components/tag-picker-tree.tsx) 的树 / 列表双模式复杂度，并压缩 [`memo-date-filter-panel.tsx`](../src/features/workspace/filters/components/memo-date-filter-panel.tsx) 的分支结构
5. 收紧共享交互变体、表面 token 和组合输入规范，减少局部样式漂移
6. 补齐工作台关键流程的回归测试，优先覆盖“筛选 -> 编辑 -> 删除 -> 侧栏联动”和桌面 / 触控分支

## 5. 暂时不应重新打开的议题

- 不要重新设计 `/login`、`/register` 路由，当前认证入口已经明确固定到首页
- 不要重新讨论“该用 dialog 还是 sheet”这类基础规则，覆盖层抽象已经成型
- 不要把第一轮已完成的拆分再回卷成大文件，后续应在现有结构上继续收口

## 6. 文档导航

- [pre-refactor-summary.md](./pre-refactor-summary.md)：总览与结论
- [架构现状.md](./架构现状.md)：目录、链路、职责和架构问题
- [UI规范.md](./UI规范.md)：当前 UI 规则、剩余偏差和 UI 类重构重点
- [重构路线图.md](./重构路线图.md)：下一阶段任务、优先级与完成标准
