# weimo-mac UI 规范

> 基于 2026-04-01 最新源码整理。  
> 本文档用于约束继续演进 `weimo-mac` 时的桌面端交互与视觉决策，并同步当前已经完成和尚未完成的收口项。

## 1. 使用方式

- 后续所有桌面端 UI 重构、组件抽象和交互统一，都应以本文档为准
- 如果现有代码不符合本文档规则，应在重构过程中顺手纠正，而不是继续复制旧分叉
- 当前文档中的源码链接都从 `docs/` 目录出发，因此统一使用 `../weimo/...`

## 2. 顶层三态与过渡规范

当前顶层状态只有 3 个：

- 会话恢复中
- 未登录
- 已登录工作台

对应核心实现位于：

- [`AppRootView.swift`](../weimo/App/AppRootView.swift)
- [`LoginView.swift`](../weimo/Features/Auth/LoginView.swift)
- [`WorkspaceRootView.swift`](../weimo/Features/Workspace/WorkspaceRootView.swift)

统一规则：

- 顶层状态保持三态，不要在根层继续扩散更多并列壳层
- 恢复会话、登录、工作台之间的切换应强调“状态切换”，而不是页面堆叠
- 恢复态优先表达“正在确认会话”，不要和登录失败、网络错误共用同一种空白布局
- 未登录态与已登录态可以复用同一视觉语言，但交互密度和焦点必须明显不同

## 3. 窗口背景与主壳层规范

[`WindowBackgroundView.swift`](../weimo/Shared/UI/WindowBackgroundView.swift) 当前承载了桌面端主要视觉基底，应视为共享表面能力，而不是某个页面的私有装饰。

统一规则：

- 全局背景语言优先复用 `WindowBackgroundView`
- 登录页和工作台可以在同一视觉体系内变化，不要各自发明新的背景风格
- `NavigationSplitView` 仍是工作台默认壳层，不要为了局部功能重建另一套主布局
- 视觉重点应服务于阅读、筛选和编辑，不要让背景效果压过正文内容

## 4. 侧栏、工具栏与设置入口规范

当前相关实现主要分布在：

- [`WorkspaceRootView.swift`](../weimo/Features/Workspace/WorkspaceRootView.swift)
- [`WorkspaceStore.swift`](../weimo/Features/Workspace/WorkspaceStore.swift)
- [`SidebarView.swift`](../weimo/Features/Workspace/Tags/SidebarView.swift)
- [`WorkspaceSettingsView.swift`](../weimo/Features/Workspace/Settings/WorkspaceSettingsView.swift)

统一规则：

- 侧栏负责导航、过滤、用户信息和全局入口，不承担复杂设置表单
- “新建”“设置”“登出”这类全局动作应保持稳定位置与稳定命名
- 关键路径操作不能只靠 hover 暴露
- 侧栏项、工具栏按钮、列表工具按钮应共享一致的反馈语义，包括选中、禁用、加载与错误
- 设置入口已经是独立 sheet，后续不要再退回“提示信息 + 占位容器”的过渡形态

## 5. 提示与反馈规范

当前可见的反馈形式包括：

- alert
- inline error
- sheet
- loading indicator

统一规则：

- 阻断式问题才使用 alert，例如登录失败确认、无法继续的保存错误
- 可恢复、可重试的问题优先使用贴近上下文的 inline error
- sheet 用于承载一段完整任务，而不是“先放这里”的临时容器
- 保存、登录、加载更多等异步动作都应明确表达进行中、成功或失败，不让用户猜测当前状态

## 6. 工作台切换与状态同步规范

当前工作台主壳层由 [`WorkspaceStore.swift`](../weimo/Features/Workspace/WorkspaceStore.swift) 编排，标签筛选与 memo 列表分别由 [`TagSidebarStore.swift`](../weimo/Features/Workspace/Tags/TagSidebarStore.swift) 和 [`MemoListStore.swift`](../weimo/Features/Workspace/Memos/MemoListStore.swift) 承载。

统一规则：

- 标签筛选、搜索、分页继续围绕 `MemoQuery` 收口，不要重新回到 view / store 双侧各持一份状态
- `WorkspaceRootView` 保持 layout 与依赖接线定位，不重新吸收业务编排
- 未授权处理继续保持在 store callback 边界，不回退到视图层 `.onChange` 监听 error
- `NavigationSplitView` 下的阅读态、编辑态、设置态切换必须保持单一主注意力，不让多个任务同时争夺 detail 区

## 7. Markdown 编辑器规范

当前核心实现位于：

- [`MarkdownTextEditor.swift`](../weimo/Features/Workspace/Memos/MarkdownTextEditor.swift)
- [`MemoEditorStore.swift`](../weimo/Features/Workspace/Memos/MemoEditorStore.swift)
- [`MemoEditorView.swift`](../weimo/Features/Workspace/Memos/MemoEditorView.swift)

统一规则：

- `MarkdownTextEditor` 保持低层 bridge 定位，不继续吸收更多业务状态
- 格式化按钮、快捷键、保存与取消应围绕“桌面原生编辑体验”来定义，而不是只满足最小可用
- 保存行为必须明确反馈成功、失败和进行中
- 新建 memo 的默认标签策略应继续沿用“继承当前选中的 tag”，不要退回隐式占位标签
- “新建 memo”和“编辑既有 memo”未来是否共用一套 store，需要先定规则再扩功能

## 8. 设置页规范

当前设置相关实现位于：

- [`SidebarView.swift`](../weimo/Features/Workspace/Tags/SidebarView.swift)
- [`WorkspaceSettingsView.swift`](../weimo/Features/Workspace/Settings/WorkspaceSettingsView.swift)

当前状态：

- 设置入口已经是稳定按钮
- 设置内容已经进入独立 sheet
- 当前页面只承载账户信息、工作台说明和当前状态说明

统一规则：

- 设置页已经从“占位入口”升级为真实域，后续能力都应继续往这里收口
- 在信息架构未补全前，不做大规模视觉细化
- 设置项应逐步区分为：全局偏好、账号资料、实验/调试能力
- 不要把“未来规划说明”长期保留为设置页主体内容

## 9. 当前仍需收敛的偏差项

以下是当前源码里仍然值得继续收敛的部分。

### 9.1 设置页已独立，但信息架构还偏薄

[`WorkspaceSettingsView.swift`](../weimo/Features/Workspace/Settings/WorkspaceSettingsView.swift) 目前解决了入口与承载容器问题，但还没有真正进入偏好项、快捷键、主题、实验开关等真实能力。

### 9.2 既有 memo 编辑 / 删除已接入，但交互仍可继续打磨

当前卡片已经提供编辑与删除入口，删除前也有确认动作，桌面工作流已闭环；后续更值得继续打磨的是快捷键、一致的状态反馈，以及更适合 macOS 的批量 / 多选交互。

### 9.3 标签管理仍未成为一个正式功能域

标签树已经稳定承担过滤职责，但标签编辑、重命名、管理入口仍缺失，后续补能力时不要把它临时塞进现有侧栏树节点交互。

### 9.4 桌面端快捷键与编辑体验仍可继续加强

当前登录页已经用了默认提交和取消快捷键，但工作台和编辑器层面的桌面原生快捷键还没有系统化落点。
