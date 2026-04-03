# weimo-react 移动端 UI 规范

> 适用于触控设备、粗指针、小视口与软键盘场景。请与 `[UI规范.md](./UI规范.md)` 一起阅读。

## 1. 适用范围

本文覆盖：

- 手机与窄视口触控设备
- 粗指针或无 hover 的交互环境
- 会弹出软键盘的输入、编辑与筛选流程
- 需要处理底部安全区、视口变化和纵向滚动的任务型弹层

## 2. 覆盖层映射

移动端统一采用“任务型内容优先 Bottom Sheet，轻量操作保持菜单语义”的原则。


| 场景          | 当前标准实现                                                                                                | 移动端承载方式                           |
| ----------- | ----------------------------------------------------------------------------------------------------- | --------------------------------- |
| 任务型对话框      | `[ResponsiveDialog](../src/shared/ui/responsive-dialog.tsx)`                                          | 映射为 `Bottom Sheet`                |
| 自定义任务型弹层    | `[ResponsiveModalSurface](../src/shared/ui/responsive-modal-surface.tsx)`                             | 统一走 `Bottom Sheet` 壳层             |
| 编辑器型任务弹层    | `[ResponsiveEditorOverlay](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)` | 走更适合长文本编辑的任务型 `Bottom Sheet`      |
| 锚定式选择器 / 表单 | `[ResponsiveAnchoredSurface](../src/shared/ui/responsive-anchored-surface.tsx)`                       | 涉及输入、长列表或复杂选择时，升级为 `Bottom Sheet` |
| 轻量操作菜单      | `[ResponsiveActionMenu](../src/shared/ui/responsive-action-menu.tsx)`                                 | 保持菜单语义，不统一改成 action sheet         |


统一规则：

- 触控设备上的任务型内容默认按 `Bottom Sheet` 设计，而不是沿用桌面小弹窗尺寸
- 输入、长列表、多步骤选择器优先给足垂直空间，避免把复杂流程塞进狭小浮层
- 轻量操作菜单仍然是菜单，不要为了“移动端统一”把所有东西都改成 action sheet
- 已经归入响应式壳层的场景，优先调整壳层与内容布局，不要改成新的页面分支
- **笔记编辑**：与桌面端一致，经卡片菜单「编辑」进入 [`ResponsiveEditorOverlay`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)（触控下为 Bottom Sheet 承载），无单独的「卡片内嵌编辑」分支

## 3. Bottom Sheet 标准

所有触控端任务型 `Bottom Sheet` 必须满足：

- 统一基于 `[ResponsiveBottomSheet](../src/shared/ui/responsive-sheet-content.tsx)`
- 使用 `visualViewport` 键盘规避能力
- 面板背景延伸到软键盘上沿，不在面板与软键盘之间留白
- 包含安全区底部内边距
- 内容滚动发生在 sheet 内部，而不是依赖页面整体滚动
- 标题、关闭路径和提交路径清晰

补充要求：

- 长内容优先保证滚动链路稳定，而不是让标题、操作区和输入框一起被页面滚走
- 删除、保存、确认等关键动作要么在头部，要么在稳定可见的底部操作区
- 长列表选择器进入 sheet 后，默认按“触控浏览 + 直接点选”设计，不依赖精细悬停

## 4. 触控交互规范

- 粗指针场景下最小点击目标不低于 `44x44`
- 关键操作不能只在 hover 时出现
- 行项、chip 和图标按钮的可点击区域要大于视觉图形本身，避免只剩一个很小的命中区
- 当前态、选中态、禁用态要靠颜色、边框、背景等显性样式表达，不要依赖悬停提示
- 触控端优先保证“容易点中”和“路径清楚”，不要为了追求密度牺牲可操作性

## 5. 输入、软键盘与滚动

- 在移动端弹层中使用输入组件时，默认假设会弹出软键盘
- 输入框、文本域和组合输入继续优先复用共享 `Input`、`Textarea` 和 `[InputShell](../src/shared/ui/input-shell.tsx)`
- 输入获得焦点后，要保证当前编辑上下文仍然可见，不能让用户只看到键盘和半截内容
- 软键盘弹出时，sheet 自身负责视口适配，不要把页面整体滚动当作兜底方案
- 关闭路径始终要可见且可理解，不能把返回、取消和收起混成不明确的单一图标

## 6. 移动端回归关注点

移动端关键流程回归优先覆盖：

- 筛选面板打开、选择、关闭后的状态保持
- 笔记菜单 → 编辑器 overlay 在软键盘与安全区下的可用性
- 编辑器在软键盘弹出、收起时的布局与保存路径
- 标签选择器在长列表、搜索输入和层级导航下的可操作性
- 删除、确认类任务型弹层在安全区与小视口下的完整显示
- 响应式覆盖层切换时的滚动锁定与焦点恢复

## 7. 不应继续做的事

- 不要重新引入独立的移动端实现树
- 不要把关键操作藏到仅 hover 可见的交互里
- 不要在软键盘和 sheet 之间留下视觉断层
- 不要依赖页面整体滚动来挽救被软键盘遮挡的内容

