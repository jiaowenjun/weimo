# weimo-react UI 规范

> 从 `pre-refactor-summary.md` 抽离。  
> 本文档不是“现状描述”，而是重构过程中必须遵守的 UI 约束与验收清单。

## 1. 使用方式

- 后续所有 UI 重构、组件抽象和交互统一，都应以本文档为准
- 如果现有代码不符合本文档规则，应在重构过程中顺手纠正，而不是继续保留旧分叉
- 本文档同时记录当前已知偏差项，方便在重构时逐项收敛

## 2. 覆盖类型与设备映射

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

## 3. 移动端 Bottom Sheet 规范

所有带输入或按钮的移动端 bottom sheet，必须满足：

- 使用统一的 `ResponsiveBottomSheet` 能力，而不是手写 `Sheet side="bottom"`
- 适配软键盘，输入框、CTA、底部操作区都不能被软键盘遮挡
- bottom sheet 背景色必须延伸到软键盘顶部以下，不能在面板与软键盘之间留下空白缝隙
- 必须包含安全区底部内边距
- 内容滚动应发生在 sheet 内部，不允许靠页面整体滚动去“躲开键盘”
- 表单类 sheet 的标题、关闭路径和提交路径必须清晰可见

当前项目已经有可复用基础：

- `src/shared/ui/responsive-sheet-content.tsx`
- `src/shared/hooks/use-keyboard-avoidance.ts`

后续应把这套能力视为移动端任务型覆盖层的唯一标准实现。

## 4. 菜单与轻量选择器规范

菜单类交互需要区分“轻量菜单”和“任务型选择器”：

- 轻量菜单：操作数少、无需输入、无需大面积阅读
- 任务型选择器：需要输入、搜索、滚动树、复杂选择

统一规则：

- 轻量菜单在桌面和移动端都保持为锚定式弹出菜单
- 任务型选择器如果含输入、长列表或复杂选择，可在移动端升级为 bottom sheet
- 所有菜单项 hover、active、destructive 状态必须使用共享样式，而不是每个组件各写一套

当前可以复用的基础样式：

- `popupSurfaceVariants`
- `popupMenuItemVariants`
- `popupListItemVariants`

## 5. 可点击组件状态规范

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

## 6. Hover 与自动隐藏操作规范

允许在桌面端对次级操作做 hover reveal，但必须遵守：

- 不能把关键路径操作藏在 hover 下
- 触屏设备上这些按钮必须直接显示
- hover reveal 只适用于附属操作，不适用于核心操作

当前项目里 `.hover-reveal-target` + `@media (hover: none)` 已经提供了较好的基础模式，后续应继续沿用，而不是各自手写显隐逻辑。

## 7. 主题适配规范

所有新旧 UI 都必须同时满足亮色和暗色主题适配：

- 优先使用语义 token：`background`、`panel`、`panel-soft`、`foreground`、`muted`、`border`、`primary`、`destructive`
- 避免直接写死 `black`、`white` 或亮色背景上的固定文本色
- 允许为阴影、遮罩、极少数高光使用原始 RGBA，但必须确认亮暗主题下都成立
- 所有 hover、focus、selected、destructive 状态都必须在亮暗主题下保持足够对比度

## 8. 输入组件规范

输入框、文本域、带输入的组合组件需要遵守：

- 统一高度、圆角、边框、聚焦 ring 风格
- 输入容器和输入本体的分工要清晰，不允许为了局部效果大面积关闭 focus 态而无替代方案
- 在移动端 bottom sheet 中使用时，默认假设会弹软键盘
- 按钮、清除按钮、辅助说明不能挤压输入区到不可用

## 9. 表面层级与圆角规范

目前项目已经形成一套较稳定的表面语义，重构时应保持：

- 页面主壳：大圆角、弱边框、半透明 panel
- 卡片/内容块：中大圆角、轻边框、较浅背景
- Dialog / Sheet：更强的 panel 感与更明确的边界
- Chip / Tag / Toolbar 按钮：圆角 pill 形态

新组件不应该随意发明新的圆角层级和表面风格，优先落回现有语义表面。

## 10. 动效与降级规范

所有新增交互动效需遵守：

- 优先复用 `shared/motion/presets.ts`
- CSS 过渡优先复用 `transition-interactive*` 与 `transition-surface`
- 必须适配 `prefers-reduced-motion`
- 动效服务于层级变化、状态切换和空间过渡，不做装饰性堆砌

## 11. 无障碍与语义规范

所有覆盖层和交互组件应满足：

- `Dialog` / `Sheet` 必须提供标题，必要时用 `sr-only`
- 需要时补描述文案
- 关闭路径明确，Esc、点击遮罩、显式按钮逻辑一致
- 菜单、树、chip、图标按钮要有可理解的 `aria-label`
- 键盘可达性至少覆盖核心流程

## 12. 当前已知不符合项

以下是当前源码里已经能明确指出的偏差项，建议在重构过程中一并修正。

### 12.1 移动端轻量菜单被改成了 bottom sheet

当前 [responsive-action-menu.tsx](./src/shared/ui/responsive-action-menu.tsx) 在 `useSheet=true` 时，会把操作菜单渲染为底部 `Sheet`。

如果采用本文确定的新规范，这里就不再合规，因为：

- 它属于轻量操作菜单
- 没有输入需求
- 没有必要升级为 bottom sheet

重构建议：

- 让轻量 action menu 在移动端也保持弹出式菜单
- bottom sheet 只留给真正的任务型交互

### 12.2 部分桌面 Dialog 没有做移动端 bottom sheet 映射

当前至少有两处仍是“所有设备都用 `Dialog`”：

- [memo-card.tsx](./src/features/workspace/memos/components/memo-card.tsx) 中的“删除笔记”确认框
- [tag-tree.tsx](./src/features/workspace/tags/components/tag-tree.tsx) 中的“编辑标签名称”弹窗

这两处都应按新规范处理：

- 桌面继续使用 `Dialog`
- 移动端改为 `ResponsiveBottomSheet`
- 对带输入的标签重命名流程，还要确保软键盘适配

### 12.3 可点击组件的 hover 样式仍存在手写漂移

当前很多按钮和列表项已经能复用 `Button` 或 `popup*` 样式，但仍有较多业务组件在各自手写 hover 方案，例如：

- [tag-tree.tsx](./src/features/workspace/tags/components/tag-tree.tsx)
- [tag-picker-tree.tsx](./src/features/workspace/tags/components/tag-picker-tree.tsx)
- [memo-tag-bar.tsx](./src/features/workspace/memos/components/memo-tag-bar.tsx)
- [workspace-sidebar.tsx](./src/features/workspace/sidebar/components/workspace-sidebar.tsx)
- [active-filter-chips.tsx](./src/features/workspace/filters/components/active-filter-chips.tsx)

这会导致：

- 同类交互反馈不完全一致
- hover、selected、muted 态语义容易漂移
- 亮暗主题下的细节维护成本变高

重构建议：

- 把树节点行项、chip 行为、侧栏导航项、轻量操作按钮各自收敛成共享变体

### 12.4 个别组件仍依赖业务内联样式决定输入容器焦点表现

例如 [memo-filter-bar.tsx](./src/features/workspace/filters/components/memo-filter-bar.tsx) 中的搜索容器，会通过局部组合样式把输入框的默认 `focus-visible` 行为改写为容器级表现。

这不一定错误，但后续需要统一规则：

- 是输入框自己负责 ring
- 还是组合容器负责 ring

二者只能保留一个主要视觉来源，避免每个业务区都自己拼一套。

### 12.5 原始颜色仍零散存在

当前项目大部分颜色已走 token，但仍可见一些原始颜色表达，例如：

- `hover:bg-black/5 dark:hover:bg-white/5`
- 各类 box-shadow / inset shadow 的手写 RGBA

这些不一定立刻要删除，但后续应遵守：

- 普通交互态优先走 token
- 原始颜色只保留在遮罩、阴影、极少数特效场景
