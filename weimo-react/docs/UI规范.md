# weimo-react UI 规范

> 基于 2026-04-01 当前源码整理。  
> 本文档不是“UI 现状描述”，而是继续演进 `weimo-react` 时应遵守的交互与视觉约束，同时记录当前仍需收敛的偏差项。

## 1. 使用方式

- 后续所有 UI 重构、组件抽象和交互统一，都应以本文档为准
- 如果现有代码不符合本文档规则，应在重构过程中顺手纠正，而不是继续复制旧分叉
- 当前文档中的源码链接都从 `docs/` 目录出发，因此统一使用 `../src/...`

## 2. 响应式覆盖层规范

当前项目已经形成 5 个明确的覆盖层入口：

| 场景 | 当前标准实现 | 说明 |
| --- | --- | --- |
| 任务型对话框 | `ResponsiveDialog` | 桌面端 `Dialog`，触控端 `Bottom Sheet` |
| 自定义任务型弹层 | `ResponsiveModalSurface` | 对“桌面对话框 / 触控 bottom sheet”做底层统一 |
| 编辑器型任务弹层 | `ResponsiveEditorOverlay` | 基于 `ResponsiveModalSurface`，隐藏默认头部与关闭按钮，供编辑器内容自己管理操作区 |
| 锚定式选择器 / 表单 | `ResponsiveAnchoredSurface` | 桌面端 `Popover`，触控端 `Bottom Sheet` |
| 轻量操作菜单 | `ResponsiveActionMenu` | 桌面与触控端都保持 `DropdownMenu` |

统一规则：

- 需要明确标题、描述、提交或取消路径的任务型内容，优先使用 `ResponsiveDialog` 或 `ResponsiveModalSurface`
- 富文本、长文本或需要自带头部操作区的任务型内容，优先使用 `ResponsiveEditorOverlay`
- 依附触发器、但在移动端需要更大操作空间的选择器，优先使用 `ResponsiveAnchoredSurface`
- 操作数少、无需输入、无需长列表阅读的轻量菜单，统一使用 `ResponsiveActionMenu`
- 导航型侧栏不属于任务型对话框，继续使用 `Sheet` / `Drawer` 形态

## 3. 设备映射规则

### 3.1 任务型内容

- 桌面端 `Dialog`，触控端映射为 `Bottom Sheet`
- 不要再手写“桌面 `Dialog` + 移动端另一套 `Sheet side="bottom"`”分支
- 统一通过 `ResponsiveModalSurface` / `ResponsiveDialog` 承接
- 如果内容本身需要自管标题、工具栏和底部操作区，则在其上层使用 `ResponsiveEditorOverlay`

### 3.2 锚定式内容

- 桌面端保持 `Popover`
- 触控端如果涉及输入、长列表或复杂选择，可升级为 `Bottom Sheet`
- 统一通过 `ResponsiveAnchoredSurface` 承接

### 3.3 轻量菜单

- 轻量菜单在桌面和触控端都保持菜单语义
- 不要把三点菜单、危险操作菜单这类轻量交互重新改回 action sheet

### 3.4 导航侧栏

- 桌面端使用固定侧栏
- 紧凑布局下使用 `Sheet side="left"` 承载导航
- 不要把导航型内容误归类到 bottom sheet

## 4. 移动端 Bottom Sheet 标准

所有触控端任务型 bottom sheet 必须满足：

- 统一基于 [`ResponsiveBottomSheet`](../src/shared/ui/responsive-sheet-content.tsx)
- 使用 `visualViewport` 键盘规避能力，输入区、CTA、底部操作区不能被软键盘遮挡
- 面板背景必须延伸到软键盘上沿，不在面板与软键盘之间留白
- 必须包含安全区底部内边距
- 内容滚动应发生在 sheet 内部，而不是依赖页面整体滚动
- 标题、关闭路径和提交路径必须清晰
- 编辑器型弹层也必须沿用这套键盘规避和内部滚动规则

## 5. 菜单与选择器规范

菜单类交互需要区分两种东西：

- 轻量菜单：少量动作、无需输入、无需复杂阅读
- 任务型选择器：需要输入、滚动树、较多项目或复杂选择

统一规则：

- 轻量菜单使用 `ResponsiveActionMenu` 或底层 `DropdownMenu`
- 任务型选择器使用 `ResponsiveAnchoredSurface`
- 共享菜单项样式优先走 `popupMenuItemVariants`、`popupSurfaceVariants`
- 不同业务区不要各自重写一套 hover / selected / destructive 菜单样式

## 6. 交互状态规范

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
- `tagListItemVariants`
- `workspaceSidebarNavItemVariants`

规范要求：

- 同类按钮与行项优先在共享变体上扩展，不要在业务组件里大量重复拼状态 class
- 触控设备不能依赖 hover 才暴露关键操作
- 粗指针场景下最小点击目标不低于 `44x44`

## 7. Hover Reveal 规范

允许在桌面端对次级操作做 hover reveal，但必须满足：

- 不能把关键路径操作藏在 hover 下
- 触控设备上需要直接可见
- hover reveal 只适用于附属操作，不适用于核心操作

当前已有较稳定的基础模式：

- `smallIconButtonVariants({ visibility: "reveal" })`
- `.hover-reveal-target`

后续继续沿用这一套，不要每个组件各写显隐逻辑。

## 8. 主题、表面与圆角规范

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

## 9. 输入与组合输入规范

输入框、文本域、带输入的组合组件需要遵守：

- 优先使用共享 `Input` / `Textarea`
- 如果必须使用“容器负责 ring、输入本体无边框”的组合输入，明确由容器承担焦点视觉
- 同一类组合输入尽量复用共享 shell class，而不是每个业务区重新手写
- 在触控端弹层中使用时，默认假设会弹软键盘

二选一规则必须明确：

- 要么输入框自己负责 ring
- 要么组合容器负责 ring

不要两个都做，也不要两个都弱化到几乎不可见。

## 10. 动效与降级规范

所有新增动效需遵守：

- 优先复用 `../src/shared/motion/presets.ts`
- CSS 过渡优先复用 `transition-interactive*` 与 `transition-surface`
- 必须适配 `prefers-reduced-motion`
- 动效服务于层级变化、状态切换与空间过渡，不做装饰性堆砌

## 11. 无障碍与语义规范

所有覆盖层和交互组件应满足：

- `Dialog` / `Sheet` 必须提供标题，必要时可用 `sr-only`
- 菜单、树、chip、图标按钮要有可理解的 `aria-label`
- 关闭路径明确，Esc、点击遮罩、显式按钮逻辑一致
- 键盘可达性至少覆盖核心流程

## 12. 当前已收敛项

以下问题在当前源码里已经收敛，不应再作为高优先级旧偏差继续记录：

### 12.1 轻量 action menu 已恢复为统一菜单语义

当前 [`responsive-action-menu.tsx`](../src/shared/ui/responsive-action-menu.tsx) 已统一基于 `DropdownMenu`，不再把移动端轻量操作菜单切成 bottom sheet。

### 12.2 认证、删除确认、标签重命名都已接入响应式任务型弹层

以下场景现在都已通过 `ResponsiveDialog` 接入“桌面对话框 / 触控 bottom sheet”统一映射：

- [`auth-dialog.tsx`](../src/features/auth/components/auth-dialog.tsx)
- [`memo-delete-dialog.tsx`](../src/features/workspace/memos/components/memo-delete-dialog.tsx)
- [`tag-tree.tsx`](../src/features/workspace/tags/components/tag-tree.tsx) 中的重命名流程

### 12.3 可编辑标签选择器已经有统一锚定式抽象

[`memo-tag-picker-overlay.tsx`](../src/features/workspace/memos/components/memo-tag-picker-overlay.tsx) 当前已经通过 [`responsive-anchored-surface.tsx`](../src/shared/ui/responsive-anchored-surface.tsx) 统一桌面 `Popover` 与触控 `Bottom Sheet`。

### 12.4 新建笔记已经有独立的编辑器型弹层壳

[`memo-composer-overlay.tsx`](../src/features/workspace/memos/components/memo-composer-overlay.tsx) 当前已经通过 [`responsive-editor-overlay.tsx`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx) 承接“新建笔记”弹层，不再由业务组件直接手写整套桌面 / 触控分支。

### 12.5 组合输入壳层已经开始统一到共享 `InputShell`

以下输入场景现在都已经通过 [`input-shell.tsx`](../src/shared/ui/input-shell.tsx) 复用统一的容器焦点视觉与表面样式：

- [`memo-search-field.tsx`](../src/features/workspace/filters/components/memo-search-field.tsx)
- [`memo-tag-picker-content.tsx`](../src/features/workspace/memos/components/memo-tag-picker-content.tsx)

后续新增的“前缀图标 + 输入框 + 尾部动作”组合输入，应继续沿用这一层。

### 12.6 标签树基础行项与重命名弹层已经拆开

[`tag-tree.tsx`](../src/features/workspace/tags/components/tag-tree.tsx) 当前已经把树节点行项、重命名弹层与共享节点展示分别拆到：

- [`tag-row.tsx`](../src/features/workspace/tags/components/tag-row.tsx)
- [`tag-tree-node.tsx`](../src/features/workspace/tags/components/tag-tree-node.tsx)
- [`tag-rename-dialog.tsx`](../src/features/workspace/tags/components/tag-rename-dialog.tsx)

## 13. 当前仍需收敛的偏差项

以下是当前源码中仍然值得继续收敛的部分。

### 13.1 交互变体仍分散在多个业务文件

当前交互样式虽然已有共享基础，但仍分散在：

- [`interactive-styles.ts`](../src/shared/ui/interactive-styles.ts)
- [`tag-item-styles.ts`](../src/features/workspace/tags/components/tag-item-styles.ts)
- [`workspace-ui-styles.ts`](../src/features/workspace/workspace-ui-styles.ts)

这不是错误，但意味着：

- 同类 hover / selected / muted 语义仍有漂移空间
- 维护亮暗主题与状态一致性的成本仍偏高

后续应继续把“树节点行项”“侧栏导航项”“筛选 chip”“组合输入壳层”收敛成更清晰的共享变体族。

### 13.2 原始 RGBA 和局部定制表面仍零散存在

当前仍可见少量手写 RGBA / inset shadow，例如：

- [`tag-rename-dialog.tsx`](../src/features/workspace/tags/components/tag-rename-dialog.tsx) 中重命名表单的图标容器
- [`input-shell.tsx`](../src/shared/ui/input-shell.tsx) 中组合输入的 inset shadow

这些不一定需要立刻删除，但后续应继续遵守：

- 普通交互态优先走 token
- 原始颜色尽量保留在阴影、遮罩和少量表面细节

### 13.3 `memo-card.tsx` 仍然承担较重的状态编排责任

[`memo-card.tsx`](../src/features/workspace/memos/components/memo-card.tsx) 已经拆开只读展示与编辑容器，但它当前仍同时负责：

- 编辑草稿 state
- 标签变更 state
- update / delete mutation
- inline / overlay 两种编辑模式切换

后续如果继续压缩工作台 UI 复杂度，更适合继续抽一层 `memo-card` 行为 hook。
