# weimo-react 电脑端 UI 规范

> 适用于鼠标、触控板、键盘参与的大视口电脑端。请与 [`UI规范.md`](./UI规范.md) 一起阅读。

## 1. 适用范围

本文覆盖：

- 桌面浏览器与大视口工作区
- 鼠标 / 触控板指针交互
- 键盘导航、`focus-visible` 与效率型操作流
- Dialog、Popover、Dropdown Menu 这类锚定或居中的桌面承载方式

## 2. 覆盖层映射

电脑端统一采用“任务型内容用 Dialog，锚定式内容用 Popover，轻量操作用 Menu”的原则。

| 场景 | 当前标准实现 | 电脑端承载方式 |
| --- | --- | --- |
| 任务型对话框 | [`ResponsiveDialog`](../src/shared/ui/responsive-dialog.tsx) | 映射为 `Dialog` |
| 编辑器型任务弹层 | [`ResponsiveEditorOverlay`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx) | 仍为任务型 `Dialog`，复用统一顶部栏与 editor overlay preset |
| 锚定式选择器 / 表单 | [`ResponsiveAnchoredSurface`](../src/shared/ui/responsive-anchored-surface.tsx) | 保持 `Popover` 语义 |
| 轻量操作菜单 | [`ResponsiveActionMenu`](../src/shared/ui/responsive-action-menu.tsx) | 保持 `DropdownMenu` 语义 |
| 内部任务型基础弹层 | [`ResponsiveModalSurface`](../src/shared/ui/responsive-modal-surface.tsx) | 作为 `ResponsiveDialog` / `ResponsiveEditorOverlay` 的内部装配层 |

统一规则：

- 需要明确标题、描述、提交或取消路径的任务型内容，优先使用 `Dialog`
- 依附某个触发器的筛选器、选择器和小型表单，优先使用 `Popover`
- 少量、无需输入、无需阅读长列表的操作集合，优先使用菜单
- 不要为了桌面端空间更大，就把本应任务化的内容塞回 `Popover` 或菜单
- **笔记编辑**：列表卡片不提供双击进入编辑；统一通过卡片「更多」菜单中的「编辑」打开 [`MemoNoteEditorOverlay`](../src/features/workspace/memos/components/memo-note-editor-overlay.tsx)（内部复用 [`ResponsiveEditorOverlay`](../src/features/workspace/memos/components/responsive-editor-overlay.tsx)），与窄窗 / 触控路径一致

## 3. 对话框与锚定式弹层

- `Dialog` 需要提供清晰的标题、关闭路径和主要操作
- `ResponsiveEditorOverlay` 继续复用统一顶部栏；编辑器内容本身不再承担任务型头部，只负责正文、标签栏和局部辅助信息
- `Popover` 要与触发器保持清晰的锚定关系，适合短路径选择与轻量输入
- 菜单只承担轻量动作，不承担长解释、长表单或多步骤任务
- 同一业务动作在桌面端可以更紧凑，但不能改变总规范定义的组件语义

## 4. 指针与键盘交互

- hover 只用于增强反馈，不用于独占关键操作入口
- `focus-visible` 必须清晰可见，不能被局部样式覆盖掉
- active / selected 态要与 hover 态区分开，避免用户无法判断当前真正生效的对象
- 行项、树节点、侧栏导航和 segmented item 应优先复用共享交互变体，而不是各写一套 hover / focus / active class
- 键盘用户需要能读懂当前焦点落点，关闭、切换和确认路径都不能只靠鼠标可见性表达

## 5. 行项与内嵌控件

适用于树节点、列表行、侧栏项等“整行可扫描，同时行内带前导或尾随轻量控件”的场景。

- 行 hover 表达“当前命中这一行”，内嵌按钮或菜单触发器 hover 表达“当前命中这个具体操作”，两者不能依赖几乎相同的表面层级
- 行内控件包含但不限于左侧展开 / 收起按钮、行内切换按钮、右侧菜单触发器与其他 icon button；这些控件都必须有独立可辨识的 hover / active 反馈
- 当前导控件或 trailing action 存在时，控件自身的 hover / active 样式必须与行 hover 至少拉开一个清晰层级，避免整行与控件同时落在近似 `accent` 背景上
- 指针进入左侧展开按钮、右侧操作区或其他行内控件后，用户需要一眼看出当前目标已经从“整行”切换为“控件”；不能出现控件 hover 生效了，但视觉上仍像只是整行被高亮
- 行容器的 hover 不应主导前导控件或右侧菜单区的反馈；必要时应通过独立控件表面、局部覆盖或让行 hover 在控件区域退让来建立主次关系
- 禁止直接组合“父级行 hover 为 `accent` 系背景”与“子级 ghost / icon / expander 按钮 hover 仍为相近 `accent` 系背景”这类近似同色方案
- 带行内控件的行项仍需保持清晰的 `focus-visible`、selected、expanded 和 menu-open 状态，不能只在 hover 上做区分

## 6. 信息密度与布局

- 电脑端可以承载更高信息密度，但仍要沿用共享的表面 token、圆角等级和层级关系
- 页面主壳、卡片、Dialog、Popover 和工具条按钮继续遵守总规范中的表面规则，不额外发明新体系
- 复杂工作流可以使用更稳定的双栏或并列布局，但不要演化成另一套完全不同的视觉语言
- 长列表和树形结构在桌面端可以更强调扫描效率，但可点击范围、选中态和焦点态仍要清楚

## 7. 电脑端回归关注点

电脑端关键流程回归优先覆盖：

- Dialog、Popover、Dropdown Menu 的打开、关闭与焦点恢复
- 筛选、标签选择和编辑器在 hover / focus-visible / selected 三类状态下的一致性
- 列表行或树节点在 hover 到展开按钮、行内控件或 trailing action 时，是否能明确区分“当前命中整行”与“当前命中具体控件”
- 任务型弹层的确认、取消和关闭路径是否始终清晰
- 笔记从菜单进入编辑器 overlay 后，保存、关闭与焦点恢复是否正常
- 锚定式选择器在更高信息密度下是否仍保持清晰层级与可点击区域

## 8. 不应继续做的事

- 不要重新引入独立的桌面端实现树
- 不要把关键操作做成仅 hover 可见
- 不要把长文本编辑器、多步骤任务或复杂表单塞进 `Popover` 或菜单
- 不要为了局部效率感牺牲 `focus-visible`、选中态和关闭路径的一致性
- 不要让整行 hover 与左侧展开按钮、右侧菜单按钮或其他行内控件 hover 叠成几乎同色的背景，导致用户看不出当前真正命中的目标
