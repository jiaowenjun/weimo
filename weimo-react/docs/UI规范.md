# weimo-react UI 规范

> 基于 2026-04-03 最新源码整理。本文档是总规范，平台差异请分别阅读移动端与电脑端子文档。

## 1. 文档结构

UI 规范现在拆成三份文档：


| 文档                           | 角色                                                 |
| ---------------------------- | -------------------------------------------------- |
| `[UI规范.md](./UI规范.md)`       | 总规范，定义跨平台共享规则、标准入口、已稳定项与待收敛项                       |
| `[移动端UI规范.md](./移动端UI规范.md)` | 触控设备、Bottom Sheet、软键盘、安全区与触达面积规范                   |
| `[电脑端UI规范.md](./电脑端UI规范.md)` | 电脑端 Dialog / Popover / Menu、hover / focus 与效率型交互规范 |


阅读方式：

1. 先读本文，确认共享边界与标准入口
2. 做触控、小视口、软键盘相关调整时，再读 `[移动端UI规范.md](./移动端UI规范.md)`
3. 做桌面对话框、Popover、hover / focus 或键盘流相关调整时，再读 `[电脑端UI规范.md](./电脑端UI规范.md)`

## 2. 当前 UI 现状

当前可以明确的判断是：

- 响应式覆盖层已经稳定，重点不再是“到底该用哪种弹层”
- 任务型弹层的标题、关闭和确认职责已经开始稳定收敛到外层响应式壳层
- 任务型弹层和锚定式选择器的常见宽窄壳层差异，已经开始统一到 [`responsive-surface-presets.ts`](../src/shared/ui/responsive-surface-presets.ts)
- **编辑器型 overlay 壳层**与 **editor viewport 高度 preset** 已统一到 [`editor-surface-presets.ts`](../src/shared/ui/editor-surface-presets.ts)，与上述任务弹层 preset 分列，避免 editor 尺寸规则与通用 dialog 预设缠在一起
- 宽窗口 / 窄窗口样式收口已经完成；首页 mock 的 `768~1000px` 中间态继续作为 marketing 展示例外保留，不再单列方案文档维护
- 组合输入壳层已经稳定开始统一到 `[InputShell](../src/shared/ui/input-shell.tsx)`
- 工作台 header / content / sidebar / card 的常见宽窄间距，已经开始统一到 [`workspace-layout-classes.ts`](../src/features/workspace/layout/workspace-layout-classes.ts)
- 第二轮 UI 拆分已经继续推进，`memo-card`、标签选择器树和日期筛选都不再是未拆开的单体热点
- `[SegmentedControl](../src/shared/ui/segmented-control.tsx)` 已经落地，日期筛选和标签视图切换不再各自维护一套 segmented 语义
- 当前 UI 最需要继续收敛的，不是结构大方向，而是共享交互变体、筛选 chip 语义，以及桌面 / 触控关键流程回归

## 3. 标准入口规范

当前项目已经形成 4 个公开覆盖层入口，以及 1 个内部任务型基础弹层：


| 场景 | 当前标准实现 | 说明 |
| --- | --- | --- |
| 任务型对话框 | `[ResponsiveDialog](../src/shared/ui/responsive-dialog.tsx)` | 用于有明确标题、描述、提交或取消路径的任务型内容 |
| 编辑器型任务弹层 | `[ResponsiveEditorOverlay](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)` | 用于长文本编辑类任务弹层，继续复用统一顶部栏与 editor overlay preset |
| 锚定式选择器 / 表单 | `[ResponsiveAnchoredSurface](../src/shared/ui/responsive-anchored-surface.tsx)` | 用于依附触发器的选择器、筛选器或轻量表单 |
| 轻量操作菜单 | `[ResponsiveActionMenu](../src/shared/ui/responsive-action-menu.tsx)` | 用于少量、无需输入、无需长列表阅读的轻量操作 |
| 内部任务型基础弹层 | `[ResponsiveModalSurface](../src/shared/ui/responsive-modal-surface.tsx)` | 作为 `ResponsiveDialog` / `ResponsiveEditorOverlay` 的内部装配层，不作为业务层默认入口 |


统一规则：

- 需要明确标题、描述、提交或取消路径的任务型内容，优先使用 `ResponsiveDialog`
- 富文本、长文本或需要稳定顶部确认动作的任务型内容，优先使用 `ResponsiveEditorOverlay`
- 依附触发器、但可能因设备差异切换承载方式的选择器，优先使用 `ResponsiveAnchoredSurface`
- 操作数少、无需输入、无需长列表阅读的轻量菜单，统一使用 `ResponsiveActionMenu`
- 导航型侧栏不属于任务型对话框，继续使用 `Sheet` / `Drawer`
- 业务层调用这些响应式壳层时，优先传 `surfacePreset`
- 常见的任务型 / 锚定式弹层 preset 统一放在 [`responsive-surface-presets.ts`](../src/shared/ui/responsive-surface-presets.ts)，编辑器 overlay 的壳层和 viewport 高度统一放在 [`editor-surface-presets.ts`](../src/shared/ui/editor-surface-presets.ts)
- 公开入口 `ResponsiveDialog`、`ResponsiveAnchoredSurface`、`ResponsiveEditorOverlay` 不再暴露 `mobileContentClassName` / `desktopContentClassName` 这类外壳 class 覆写口
- 业务层若需要新的壳层差异，先补 `surfacePreset`；若 preset 仍不足，再评估是否需要新增更明确的语义入口或内部装配点
- 平台差异应由响应式壳层吸收，不要重新引入“桌面一套、移动一套”的重复实现树

### 3.1 Dialog / Bottom Sheet 顶部栏

所有 `Dialog` 与 `Bottom Sheet` 统一使用三段式顶部栏（左 / 中 / 右三列网格，保证标题始终视觉居中）：

- **默认**：左侧为纯图标「关闭」按钮；中间为标题，标题允许省略，但布局仍保持居中
- **输入型**：输入型对话框、输入型 `Bottom Sheet`、输入型编辑器弹层右侧固定为纯图标「OK」按钮
- **确认对话框**：内容区已经提供「取消」与确认类主按钮（如「删除」「确定」）时，标题栏**不**显示左侧关闭（X），也**不**显示右侧 `OK`；关闭路径依赖内容区取消、键盘（如 Esc）与遮罩等既有约定即可。实现上在 `[ResponsiveDialog](../src/shared/ui/responsive-dialog.tsx)` 传入 `hideTopBarClose`，且不要为该场景配置 `topBarAction`（右侧保持占位格、不渲染勾选图标按钮）

实现约束：

- 标准任务弹层统一复用 `[ModalTopBar](../src/shared/ui/modal-top-bar.tsx)` 或与其同款的三列布局
- 桌面 `Dialog` 与移动 `Bottom Sheet` 的顶部栏按钮尺寸、圆角、边框和图标语义必须保持一致
- 输入型弹层的确认按钮优先挂接到表单提交或显式确认动作，不要只做视觉占位
- 登录 / 注册这类已经在内容区内提供清晰主提交按钮的弹层，不额外显示顶部栏 `OK`
- 笔记新建 / 编辑这类由顶部栏 `OK` 承担提交职责的弹层，内容区不要再重复放保存按钮
- 所有任务型 `Dialog` 与 `Bottom Sheet` 外层壳的 `padding-top` 统一为 `pt-2`（8px），顶部栏应贴近上边框，且顶部内边距小于左右与底部内边距
- 不要在业务层重新拼一整块外壳 `p-*`、`w-[min(...)]` 或同类壳层 class；确有必要微调时，优先把差异沉到 `surfacePreset`，而不是重新打开公开 escape hatch
- 需要复用的桌面宽度、inset 和常见触控 sheet 间距，优先沉到 [`responsive-surface-presets.ts`](../src/shared/ui/responsive-surface-presets.ts)；**笔记 / composer 所用编辑器 overlay** 的壳层、紧凑屏补丁与 viewport 高度，优先沉到 [`editor-surface-presets.ts`](../src/shared/ui/editor-surface-presets.ts)（如 `editorOverlaySurfacePreset`、`resolveEditorViewportHeightClass`），不要继续分散在 editor hook 或业务组件里
- 内容区里若已接入统一顶部栏，不要再重复放一组同义的顶部取消 / 确认图标按钮

### 3.2 内容组件与任务头部的责任边界

任务型弹层的头部责任必须由外层壳层承担，内容组件只负责正文、表单和局部辅助信息。

统一规则：

- 被 `ResponsiveDialog`、`ResponsiveEditorOverlay` 或移动端 `ResponsiveAnchoredSurface` 承载时，标题、关闭、确认优先上提到外层；`ResponsiveModalSurface` 仅作为内部装配层复用同样的责任边界
- 内容组件可以保留分区标题、说明文案、副标题，但这些内容不应再形成第二层任务头部
- 不要在内容组件内部重复渲染与外层同义的 `ModalTopBar`、关闭图标按钮或确认图标按钮
- 需要同时支持 `Popover` 和 `Dialog` / `Bottom Sheet` 的内容组件，优先用显式 `presentation` 或同级语义参数区分承载方式，不要在内容组件内部自行推断“当前是不是弹层头部场景”

当前已落地的边界示例：

- `[MemoEditorSurface](../src/features/workspace/memos/components/memo-editor-surface.tsx)` 在任务弹层中只保留正文与标签栏，标题、关闭、确认交给 `[MemoNoteEditorOverlay](../src/features/workspace/memos/components/memo-note-editor-overlay.tsx)`（内部继续复用 `[ResponsiveEditorOverlay](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)`）
- `[TagPickerContent](../src/features/workspace/tags/components/tag-picker-content.tsx)` 只保留标签选项列表、输入框和错误 / 辅助文案，标题、关闭、确认完全交给外层任务壳层
- `[TagPickerDialog](../src/features/workspace/tags/components/tag-picker-dialog.tsx)` 直接组合 `ResponsiveDialog` + `TagPickerContent`，统一 memo 添加 / 替换标签与标签树重命名的任务壳层

## 4. 跨平台共享规范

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
- 关键操作不能只靠某一种设备特有状态暴露，例如不能仅依赖 hover
- 平台差异只影响表现细节，不改变同一业务动作的核心语义

### 4.2 主题与表面·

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
- 带前缀图标、尾部动作或容器 ring 的组合输入，优先复用 `[InputShell](../src/shared/ui/input-shell.tsx)`
- 同一类组合输入尽量复用共享 shell，而不是每个业务区重新手写
- 同一控件只保留一层清晰可辨的 ring 责任，不要出现输入框和容器同时争抢焦点样式

二选一规则必须明确：

- 要么输入框自己负责 ring
- 要么组合容器负责 ring

不要两个都做，也不要两个都弱化到几乎不可见。

### 4.4 平台分工

- 总规范定义组件入口、交互语义、表面与输入边界
- 平台子文档定义这些入口在具体设备上的承载方式、尺寸、触达与键盘行为
- 若平台规则与总规范冲突，以“共享语义优先、平台表现细化”为处理原则

### 4.5 响应式 Preset 与布局常量

当前项目已经开始把“应该共享的宽窄差异”继续从业务组件上提到 preset 和 class 常量。

优先级规则：

- 响应式任务弹层与锚定式选择器的常见 desktop / mobile 壳层差异，优先收进 [`responsive-surface-presets.ts`](../src/shared/ui/responsive-surface-presets.ts)
- editor overlay 的壳层尺寸和 viewport 高度策略，优先收进 [`editor-surface-presets.ts`](../src/shared/ui/editor-surface-presets.ts)
- 工作台 header、content、sidebar、card 等常见密度差异，优先收进 [`workspace-layout-classes.ts`](../src/features/workspace/layout/workspace-layout-classes.ts)
- 业务组件优先“选择 preset / 常量”，而不是重新拼同一套宽窄 class
- 内容组件若要同时支持 `popover` 与 `modal`，优先接显式 `presentation`，不要再自己根据 viewport 或设备能力推断

不要继续做的事：

- 不要在多个业务文件里重复写 `w-[min(...)]`、`gap-2`、`px-* pb-* pt-*`
- 不要把工作台内部常见的 `px-4 / lg:px-5 / lg:px-6` 再次散回各个业务组件
- 不要为了少传一个参数，就让内容组件自己重新探测设备能力

例外边界：

- 首页 marketing mock 允许在 [`home.css`](../src/styles/home.css) 保留 `768~1000px` 的中间态展示分叉，但这类规则只能留在展示页，不要扩散到 workspace 主工作流

## 5. 平台专有规范入口

- `[移动端UI规范.md](./移动端UI规范.md)`：聚焦触控设备、Bottom Sheet、软键盘、安全区和触达面积
- `[电脑端UI规范.md](./电脑端UI规范.md)`：聚焦桌面端 Dialog / Popover / Menu、hover / focus-visible 与效率型交互

## 6. 当前已稳定的部分

以下内容已经落地，不应再作为下一阶段的主问题重复处理：

- `[auth-dialog.tsx](../src/features/auth/components/auth-dialog.tsx)`、`[memo-delete-dialog.tsx](../src/features/workspace/memos/components/memo-delete-dialog.tsx)`、`[tag-picker-dialog.tsx](../src/features/workspace/tags/components/tag-picker-dialog.tsx)` 已统一走任务型响应式弹层；其中笔记删除确认框因内容区已有「取消 / 删除」，使用 `ResponsiveDialog` 的 `hideTopBarClose`，标题栏不重复 X 与 `OK`
- 常见任务型弹层和锚定式选择器的宽窄窗口壳层差异，已经开始统一到 [`responsive-surface-presets.ts`](../src/shared/ui/responsive-surface-presets.ts)
- 编辑器型 overlay 与 editor viewport 高度策略已统一到 [`editor-surface-presets.ts`](../src/shared/ui/editor-surface-presets.ts)
- 公开任务型 / 锚定式 wrapper 已收口为语义入口，不再向业务层暴露 `mobileContentClassName` / `desktopContentClassName` 这类外壳 class 覆写口
- `[MemoTagBar](../src/features/workspace/memos/components/memo-tag-bar.tsx)` 与 `[TagTree](../src/features/workspace/tags/components/tag-tree.tsx)` 已直接复用 `[TagPickerDialog](../src/features/workspace/tags/components/tag-picker-dialog.tsx)`，不再保留额外的业务包装层
- `[memo-note-editor-overlay.tsx](../src/features/workspace/memos/components/memo-note-editor-overlay.tsx)` 已统一笔记新建与已有笔记编辑的业务层入口，并继续复用 `[ResponsiveEditorOverlay](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)` 把标题、关闭、确认动作上提到外层顶部栏
- `[MemoEditorSurface](../src/features/workspace/memos/components/memo-editor-surface.tsx)` 与 `[TagPickerContent](../src/features/workspace/tags/components/tag-picker-content.tsx)` 已收敛成“内容组件而非任务壳层”，不再在 modal 场景重复渲染第二层任务头部
- `[memo-search-field.tsx](../src/features/workspace/filters/components/memo-search-field.tsx)` 与 `[TagPickerContent](../src/features/workspace/tags/components/tag-picker-content.tsx)` 已统一到 `InputShell`
- 工作台 page、filter bar、sidebar、memo card、memo composer 的常见宽窄间距，已经开始统一到 [`workspace-layout-classes.ts`](../src/features/workspace/layout/workspace-layout-classes.ts)
- `[segmented-control.tsx](../src/shared/ui/segmented-control.tsx)` 已统一日期筛选和标签视图切换的 segmented 模式
- `memo-card` 的显示壳与覆盖层编辑壳已拆开，行为层在 `[use-memo-card-state.ts](../src/features/workspace/memos/hooks/use-memo-card-state.ts)`；**不再**提供宽屏卡片内嵌编辑或双击进入编辑，编辑统一走 `[ResponsiveEditorOverlay](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)`（卡片菜单「编辑」）
- [`prose.css`](../src/styles/prose.css) 中曾经只在窄窗生效的 `markdown-scroll-block` 底部补丁已删除；表格横向滚动只保留共享滚动容器语义
- 标签选择器已经进一步拆成 `[tag-picker-dialog.tsx](../src/features/workspace/tags/components/tag-picker-dialog.tsx)`、`[tag-picker-content.tsx](../src/features/workspace/tags/components/tag-picker-content.tsx)`、`[tag-picker-options.tsx](../src/features/workspace/tags/components/tag-picker-options.tsx)`、`[tag-picker-options-list.tsx](../src/features/workspace/tags/components/tag-picker-options-list.tsx)`、`[tag-row.tsx](../src/features/workspace/tags/components/tag-row.tsx)`
- 日期筛选面板已经进一步拆成 `[memo-date-filter-panel.tsx](../src/features/workspace/filters/components/memo-date-filter-panel.tsx)`、`[memo-date-filter-input.tsx](../src/features/workspace/filters/components/memo-date-filter-input.tsx)`、`[memo-date-filter-quick-actions.tsx](../src/features/workspace/filters/components/memo-date-filter-quick-actions.tsx)`
- overlay 基线回归已覆盖 shared chrome、preset 合同，以及筛选弹层、标签重命名、标签选择器、编辑器 overlay 等关键路径

## 7. 当前仍需收敛的问题


| 问题 | 当前表现 | 后续方向 |
| --- | --- | --- |
| 交互变体仍分散 | 交互语义仍分布在 `[interactive-styles.ts](../src/shared/ui/interactive-styles.ts)`、`[tag-item-styles.ts](../src/features/workspace/tags/components/tag-item-styles.ts)`、`[workspace-ui-styles.ts](../src/features/workspace/workspace-ui-styles.ts)` 以及局部面板实现中 | 继续把树节点行项、侧栏导航项、筛选 chip、segmented control 收紧到更清晰的共享变体族 |
| 筛选 chip 与局部行项仍偏本地实现 | segmented 已统一，但 active filter chips、memo tag chips、树节点行项等仍各自维护视觉语义 | 继续提炼更统一的 chip / 行项模式，减少业务区重复实现 |
| 原始 RGBA 与局部表面写法仍零散存在 | 例如 `[input-shell.tsx](../src/shared/ui/input-shell.tsx)` 和少量业务局部样式里仍有细节写法 | 普通交互态优先走 token，保留必要阴影和遮罩细节即可 |
| 更大范围桌面 / 触控工作流回归仍可继续增强 | 当前已经补到 overlay 关键路径 baseline，但仍以组件 / 页面级回归为主 | 若后续再改动复杂交互链路，再按真实用户流补更高层回归 |


## 8. 下一步 UI 重构任务

1. 继续收紧共享交互变体与表面 token，减少业务文件里的局部状态样式
2. 在 `[SegmentedControl](../src/shared/ui/segmented-control.tsx)` 之外继续提炼共享的筛选 chip / 行项模式
3. 保持 `ResponsiveDialog`、`ResponsiveAnchoredSurface`、`ResponsiveEditorOverlay` 作为唯一标准入口，不再新增平行实现，并继续避免内容组件重新长出第二层任务头部
4. 在未来新增复杂交互链路或跨设备行为变化时，继续按真实用户流补更高层回归测试

## 9. 不应继续做的事

- 不要重新引入“桌面一套、移动一套”的重复实现树
- 不要把关键操作藏到仅 hover 可见的交互里
- 不要在业务组件里发明新的圆角、阴影和表面层级
- 不要在内容组件里再次长出与外层壳层同义的标题、关闭或确认头部
