# weimo-mac UI 规范

> 基于 2026-04-01 当前源码整理。  
> 本文档不是简单的“UI 现状描述”，而是继续演进 `weimo-mac` 时应遵守的桌面端交互与视觉约束，同时记录当前仍需收敛的偏差项。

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

- 顶层状态保持三态，不要在根层继续扩散出更多并列壳层
- 恢复会话、登录、工作台之间的视觉切换应强调“状态切换”，而不是做成多个平级页面堆叠
- 恢复态应优先表达“正在确认会话”，避免和登录失败、网络错误混成同一种空白状态
- 未登录态与已登录态的背景语言可以复用，但交互密度和焦点应明显不同

## 3. 窗口背景与主壳层规范

[`WindowBackgroundView.swift`](../weimo/Shared/UI/WindowBackgroundView.swift) 当前承载了桌面端主要视觉基底，应视为共享表面能力，而不是某个页面的私有装饰。

统一规则：

- 全局背景语言优先复用 `WindowBackgroundView`
- 登录页和工作台可以在同一视觉体系内变化，不要再各自发明新的背景风格
- `NavigationSplitView` 是工作台默认壳层，不要为了局部功能把主流程重新拆成多窗口或多套主布局
- 页面视觉重点应服务于内容层级、阅读与编辑，不要让背景效果压过正文内容

## 4. 侧栏与工具栏规范

当前相关实现主要分布在：

- [`WorkspaceRootView.swift`](../weimo/Features/Workspace/WorkspaceRootView.swift)
- [`SidebarView.swift`](../weimo/Features/Workspace/Tags/SidebarView.swift)

统一规则：

- 侧栏负责导航、过滤、用户信息和全局入口，不承担复杂设置表单
- “新建”“设置”“登出”这类全局动作应保持稳定位置与稳定命名
- 关键路径操作不能只靠 hover 暴露
- 侧栏项、工具栏按钮、列表工具按钮应共享一致的反馈语义，包括选中、禁用、加载与错误
- “设置”如果尚未成型，应明确是占位态，不要继续在多个位置复制不同占位入口

## 5. 提示与反馈规范

当前可见的反馈形式包括：

- alert
- inline error
- sheet
- tap info 占位提示

统一规则：

- 阻断式问题才使用 alert，例如登录失败确认、无法继续的保存错误
- 可恢复、可重试的问题优先使用贴近上下文的 inline error
- sheet 用于承载一段完整任务，而不是只当成“先放这里”的占位容器
- 不要把提示信息和真正设置流程混在同一个动作里，避免先弹提示再开占位 sheet 的双重反馈

## 6. 工作台切换与状态同步规范

当前工作台主壳层由 [`WorkspaceRootView.swift`](../weimo/Features/Workspace/WorkspaceRootView.swift) 编排，标签筛选与 memo 列表分别由 [`TagSidebarStore.swift`](../weimo/Features/Workspace/Tags/TagSidebarStore.swift) 和 [`MemoListStore.swift`](../weimo/Features/Workspace/Memos/MemoListStore.swift) 承载。

统一规则：

- 标签筛选、搜索、分页应围绕统一查询模型收口，而不是长期分散在 view 和 store 两侧
- `NavigationSplitView` 下的列表、详情、编辑态切换原则应保持清晰，不要让“阅读中”“新建中”“设置中”同时争夺主注意力
- 未授权处理应逐步从视图层监听 error 的方式，收敛到更明确的边界上
- 工作台的局部 loading 和错误状态要尽量局部呈现，避免轻易把整个工作台打回根层状态

## 7. Markdown 编辑器规范

当前核心实现位于：

- [`MarkdownTextEditor.swift`](../weimo/Features/Workspace/Memos/MarkdownTextEditor.swift)
- [`MemoEditorStore.swift`](../weimo/Features/Workspace/Memos/MemoEditorStore.swift)
- [`MemoEditorView.swift`](../weimo/Features/Workspace/Memos/MemoEditorView.swift)

统一规则：

- `MarkdownTextEditor` 保持低层 bridge 定位，不直接继续吸收更多业务状态
- 格式化按钮、快捷键、保存与取消应围绕“桌面原生编辑体验”来定义，而不是只满足最小可用
- 保存行为要明确反馈成功、失败和进行中，不让用户猜测当前状态
- “新建 memo”和“编辑既有 memo”最终是否共用同一套 store / view model，需要先定规则再扩功能
- 标签写入策略不能长期维持硬编码 `["无"]`

## 8. 设置页与占位能力规范

当前“设置”入口仍停留在占位状态，相关现象可从 [`SidebarView.swift`](../weimo/Features/Workspace/Tags/SidebarView.swift) 看出。

重构前应先明确：

- 设置页是否独立成一个 feature
- 设置里至少包含哪些桌面端稳定能力
- 哪些内容属于全局偏好，哪些内容属于账号资料，哪些内容属于调试能力

统一规则：

- 信息架构未定之前，不做大规模视觉细化
- 设置域一旦开始落地，就不要继续沿用“提示信息 + 占位 sheet”的过渡形态
- 注册、标签管理、memo 编辑 / 删除等占位能力，也应先定义交互边界，再进入结构固化

## 9. 当前仍需收敛的偏差项

以下是当前源码里仍然值得继续收敛的部分。

### 9.1 设置入口仍是占位链路

[`SidebarView.swift`](../weimo/Features/Workspace/Tags/SidebarView.swift) 当前仍是“先提示，再打开占位 sheet”。这说明设置域还没有真正定型。

### 9.2 新建 memo 标签策略仍然硬编码

[`MemoEditorStore.swift`](../weimo/Features/Workspace/Memos/MemoEditorStore.swift) 当前固定把新 memo 标签写成 `["无"]`。这既是业务规则问题，也是交互反馈问题，因为用户当前并不知道这一策略。

### 9.3 查询模型尚未真正成为 UI 结构中心

[`MemoQuery.swift`](../weimo/Features/Workspace/Memos/MemoQuery.swift) 已存在，但搜索、标签、分页状态还没有完全围绕它组织起来。这会持续影响工作台交互一致性。

### 9.4 桌面端规范过去缺少独立落点

此前 mac 端更多是“有一套成型视觉品味，但没有正式规范文档”。当前文档就是为了解决这个问题，后续应持续把规范变化收口到这里，而不是重新散落到实现细节里。
