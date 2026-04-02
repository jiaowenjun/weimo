# weimo-react UI 规范

> 基于 2026-04-02 最新源码整理。本文档既是当前 UI 规则，也是下一轮 UI 收口的约束清单。

## 1. 当前 UI 现状

当前可以明确的判断是：

- 响应式覆盖层已经稳定，重点不再是“到底该用哪种弹层”
- 组合输入壳层已经稳定开始统一到 [`InputShell`](../src/shared/ui/input-shell.tsx)
- 第二轮 UI 拆分已经继续推进，`memo-card`、标签选择器树和日期筛选都不再是未拆开的单体热点
- [`SegmentedControl`](../src/shared/ui/segmented-control.tsx) 已经落地，日期筛选和标签视图切换不再各自维护一套 segmented 语义
- 当前 UI 最需要继续收敛的，不是结构大方向，而是共享交互变体、筛选 chip 语义和桌面 / 触控关键流程回归

## 2. 响应式覆盖层规范

当前项目已经形成 5 个明确的覆盖层入口：

| 场景 | 当前标准实现 | 说明 |
| --- | --- | --- |
| 任务型对话框 | [`ResponsiveDialog`](../src/shared/ui/responsive-dialog.tsx) | 桌面端 `Dialog`，触控端 `Bottom Sheet` |
| 自定义任务型弹层 | [`ResponsiveModalSurface`](../src/shared/ui/responsive-modal-surface.tsx) | 对“桌面对话框 / 触控 bottom sheet”做底层统一 |
| 编辑器型任务弹层 | [`ResponsiveEditorOverlay`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx) | 基于 `ResponsiveModalSurface`，隐藏默认头部与关闭按钮，供编辑器内容自己接管操作区 |
| 锚定式选择器 / 表单 | [`ResponsiveAnchoredSurface`](../src/shared/ui/responsive-anchored-surface.tsx) | 桌面端 `Popover`，触控端 `Bottom Sheet` |
| 轻量操作菜单 | [`ResponsiveActionMenu`](../src/shared/ui/responsive-action-menu.tsx) | 桌面与触控端都保持 `DropdownMenu` 语义 |

统一规则：

- 需要明确标题、描述、提交或取消路径的任务型内容，优先使用 `ResponsiveDialog` 或 `ResponsiveModalSurface`
- 富文本、长文本或需要自带头部操作区的任务型内容，优先使用 `ResponsiveEditorOverlay`
- 依附触发器、但在移动端需要更大操作空间的选择器，优先使用 `ResponsiveAnchoredSurface`
- 操作数少、无需输入、无需长列表阅读的轻量菜单，统一使用 `ResponsiveActionMenu`
- 导航型侧栏不属于任务型对话框，继续使用 `Sheet` / `Drawer`

## 3. 设备映射与 Bottom Sheet 标准

统一设备映射：

- 桌面端任务型内容用 `Dialog`
- 触控端任务型内容映射为 `Bottom Sheet`
- 桌面端锚定式内容保持 `Popover`
- 触控端锚定式内容如涉及输入、长列表或复杂选择，可升级为 `Bottom Sheet`
- 轻量菜单在桌面和触控端都保持菜单语义，不要重新改成 action sheet

所有触控端任务型 `Bottom Sheet` 必须满足：

- 统一基于 [`ResponsiveBottomSheet`](../src/shared/ui/responsive-sheet-content.tsx)
- 使用 `visualViewport` 键盘规避能力
- 面板背景延伸到软键盘上沿，不在面板与软键盘之间留白
- 包含安全区底部内边距
- 内容滚动发生在 sheet 内部，而不是依赖页面整体滚动
- 标题、关闭路径和提交路径清晰

## 4. 交互、表面与输入规范

### 4.1 交互状态

所有可点击组件都必须同时考虑：

- 默认态
- hover 态
- focus-visible 态
- active / selected 态
- disabled / loading 态

当前共享变体优先级：

- `smallIconButtonVariants`
- `inlineIconButtonVariants`
- `pillButtonVariants`
- `segmentedControlItemVariants`
- `tagListItemVariants`
- `workspaceSidebarNavItemVariants`

规范要求：

- 同类按钮与行项优先在共享变体上扩展，不要在业务组件里重复拼状态 class
- 触控设备不能依赖 hover 才暴露关键操作
- 粗指针场景下最小点击目标不低于 `44x44`

### 4.2 主题与表面

所有新旧 UI 都必须同时满足亮色和暗色主题。

颜色规则：

- 优先使用语义 token：`background`、`panel`、`panel-soft`、`foreground`、`muted`、`border`、`primary`、`destructive`
- 普通交互态优先使用 token，不要直接写死 `black`、`white`
- 原始 RGBA 只保留在遮罩、阴影、极少数高光细节场景

表面规则：

- 页面主壳：大圆角、弱边框、半透明 panel
- 卡片 / 内容块：中大圆角、轻边框、较浅背景
- Dialog / Sheet：更强的 panel 感与更明确边界
- Chip / Tag / Toolbar 按钮：圆角 pill 形态

不要随意发明新的圆角等级与表面风格。

### 4.3 输入与组合输入

输入框、文本域、带输入的组合组件需要遵守：

- 优先使用共享 `Input` / `Textarea`
- 带前缀图标、尾部动作或容器 ring 的组合输入，优先复用 [`InputShell`](../src/shared/ui/input-shell.tsx)
- 同一类组合输入尽量复用共享 shell，而不是每个业务区重新手写
- 在触控端弹层中使用时，默认假设会弹软键盘

二选一规则必须明确：

- 要么输入框自己负责 ring
- 要么组合容器负责 ring

不要两个都做，也不要两个都弱化到几乎不可见。

## 5. 当前已稳定的部分

以下内容已经落地，不应再作为下一阶段的主问题重复处理：

- [`auth-dialog.tsx`](../src/features/auth/components/auth-dialog.tsx)、[`memo-delete-dialog.tsx`](../src/features/workspace/memos/components/memo-delete-dialog.tsx)、[`tag-rename-dialog.tsx`](../src/features/workspace/tags/components/tag-rename-dialog.tsx) 已统一走任务型响应式弹层
- [`memo-tag-picker-overlay.tsx`](../src/features/workspace/memos/components/memo-tag-picker-overlay.tsx) 已通过 [`ResponsiveAnchoredSurface`](../src/shared/ui/responsive-anchored-surface.tsx) 统一桌面与触控选择器
- [`memo-composer-overlay.tsx`](../src/features/workspace/memos/components/memo-composer-overlay.tsx) 和 [`memo-card-editor.tsx`](../src/features/workspace/memos/components/memo-card-editor.tsx) 已复用 [`ResponsiveEditorOverlay`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)
- [`memo-search-field.tsx`](../src/features/workspace/filters/components/memo-search-field.tsx) 与 [`memo-tag-picker-content.tsx`](../src/features/workspace/memos/components/memo-tag-picker-content.tsx) 已开始统一到 `InputShell`
- [`segmented-control.tsx`](../src/shared/ui/segmented-control.tsx) 已统一日期筛选和标签视图切换的 segmented 模式
- `memo-card` 的显示壳和编辑壳已经继续拆开，行为层下沉到了 [`use-memo-card-state.ts`](../src/features/workspace/memos/hooks/use-memo-card-state.ts)
- 标签选择器已经进一步拆成 [`tag-picker-tree.tsx`](../src/features/workspace/tags/components/tag-picker-tree.tsx)、[`tag-picker-node.tsx`](../src/features/workspace/tags/components/tag-picker-node.tsx)、[`tag-picker-list.tsx`](../src/features/workspace/tags/components/tag-picker-list.tsx)
- 日期筛选面板已经进一步拆成 [`memo-date-filter-panel.tsx`](../src/features/workspace/filters/components/memo-date-filter-panel.tsx)、[`memo-date-filter-input.tsx`](../src/features/workspace/filters/components/memo-date-filter-input.tsx)、[`memo-date-filter-quick-actions.tsx`](../src/features/workspace/filters/components/memo-date-filter-quick-actions.tsx)

## 6. 当前仍需收敛的问题

| 问题 | 当前表现 | 后续方向 |
| --- | --- | --- |
| 交互变体仍分散 | 交互语义仍分布在 [`interactive-styles.ts`](../src/shared/ui/interactive-styles.ts)、[`tag-item-styles.ts`](../src/features/workspace/tags/components/tag-item-styles.ts)、[`workspace-ui-styles.ts`](../src/features/workspace/workspace-ui-styles.ts) 以及局部面板实现中 | 继续把树节点行项、侧栏导航项、筛选 chip、segmented control 收紧到更清晰的共享变体族 |
| 筛选 chip 与局部行项仍偏本地实现 | segmented 已统一，但 active filter chips、memo tag chips、树节点行项等仍各自维护视觉语义 | 继续提炼更统一的 chip / 行项模式，减少业务区重复实现 |
| 原始 RGBA 与局部表面写法仍零散存在 | 例如 [`tag-rename-dialog.tsx`](../src/features/workspace/tags/components/tag-rename-dialog.tsx) 和 [`input-shell.tsx`](../src/shared/ui/input-shell.tsx) 里仍有少量局部细节写法 | 普通交互态优先走 token，保留必要阴影和遮罩细节即可 |
| 桌面 / 触控工作流回归仍偏薄 | 当前测试已提升到 `17/46`，但仍主要守住 hook / 组件级行为 | 为筛选、编辑、删除、标签选择和覆盖层切换补关键路径测试 |

## 7. 下一步 UI 重构任务

1. 继续收紧共享交互变体与表面 token，减少业务文件里的局部状态样式
2. 在 [`SegmentedControl`](../src/shared/ui/segmented-control.tsx) 之外继续提炼共享的筛选 chip / 行项模式
3. 保持 `ResponsiveDialog`、`ResponsiveAnchoredSurface`、`ResponsiveEditorOverlay` 作为唯一标准入口，不再新增平行实现
4. 为桌面 / 触控两套关键流程补回归测试，避免 UI 收口时引入分支回退

## 8. 不应继续做的事

- 不要重新引入“桌面一套、移动一套”的重复实现树
- 不要把关键操作藏到仅 hover 可见的交互里
- 不要在业务组件里发明新的圆角、阴影和表面层级
