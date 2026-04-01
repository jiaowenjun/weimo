# weimo-mac 重构前汇总

> 基于 2026-04-01 当前源码整理，作为下一步重构前的现状对齐文档。  
> 本文档以仓库真实代码、当前文件结构，以及两次实际测试结果为准：  
> `xcodebuild -project weimo-mac/weimo.xcodeproj -scheme weimo -destination 'platform=macOS,arch=arm64' -derivedDataPath /tmp/weimo-mac-dd-summary ONLY_ACTIVE_ARCH=YES test`  
> `xcodebuild -project weimo-mac/weimo.xcodeproj -scheme weimo -destination 'platform=macOS,arch=arm64' -derivedDataPath /tmp/weimo-mac-dd-summary-unit ONLY_ACTIVE_ARCH=YES test -only-testing:weimoTests`

## 1. 执行摘要

`weimo-mac` 当前是一套基于 **SwiftUI + Observation + 手写 service/store 分层** 的 macOS 原生笔记客户端。

和“它还只是一个桌面壳”这种直觉相比，当前代码已经有几个值得先同步的判断：

1. **App 入口已经稳定为三态切换**：恢复会话 -> 工作台 -> 登录页。
2. **依赖注入与网络层已经成型**：`AppComposition`、`AuthenticatedHTTPClient`、`TokenRefreshCoordinator` 形成了清晰主链路。
3. **工作台主链路已经打通**：标签树过滤、搜索、分页阅读、新建 memo 都可用，但能力仍偏窄。
4. **单元测试基线明显好于 UI 测试基线**：`weimoTests` 当前可独立跑绿；共享 scheme 下 UI 测试有 3 条失败，且都集中在登录相关路径。
5. **Swift 6 并发兼容债已经冒头**：当前构建会出现多条 “future Swift 6 error” 级别 warning，说明重构不能只做目录和组件拆分。

基于当前代码，整体判断是：

- 分层方向是对的，主干为 `App -> Features -> Shared`
- `Workspace` 仍然是绝对核心域，也是最值得优先拆分和收口的区域
- `Auth` 域本身不大，但它和持久化、UI 测试隔离、401 处理之间的边界还不够干净
- 当前最大的技术债不是文件数量，而是边界定义：token 存储、并发隔离、桌面交互规范、测试 hook 仍未统一

## 2. 项目现状概览

| 项目 | 现状 |
| --- | --- |
| 平台 | macOS 原生 App（SwiftUI App lifecycle） |
| 工程 | `weimo.xcodeproj` |
| UI 框架 | SwiftUI + 少量 AppKit bridge（`NSViewRepresentable`） |
| 状态管理 | Observation（`@Observable`、`@State`、`@Environment`） |
| 语言 | Swift（当前构建命令显示 `swift-version 5`，但已启用部分 Swift 6 相关隔离特性） |
| 网络 | `URLSession` + `AuthenticatedHTTPClient` actor + `TokenRefreshCoordinator` actor |
| 认证持久化 | Keychain（`KeychainTokenStore`） |
| Markdown 渲染 | `MarkdownView 2.6.1` + `swift-markdown 0.7.3` + `Highlightr 2.3.0` |
| 数学公式 | `LaTeXSwiftUI 1.5.0` + `MathJaxSwift 3.4.0` |
| 包管理 | Swift Package Manager |
| 当前核心能力 | 登录、恢复会话、标签树、搜索、分页阅读、新建 memo、mock auth |
| 当前占位能力 | 设置页、memo 编辑/删除、标签管理、注册流程、UI test token 隔离 |

补充统计：

- app target 下共有 **46** 个 Swift 文件，总计约 **2638** 行
- `Features/Workspace` 下共有 **12** 个 Swift 文件，是最大业务域
- `Shared` 下共有 **26** 个 Swift 文件，承载了大部分基础设施和共享模型
- `Features/Auth` 当前只有 **3** 个 Swift 文件，auth 逻辑本身比较集中
- `weimoTests` 下共有 **51** 个 `@Test`
- `weimoUITests` 下共有 **7** 个 `func test...`

这意味着：项目并不是“没有结构”，而是已经形成了一套轻量原生客户端架构，只是还处于第一轮收口之前的状态。

## 3. 当前产品入口与主流程

### 3.1 App 入口

当前入口非常薄：

- `weimoApp`
- `AppRootView`

`AppRootView` 初始化时会：

- 构造 `AppConfiguration`
- 根据 `usesMockAuthentication` 选择 live / mock composition
- 初始化 `AppSessionStore`

### 3.2 首屏三态

当前 app 实际只有 3 个顶层状态：

- `SessionRestoreView`
  - 会话恢复中，或尚未尝试恢复
- `WorkspaceRootView`
  - 已拿到 `currentUser`
- `LoginView`
  - 未登录

这套切换逻辑很清楚，后续重构应尽量保留它的简单性。

### 3.3 Mock Auth 与 UI 测试入口

`AppConfiguration` 目前支持两类测试入口：

- 环境变量 `WEIMO_UI_TEST_MOCK_AUTH`
- 启动参数 `-WeimoUITestMockAuth`

打开后会走 `AppComposition.mock()`，直接进入 mock 用户工作台。

但需要特别记录一条：UI 测试里还会传 `WEIMO_AUTH_USER_DEFAULTS_SUITE`，**当前 app 源码并没有消费这个值**。这意味着 UI 测试尝试做“登录态隔离”，但实现链路并未闭合。

## 4. 真实目录结构与职责边界

当前主结构如下：

```text
weimo/
├── App/                         # App 生命周期、配置、依赖注入、mock composition
├── Features/
│   ├── Auth/                    # 会话恢复、登录 store、登录页
│   └── Workspace/               # 标签侧栏、memo 列表、markdown 编辑器、工作台装配
├── Shared/
│   ├── Models/                  # 领域模型与错误类型
│   ├── Networking/              # Auth/User/Tag/Memo service 与 HTTP client
│   ├── Persistence/             # Keychain / in-memory token store
│   └── UI/                      # 背景、日期格式、通用 alert 等共享视图
├── weimoTests/                  # 基于 `Testing` 的单元测试
└── weimoUITests/                # 基于 XCTest 的 UI 测试
```

职责可概括为：

- `App`
  - 负责配置读取、live/mock 切换和根视图装配
- `Features/Auth`
  - 负责登录输入、提交和 session 恢复结果承接
- `Features/Workspace`
  - 负责侧栏、列表、搜索、新建 memo 和主界面编排
- `Shared/Networking`
  - 负责真实 API 调用、鉴权重试和 DTO
- `Shared/Persistence`
  - 负责 token 持久化策略
- `Shared/UI`
  - 负责全局背景、统一提示和通用 UI 片段

总体上，这个目录结构是可继续演进的；现在的问题不在于“放错层”，而在于一些边界还没彻底收紧。

## 5. 运行架构与请求链路

### 5.1 AppComposition

`AppComposition.live(configuration:)` 当前负责统一装配：

- `KeychainTokenStore`
- 带 cookie 的 `URLSession`
- `TokenRefreshCoordinator`
- `AuthenticatedHTTPClient`
- `LiveAuthService`
- `LiveUserService`
- `LiveTagService`
- `LiveMemoService`

这是一个很好的重构起点，因为依赖图已经被集中到一个地方。

### 5.2 配置来源

`AppConfiguration` 当前支持：

- 环境变量 `WEIMO_API_BASE_URL`
- `Info.plist` 的 `WEIMO_API_BASE_URL`
- 默认值 `http://127.0.0.1:8000`

这使得本地调试和 UI 测试都比较容易切换后端。

### 5.3 认证刷新链路

当前刷新逻辑是：

1. `AuthenticatedHTTPClient.send()` 为请求注入 bearer token
2. 遇到 `401` 时调用 `TokenRefreshCoordinator.refresh()`
3. refresh 成功则重放原请求
4. refresh 失败则清空 token，并把错误映射为 `AppError.unauthorized`

当前实现特点：

- refresh 请求有 `inFlightTask` 去重
- refresh 依赖 cookie，而不是把 refresh token 暴露到应用层
- `AppSessionStore.handleAuthFailure()` 会在视图层监听到 `unauthorized` 后清理登录态

这条链路方向是对的，但当前还有 actor / main actor 隔离 warning，需要补一次并发边界收口。

## 6. 核心业务模块梳理

### 6.1 auth

关键文件：

- `Features/Auth/AppSessionStore.swift`
- `Features/Auth/LoginStore.swift`
- `Features/Auth/LoginView.swift`

职责：

- 恢复 keychain 中已有 token 对应的 session
- 登录表单输入与校验
- 登录成功后拉取 `CurrentUser`
- 登出时清空本地 session

当前 auth 域的特点：

- 没有独立 register 流程
- `LoginStore` 逻辑比较简单，主要是输入校验 + 调 `authService.login()`
- `AppSessionStore` 是当前唯一真正全局的状态对象

### 6.2 workspace

关键文件：

- `Features/Workspace/WorkspaceRootView.swift`
- `Features/Workspace/Tags/TagSidebarStore.swift`
- `Features/Workspace/Tags/SidebarView.swift`
- `Features/Workspace/Memos/MemoListStore.swift`
- `Features/Workspace/Memos/ReadingCardsView.swift`

当前主能力：

- `NavigationSplitView` 桌面工作台
- 侧栏显示当前用户、全部笔记入口、标签树
- 顶部搜索
- memo 分页列表
- 新建 memo

当前值得记录的点：

- `WorkspaceRootView` 负责把标签、搜索、列表、新建编排在一起
- `TagSidebarStore` 只负责“加载标签树 + 维护当前选中 tag”
- `MemoListStore` 负责“搜索 debounce + 首屏分页 + 加载更多 + 过期请求失效”
- 未授权处理目前是 **视图层通过监听 store error 再回调 `sessionStore.handleAuthFailure()`**

### 6.3 markdown editor / memo create

关键文件：

- `Features/Workspace/Memos/MarkdownTextEditor.swift`
- `Features/Workspace/Memos/MemoEditorStore.swift`
- `Features/Workspace/Memos/MemoEditorView.swift`

当前编辑器能力：

- 使用 `NSViewRepresentable` 封装 `NSTextView`
- 支持粗体 / 斜体 Markdown 包裹
- 支持保存 / 取消

当前限制也很明显：

- 只有“新建 memo”流程，没有“编辑既有 memo”流程
- `MemoEditorStore.save()` 目前固定把新 memo 的标签写成 `["无"]`
- `MemoQuery.swift` 已存在，但当前完全未被接入，说明查询模型还没完成收口

### 6.4 shared / mock / 占位能力

当前还有几块很值得在重构前记下来：

- `WindowBackgroundView`
  - 承载了较多视觉表现，是当前桌面端风格的核心来源
- `MockServices`
  - 已经能提供完整的 mock user / tag / memo 数据，预览和 UI 测试基础不错
- `SidebarView`
  - “设置”按钮目前先弹一个 `tapInfoAlert`，再打开一个占位 sheet，说明设置域还未定型

## 7. 状态管理与数据流

当前状态分工如下：

| 类型 | 方案 | 当前用途 |
| --- | --- | --- |
| 会话状态 | `AppSessionStore` (`@Observable`) | `currentUser`、session restore、logout |
| 登录表单状态 | `LoginStore` | 用户名、密码、提交中、错误 |
| 标签筛选状态 | `TagSidebarStore` | 标签树加载状态、当前选中 tag |
| memo 列表状态 | `MemoListStore` | 搜索、分页、错误、cursor |
| 新建 memo 草稿 | `MemoEditorStore` | content、保存中、保存错误 |
| 视图局部状态 | SwiftUI `@State` | `searchText`、`composingEditor`、settings sheet、tap info |

当前值得注意的点：

- 状态基本是“局部 store + 根环境 sessionStore”的结构，没有额外全局容器
- `searchText` 和 `selectedTag` 仍然分散在 view / store 两层之间，尚未统一到真正的 query object
- `MemoQuery` 已定义但未接入，是非常明确的“下一轮可收口对象”
- 未授权处理还在 view 层通过 `.onChange` 监听 error 来触发，不够内聚

## 8. 工作台当前主链路

### 8.1 冷启动与会话恢复

1. `AppRootView` 在 `.task` 中调用 `sessionStore.restoreSessionIfNeeded()`
2. 如果 keychain 中存在 token，则调用 `userService.fetchCurrentUser()`
3. 成功则进入 `WorkspaceRootView`
4. 失败则清空 token，回到 `LoginView`

### 8.2 登录

1. `LoginView` 收集用户名和密码
2. `LoginStore.login()` 做空值校验
3. 调 `authService.login(LoginRequest)`
4. `AppSessionStore.completeLogin(token:)` 保存 token，并拉取当前用户
5. `AppRootView` 因 `currentUser` 变化切到工作台

### 8.3 工作台加载与筛选

1. `WorkspaceRootView` 进入后并行加载标签树和第一页 memo
2. 搜索输入通过 `.searchable` 更新 `searchText`
3. `MemoListStore.updateSearch()` 在 300ms debounce 后重载第一页
4. 侧栏选中 tag 变化时，`MemoListStore.updateTag()` 重载第一页
5. 列表最后一项出现时触发 `loadMore()`

### 8.4 新建 memo

1. 点击工具栏“新建”
2. 创建 `MemoEditorStore`
3. 在 `MemoEditorView` 中通过 `MarkdownTextEditor` 编辑内容
4. `save()` 成功后关闭编辑器并重新加载第一页

这条链路已经完整可用，但现在更多像一个 MVP 工作台，而不是一个功能闭环已经完备的桌面客户端。

## 9. UI 与设计系统现状

当前桌面端视觉方向是存在的，而且不算弱：

- 登录页使用 `material` + 玻璃感卡片
- 工作台使用 `NavigationSplitView`
- `WindowBackgroundView` 提供了较明确的渐变与光斑背景
- 阅读卡片对 Markdown、数学公式和文本选择做了统一处理

但这部分还没有抽成“可复用规范”，现在更接近：

- 有一套成型的视觉品味
- 没有一份独立的桌面 UI 规范文档
- 一些交互决策仍停在占位阶段，例如设置页、tap info、memo 新建后的标签策略

这一块和 `weimo-react` 不同，当前不是“规范已写但实现偏离”，而是“规范本身还没正式沉淀”。

## 10. 重构前先确定的桌面端 UI / 交互规范

在 `weimo-mac` 里，重构前更应该先写清楚下面这些规则：

- 顶层三态切换的视觉和动画原则：恢复会话、登录、工作台之间如何过渡
- 侧栏工具栏规范：设置、登出、新建这类按钮的放置、命名和反馈方式
- alert / inline error / sheet 的使用边界
- `NavigationSplitView` 下列表、详情、编辑态之间的切换原则
- Markdown 编辑器快捷键、格式化按钮和保存行为规范
- 设置页的信息架构，以及它未来是否独立成一个 feature

如果这些规则不先写下来，后续拆组件时很容易继续把“占位交互”固化成长期结构。

## 11. 当前已知偏差与未完成项

当前已确认的偏差或未完成项包括：

- 仓库里尚未看到独立的 mac 桌面 UI 规范文档
- `SidebarView` 的“设置”仍然是提示信息 + 占位 sheet，不是完整设置域
- `MemoEditorStore` 新建 memo 时固定写入标签 `["无"]`
- `MemoQuery.swift` 已存在但当前无引用
- UI 测试显式传入了 `WEIMO_AUTH_USER_DEFAULTS_SUITE`，但 app 侧没有相应实现

关于最后一条，需要单独补一句判断：

- **推测** 登录相关 UI 测试失败的一部分原因，很可能是 UI 测试希望隔离持久化登录态，但 `KeychainTokenStore` 仍固定使用 `service = "com.jwj.weimo"`、`account = "accessToken"`，导致真实环境状态无法被测试隔离机制覆盖。

## 12. 当前健康度

### 12.1 `weimoTests` 当前为绿色

实际执行：

```bash
xcodebuild -project weimo-mac/weimo.xcodeproj \
  -scheme weimo \
  -destination 'platform=macOS,arch=arm64' \
  -derivedDataPath /tmp/weimo-mac-dd-summary-unit \
  ONLY_ACTIVE_ARCH=YES \
  test -only-testing:weimoTests
```

结果：通过。

实际跑到的测试集包括：

- `CurrentUserTests`
- `TagTreeNodeTests`
- `AppSessionStoreTests`
- `AuthenticatedHTTPClientTests`
- `TagSidebarStoreTests`
- `MemoSearchRequestDTOTests`
- `DTOMappingTests`
- `UtcArrayDecodingTests`
- `LoginStoreTests`
- `MemoListStoreTests`

也就是说，**当前单元测试并不薄弱**，已经能覆盖 DTO 映射、session、tag tree、memo list、登录 store 等核心逻辑。

### 12.2 共享 scheme 下 UI 测试有 3 条失败

实际执行：

```bash
xcodebuild -project weimo-mac/weimo.xcodeproj \
  -scheme weimo \
  -destination 'platform=macOS,arch=arm64' \
  -derivedDataPath /tmp/weimo-mac-dd-summary \
  ONLY_ACTIVE_ARCH=YES \
  test
```

结果：

- 本次运行实际汇总到了 **8** 个 UI 测试结果
- 其中 **3** 条失败

失败用例为：

- `testLaunchWithoutMockAuthShowsLoginPanel`
- `testLoginValidationShowsAlert`
- `testNetworkFailureShowsAlert`

通过的用例包括：

- `testMockAuthLaunchShowsMainWorkspace`
- `testSearchChangesVisibleMemoList`
- `testLaunchPerformance`
- `weimoUITestsLaunchTests/testLaunch`（Light / Dark）

这里有一个很值得重构前先记下的现象：

- 共享 scheme 的 `TestAction` 同时包含 `weimoTests` 和 `weimoUITests`
- 但这次 `xcodebuild test` 的最终汇总只出现了 UI 测试结果
- 单元测试需要单独 `-only-testing:weimoTests` 才稳定落到实际汇总中

这说明当前“默认测试入口”的可预期性还不够强。

### 12.3 已经出现 Swift 6 并发兼容 warning

单独跑 `weimoTests` 时，当前至少能看到这些 warning：

- `Shared/Networking/TokenRefreshCoordinator.swift`
  - actor 内部直接调用 `TokenStore.load/save/clear()`
  - actor 内部 decode `TokenResponse`
- `Shared/Networking/AuthenticatedHTTPClient.swift`
  - actor 内部直接读取 `tokenStore.load()`
- `Shared/Models/AppError.swift`
  - 在非隔离上下文 decode `APIErrorResponse`
- `Shared/Models/TagTreeNode.swift`
  - `sidebarRoots(from:)` / `init(meta:)` 之间存在隔离不匹配

这些 warning 现在还只是 warning，但日志已经明确提示：**在 Swift 6 language mode 下会变成 error**。

### 12.4 当前健康度的真实结论

因此，当前工程的真实健康画像更接近：

- 单元测试基线可用
- UI 测试基线不稳定
- 编译期并发兼容债已出现
- 架构还在第一轮收口前夕，但不是从零开始

## 13. 当前复杂度热点

按文件行数和职责耦合情况，当前值得优先关注的热点如下：

| 文件 | 行数 | 当前复杂度来源 |
| --- | ---: | --- |
| `Features/Workspace/Memos/MarkdownTextEditor.swift` | 185 | `NSTextView` bridge、选区同步、Markdown 包裹算法集中 |
| `Shared/UI/WindowBackgroundView.swift` | 169 | 桌面端背景视觉层全部集中在一个视图 |
| `Features/Auth/LoginView.swift` | 155 | 焦点、提交、alert、可访问性标识和样式都耦合在一个视图 |
| `Features/Workspace/Memos/MemoListStore.swift` | 136 | debounce、分页、过期请求失效、错误状态集中 |
| `App/Mocks/MockServices.swift` | 128 | mock user / tag / memo 数据与行为都在一个文件 |
| `Features/Workspace/Memos/ReadingCardView.swift` | 125 | Markdown、数学公式、卡片样式、预览样例共存 |
| `Shared/Models/TagTreeNode.swift` | 114 | slash path 树构建和 DTO 映射集中 |
| `App/AppConfiguration.swift` | 99 | base URL、mock auth、launch args、env 解析都在这里 |
| `Features/Workspace/Memos/MemoEditorView.swift` | 93 | 编辑态工具栏、保存、alert 和导航标题集中 |
| `Features/Workspace/WorkspaceRootView.swift` | 87 | split view 装配、搜索、tag 变化、新建 flow、401 兜底都在这里 |

和 `weimo-react` 不同，这里的复杂度热点并不来自“组件太多”，而是来自“桌面原生 UI、状态和测试 hook 还在聚合期”。

## 14. 当前重构风险清单

### 14.1 `Workspace` 仍然是第一复杂度中心

虽然文件规模还不算夸张，但：

- 搜索、标签、分页、新建编辑器都从这里穿过
- `WorkspaceRootView` 仍承担了不少 orchestration 责任
- `MemoListStore` 和 `MarkdownTextEditor` 都已经显露出“继续演进会变重”的趋势

### 14.2 UI 测试隔离链路不完整

当前最明显的现象是：

- mock auth 路径稳定
- 非 mock 的登录相关 UI 测试失败
- UI 测试传入了 token suite 环境变量，但 app 没有消费

这使得 UI 测试的失败不一定只是在测“登录 UI”，也可能混入了“持久化状态无法隔离”的问题。

### 14.3 Swift 6 并发兼容债不能再往后拖

当前 warning 已经集中在：

- token store 读写
- DTO decode
- tag tree DTO 映射

这些恰好都是底层边界。一旦继续往业务层扩写功能，而不先修这批并发边界，后面再切 Swift 6 会更痛。

### 14.4 产品能力仍有明显占位区

当前还没完全落定的能力包括：

- 设置页
- memo 编辑既有内容
- memo 删除
- 标签编辑 / 管理
- 注册流程

如果在这些区域还没定型之前就先做大规模目录重排，容易把占位结构直接固化。

### 14.5 查询模型尚未收口

`MemoQuery` 的存在说明当前已经意识到“搜索、tag、cursor、pageSize 应该有统一查询对象”，但实际代码还停留在：

- `searchText` 一部分在 view
- `selectedTag` 一部分在 `TagSidebarStore`
- cursor / request generation 在 `MemoListStore`

也就是说，查询模型已经被看见，但还没有真正成为结构中心。

## 15. 建议的重构切入顺序

### 阶段 0：先把基线钉住

建议先固定 3 条基线：

1. 保持 `weimoTests` 持续绿色
2. 把 UI 测试拆成稳定可复现的单独入口，并补上 token 持久化隔离
3. 清掉当前 Swift 6 并发 warning

这一步收益很高，因为它会直接决定后面重构有没有安全网。

### 阶段 1：先收口 App / Session / Networking 边界

建议优先处理：

1. `TokenStore` 的并发隔离
2. `KeychainTokenStore` 的测试隔离策略
3. `401 -> handleAuthFailure` 的责任边界
4. `AppConfiguration` 的测试参数与真实实现对齐

这一阶段完成后，auth 和测试稳定性会明显提升。

### 阶段 2：把 Workspace 的查询与编排拆开

建议优先处理：

1. 让 `MemoQuery` 真正接管搜索 / tag / cursor / pageSize
2. 把 `MemoListStore` 的“请求 orchestration”与“分页状态”拆开
3. 减轻 `WorkspaceRootView` 的编排责任

这一步会直接决定后面“新增编辑、删除、筛选”是不是还能继续扩。

### 阶段 3：单独收口编辑器与创建流程

建议处理：

1. `MarkdownTextEditor` 保持为低层 bridge，不直接承载更多业务状态
2. `MemoEditorStore` 去掉硬编码标签 `["无"]`
3. 明确“新建 memo”和“编辑既有 memo”是否共用同一 store / view model

### 阶段 4：补桌面交互规范并填掉占位能力

建议最后统一处理：

1. 设置页信息架构
2. toolbar / sidebar / alert / sheet 规范
3. memo 编辑、删除和标签管理
4. 键盘快捷键与桌面交互一致性

这样做的好处是：先把结构底盘和测试安全网打稳，再补能力，不容易反复返工。
