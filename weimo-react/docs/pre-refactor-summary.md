# weimo-react 重构现状总览

> 基于 2026-04-02 最新源码与当日验证结果整理。本文档只回答三件事：当前代码的现状、当前主要问题、下一步重构的主要任务。  
> 项目入口见 [`../README.md`](../README.md)，项目文档索引见 [`README.md`](./README.md)。

## 1. 一句话结论

`weimo-react` 现在已经从“第一轮组件拆分”进入“第二轮职责收口”阶段：

- 路由、认证入口、响应式覆盖层和第一批工作台拆分已经稳定
- hydration 责任已经唯一化，`create / update / delete memo` 与 `rename tag` 现在都已进入局部 memo cache 同步路径
- 当前复杂度的重心，已经从单个大组件继续转移到数据层 helper cluster、编辑器 hook 和工作流级回归测试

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
| 测试基线 | `17` 个测试文件、`46` 个测试用例；2026-04-02 当日 `type-check`、`lint`、`test` 通过 |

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
  [`use-memo-card-draft-state.ts`](../src/features/workspace/memos/hooks/use-memo-card-draft-state.ts)、
  [`memo-cache-list-data.ts`](../src/features/workspace/memos/query/memo-cache-list-data.ts)、
  [`tag-picker-tree.tsx`](../src/features/workspace/tags/components/tag-picker-tree.tsx)、
  [`tag-picker-list.tsx`](../src/features/workspace/tags/components/tag-picker-list.tsx)、
  [`memo-date-filter-input.tsx`](../src/features/workspace/filters/components/memo-date-filter-input.tsx)、
  [`memo-date-filter-quick-actions.tsx`](../src/features/workspace/filters/components/memo-date-filter-quick-actions.tsx)
- 编辑器 hook 也已经继续拆出
  [`use-editor-instance-actions.ts`](../src/features/editor/hooks/use-editor-instance-actions.ts)、
  [`use-editor-instance-callbacks.ts`](../src/features/editor/hooks/use-editor-instance-callbacks.ts)、
  [`use-editor-auto-focus.ts`](../src/features/editor/hooks/use-editor-auto-focus.ts)
- 共享 segmented 交互已经统一到 [`SegmentedControl`](../src/shared/ui/segmented-control.tsx)，并接入日期筛选与标签视图切换

## 3. 当前主要问题

| 问题 | 当前表现 | 影响 |
| --- | --- | --- |
| 数据层复杂度转成 helper cluster | [`memo-cache.ts`](../src/features/workspace/memos/query/memo-cache.ts) 已降到 `126` 行，但 list 变换集中在 [`memo-cache-list-data.ts`](../src/features/workspace/memos/query/memo-cache-list-data.ts) `149` 行 | create 路径已经收口，但后续再加 cache 规则时仍要防止 helper 再次膨胀 |
| 编辑器主 hook 仍是中心入口 | [`use-editor-instance.ts`](../src/features/editor/hooks/use-editor-instance.ts) 已拆出 actions / callbacks / auto-focus，但仍负责实例装配与主状态汇聚 | 编辑器后续继续演进时，最容易重新把职责堆回一个 hook |
| 工作流级回归仍偏薄 | 当前测试已增至 `17/46`，新增 create mutation 与 segmented control 回归，但仍以 hook / 组件 / 装配层为主 | 还缺少“筛选 -> 编辑 -> 删除 -> 侧栏/统计联动”的完整保护网 |
| UI 语义仍有漂移 | segmented control 已统一，但交互变体仍分散在 `interactive-styles.ts`、`tag-item-styles.ts`、`workspace-ui-styles.ts` 和局部面板里 | 同类 chip、行项和局部表面的状态语义还没有完全统一 |

## 4. 下一步重构的主要任务

1. 继续约束 memo cache helper cluster，避免 [`memo-cache-list-data.ts`](../src/features/workspace/memos/query/memo-cache-list-data.ts) 演化成新的复杂度中心
2. 继续拆薄 [`useWeimoEditor()`](../src/features/editor/hooks/use-editor-instance.ts)，把实例装配、保存入口和 imperative 能力继续压薄
3. 为工作台关键流程补工作流级回归，优先覆盖“筛选 -> 编辑 -> 删除 -> 侧栏/统计联动”和桌面 / 触控分支
4. 继续收紧共享交互变体、筛选 chip 和局部表面 token，减少样式语义漂移

## 5. 暂时不应重新打开的议题

- 不要重新设计 `/login`、`/register` 路由，当前认证入口已经明确固定到首页
- 不要重新引入 provider 侧的 hydration 兜底，当前会话初始化已经唯一化
- 不要回头重做响应式覆盖层基础设施，当前更需要继续收口数据层和工作流测试

## 6. 文档导航

- [pre-refactor-summary.md](./pre-refactor-summary.md)：总览与结论
- [架构现状.md](./架构现状.md)：目录、链路、职责边界和当前架构问题
- [UI规范.md](./UI规范.md)：当前 UI 规则、已收敛项与剩余 UI 偏差
- [重构路线图.md](./重构路线图.md)：下一阶段任务、优先级与完成标准
