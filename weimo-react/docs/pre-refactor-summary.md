# weimo-react 重构现状总览

> 基于 2026-04-01 最新源码与当日验证结果整理。本文档只回答三件事：当前代码的现状、当前主要问题、下一步重构的主要任务。

## 1. 一句话结论

`weimo-react` 现在已经从“第一轮组件拆分”进入“第二轮职责收口”阶段：

- 路由、认证入口、响应式覆盖层和第一批工作台拆分已经稳定
- hydration 责任已经唯一化，`update / delete / rename tag` 也已经开始使用局部 cache 同步
- 当前复杂度的重心，已经从单个大组件转移到 `memo-cache.ts`、编辑器 hook 和工作流级回归测试

## 2. 当前代码现状

| 项目 | 现状 |
| --- | --- |
| 框架 | Next.js 16 App Router，主体仍以客户端组件和客户端数据流为主 |
| 当前页面 | `/`、`/me` |
| 认证入口 | 首页 [`AuthDialog`](../src/features/auth/components/auth-dialog.tsx)，无独立 `/login`、`/register` |
| 目录结构 | `app -> features -> shared / infra / styles` |
| 源码规模 | `164` 个 `src/**/*.ts(x)` 文件 |
| 客户端组件 | `103` 个 `"use client"` 文件 |
| 最大业务域 | `workspace` `81` 个文件 |
| 其它核心子域 | `auth` `18` 个文件，`editor` `14` 个文件 |
| 测试基线 | `15` 个测试文件、`42` 个测试用例；2026-04-01 当日 `type-check`、`lint`、`test` 通过 |

当前已经可以明确的事实：

- auth-aware query 的启用条件已经统一收敛到 [`useAuthQueryEnabled()`](../src/features/auth/hooks/use-auth-query-enabled.ts)
- hydration 责任现在只保留在 [`session.store.ts`](../src/features/auth/store/session.store.ts)，[`app-providers.tsx`](../src/shared/providers/app-providers.tsx) 不再兜底设置 `hydrated`
- 响应式覆盖层仍然稳定收敛在
  [`ResponsiveDialog`](../src/shared/ui/responsive-dialog.tsx)、
  [`ResponsiveAnchoredSurface`](../src/shared/ui/responsive-anchored-surface.tsx)、
  [`ResponsiveActionMenu`](../src/shared/ui/responsive-action-menu.tsx)、
  [`ResponsiveEditorOverlay`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)
- 第二轮拆分已经继续落地：
  [`use-memo-card-state.ts`](../src/features/workspace/memos/hooks/use-memo-card-state.ts)、
  [`tag-picker-node.tsx`](../src/features/workspace/tags/components/tag-picker-node.tsx)、
  [`tag-picker-list.tsx`](../src/features/workspace/tags/components/tag-picker-list.tsx)、
  [`memo-date-filter-input.tsx`](../src/features/workspace/filters/components/memo-date-filter-input.tsx)、
  [`memo-date-filter-quick-actions.tsx`](../src/features/workspace/filters/components/memo-date-filter-quick-actions.tsx)
- 编辑器 hook 也已经拆出 [`use-editor-expansion-state.ts`](../src/features/editor/hooks/use-editor-expansion-state.ts) 和 [`use-editor-toolbar-state.ts`](../src/features/editor/hooks/use-editor-toolbar-state.ts)

## 3. 当前主要问题

| 问题 | 当前表现 | 影响 |
| --- | --- | --- |
| create memo 仍走整面失效 | [`useCreateMemoMutation()`](../src/features/workspace/memos/query/use-memo-mutations.ts) 仍直接调用 [`invalidateWorkspace()`](../src/features/workspace/query/invalidate-workspace.ts) | 数据层策略不一致，create 的反馈和性能仍然比 update / delete 粗 |
| `memo-cache.ts` 已成为新的数据层热点 | [`memo-cache.ts`](../src/features/workspace/memos/query/memo-cache.ts) 现在承担 list/detail/batch cache 变换、过滤匹配和标签路径重映射 | 复杂度从 UI 容器转移到了 query/cache 层，后续继续加规则会更难维护 |
| 编辑器主 hook 仍是中心入口 | [`use-editor-instance.ts`](../src/features/editor/hooks/use-editor-instance.ts) 已变薄，但仍负责实例创建、focus、变更同步和保存入口 | 编辑器后续继续演进时，最容易重新把职责堆回一个 hook |
| 工作流级回归仍偏薄 | 当前测试已增至 `15/42`，但仍以 hook / 组件 / 装配层为主 | 还缺少“筛选 -> 编辑 -> 删除 -> 侧栏/统计联动”的完整保护网 |
| UI 语义仍有漂移 | 交互变体仍分散在 `interactive-styles.ts`、`tag-item-styles.ts`、`workspace-ui-styles.ts` 和局部面板里 | 同类按钮、segmented control、筛选 chip 的状态语义还没有完全统一 |

## 4. 下一步重构的主要任务

1. 完成 create memo 的局部 cache write-back，避免继续依赖整面 `invalidateWorkspace()`
2. 把 [`memo-cache.ts`](../src/features/workspace/memos/query/memo-cache.ts) 按 list/detail/batch/filter 规则继续拆开，降低数据层热点
3. 继续拆薄 [`useWeimoEditor()`](../src/features/editor/hooks/use-editor-instance.ts)，把实例生命周期、交互状态、保存入口进一步分离
4. 为工作台关键流程补工作流级回归，优先覆盖“筛选 -> 编辑 -> 删除 -> 侧栏/统计联动”和桌面 / 触控分支
5. 继续收紧共享交互变体、segmented control、筛选 chip 和局部表面 token，减少样式语义漂移

## 5. 暂时不应重新打开的议题

- 不要重新设计 `/login`、`/register` 路由，当前认证入口已经明确固定到首页
- 不要重新引入 provider 侧的 hydration 兜底，当前会话初始化已经唯一化
- 不要回头重做响应式覆盖层基础设施，当前更需要继续收口数据层和工作流测试

## 6. 文档导航

- [pre-refactor-summary.md](./pre-refactor-summary.md)：总览与结论
- [架构现状.md](./架构现状.md)：目录、链路、职责边界和当前架构问题
- [UI规范.md](./UI规范.md)：当前 UI 规则、已收敛项与剩余 UI 偏差
- [重构路线图.md](./重构路线图.md)：下一阶段任务、优先级与完成标准
