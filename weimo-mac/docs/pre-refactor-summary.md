# weimo-mac 当前总览

> 基于 2026-04-02 最新代码、最新单测结果整理。  
> 文件名继续沿用 `pre-refactor-summary.md`，但它现在只承担阶段性总览职责；项目入口见 [`../README.md`](../README.md)，项目文档索引见 [`README.md`](./README.md)。

## 1. 当前一句话判断

`weimo-mac` 已经从“主干结构刚刚理顺”的阶段，进入“核心功能闭环基本成立，下一步应重点补桌面成熟度和完整工程基线”的阶段。

这轮最重要的变化有 5 件：

1. Mac 端已经补上注册流程，并在注册成功后自动登录。
2. 侧栏已经补上标签重命名、统计面板和快捷日期筛选。
3. `MemoQuery` / `MemoSearchRequestDTO` 已经正式接入 `created_at` 日期过滤。
4. 设置页已经从说明页升级为真实偏好页，主题与工作台偏好开始生效。
5. `weimoTests` 已经覆盖到这些新能力，当前本地单测基线是绿色。

## 2. 当前已经完成的主能力

当前已经落地的用户能力包括：

- 会话恢复、登录、登出
- 注册并自动登录
- mock auth 启动与测试隔离配置
- 标签树加载、标签筛选、标签重命名
- memo 搜索、分页阅读、日期过滤
- 新建 memo、编辑 memo、删除 memo
- 侧栏统计概览与最近活跃日期快捷筛选
- 顶部筛选摘要 chips 与一键清空筛选
- 真实设置项：主题、是否新建时带入当前标签、是否显示统计面板、调试信息开关

当前已经落地的结构性成果包括：

- `TokenStore` 与 `KeychainTokenStore` 的异步边界
- `AuthenticatedHTTPClient` + `TokenRefreshCoordinator` 的刷新链路
- `WorkspaceStore` 接管工作台主编排
- `MemoQuery` 接管搜索 / tag / date / cursor / page size
- `MemoEditorStore` 统一承接新建 / 编辑保存
- `WorkspacePreferences` 开始承接桌面端持久化偏好

## 3. 当前健康度

最新本地绿色基线：

```bash
xcodebuild -project weimo-mac/weimo.xcodeproj \
  -scheme weimo \
  -destination 'platform=macOS,arch=arm64' \
  -derivedDataPath /tmp/weimo-mac-dd-refactor-unit-nosign-8 \
  ONLY_ACTIVE_ARCH=YES \
  CODE_SIGNING_ALLOWED=NO \
  CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY='' \
  test -only-testing:weimoTests
```

当前可以确认：

- `weimoTests` 通过
- 当前共有 `74` 个 `@Test`
- `weimoUITests` 当前共有 `7` 个 `func test...`
- 新增能力已经被单测覆盖到：register、tag rename、stats/date filter、workspace preferences

当前仍然不能直接下结论说“完整工程基线已经完全稳定”，因为：

- 完整 `xcodebuild test` 仍需要继续验证 `weimoUITests` runner 稳定性
- 当前最稳的仍然是无签名单测链路

## 4. 当前最主要的问题

现在最真实的问题已经不是“结构还要不要再拆”，而是下面几类：

### 4.1 工程验证基线还不完整

- 单测已经稳定
- UI runner 还没有形成长期可信赖的回归基线
- 完整 scheme 级验证还没有进入“可以直接挂 CI 放心用”的状态

### 4.2 桌面交互成熟度还不够

当前已经补上了一部分快捷键，但仍然缺：

- `Commands` / 菜单命令体系
- 更完整的全局快捷键
- 编辑器未保存改动提示
- 更统一的成功 / 失败反馈
- 更桌面化的操作闭环

### 4.3 功能已经补到位，但深度还不够

当前已经有 tag rename、stats、date filter、settings，但后续仍可继续深化：

- 标签还没有 create / delete / batch manage
- stats 还是轻量概览，不是热力图级信息面板
- 设置页还没有更完整的实验项与测试隔离项
- memo 详情读取仍未使用 `getOne` / `getMany`

### 4.4 复杂度热点开始转移

现在最值得继续盯住的热点已经变成：

- `MarkdownTextEditor.swift`
- `ReadingCardView.swift`
- `MockServices.swift`
- `WorkspaceRootView.swift`
- `SidebarView.swift`

## 5. 下一阶段主任务

如果只保留接下来最值得投入的 5 件事，建议是：

1. 先补完整 scheme / UI runner 基线，让 `xcodebuild test` 真正稳定。
2. 补 `Commands`、菜单命令、搜索聚焦和未保存改动处理，把桌面端交互补成熟。
3. 统一成功 / 失败反馈模型，让删除、重命名、保存、筛选切换的反馈一致。
4. 深化标签管理与 stats 面板，而不是停留在“已有入口”的轻量版本。
5. 在功能稳定后再拆 `MarkdownTextEditor` / `ReadingCardView` / `MockServices` 这些热点文件。

## 6. 推荐阅读顺序

建议按下面顺序使用这些文档：

1. 先读当前文档，确认“现在已经做到了哪一步”
2. 再读 [架构现状.md](./架构现状.md)，建立代码边界和主流程上下文
3. 做桌面端 UI / 交互改动时读 [UI规范.md](./UI规范.md)
4. 排下一阶段任务时读 [重构路线图.md](./重构路线图.md)

## 7. 文档导航

| 文档 | 关注点 | 适合在什么时候读 |
| --- | --- | --- |
| [pre-refactor-summary.md](./pre-refactor-summary.md) | 高层判断、当前问题、下一阶段主任务 | 刚进入项目时 |
| [架构现状.md](./架构现状.md) | 模块边界、主流程、服务层现状、当前结构热点 | 开始读代码前 |
| [UI规范.md](./UI规范.md) | 当前交互已经是什么样、还缺什么、下一轮应该如何落位 | 做 UI / 交互改动前 |
| [重构路线图.md](./重构路线图.md) | 健康度、阶段任务、优先级顺序 | 需要排期或决定下一轮投入时 |
