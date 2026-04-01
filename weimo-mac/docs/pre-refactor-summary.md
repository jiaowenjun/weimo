# weimo-mac 当前总览

> 基于 2026-04-01 最新代码与当日验证结果整理。  
> 文件名继续沿用 `pre-refactor-summary.md`，但它现在只承担 `weimo-mac/docs` 的首页与高层总览职责。

## 1. 当前一句话判断

`weimo-mac` 已经从“边界还在重构中的 MVP”进入“主干结构稳定、可以继续补功能和桌面体验”的阶段。

和上一轮相比，最重要的变化是：

1. `WorkspaceStore`、`MemoQuery`、`TagSidebarStore`、`MemoListStore` 这条工作台主编排链路已经稳定。
2. memo 主流程已经从“只能新建”变成“可搜索、分页、新建、编辑、删除”的闭环。
3. 认证失败处理继续收口在 store / session 边界，没有回退到视图层兜底。
4. `weimoTests` 已经能稳定覆盖当前主干逻辑，但完整工程和 UI runner 仍然不是可靠基线。
5. 下一阶段最该做的已经不是再拆一次结构，而是补缺失功能和桌面端产品体验。

## 2. 当前代码已经完成的能力

当前已经落地的用户能力包括：

- 恢复会话、登录、登出
- mock auth 启动与测试隔离配置
- 标签树加载与标签筛选
- memo 搜索、分页阅读
- 新建 memo，并继承当前选中的标签
- 编辑既有 memo
- 删除 memo，并带确认动作
- 设置入口与独立设置 sheet

当前已经落地的结构性成果包括：

- `TokenStore` 与 `KeychainTokenStore` 的异步边界
- `AuthenticatedHTTPClient` + `TokenRefreshCoordinator` 的刷新链路
- `WorkspaceStore` 接管工作台主编排
- `MemoQuery` 接管搜索 / tag / cursor / page size
- `MemoEditorStore` 统一承接新建 / 编辑保存
- `MemoService` 已覆盖 `search/create/update/delete`

## 3. 当前最主要的问题

### 3.1 产品能力仍然明显缺口

现在最真实的产品缺口已经不再是 memo CRUD，而是：

- 注册流程仍未进入 Mac 端
- 标签管理仍未进入 Mac 端
- 设置页还是信息说明，缺少真实偏好项
- 统计面板、日期过滤、活跃筛选摘要等工作台增强能力仍缺失

### 3.2 服务层能力仍落后于后端能力

当前 Mac 端 service 边界只覆盖了当前 UI 必需能力：

- `AuthService` 只有 `login`
- `UserService` 只有 `fetchCurrentUser`
- `TagService` 只有 `fetchTagMeta`
- `MemoService` 已支持 `search/create/update/delete`

但后端已经提供、Mac 端尚未接入的能力包括：

- `POST /auth/register`
- `PUT /tag/{old_tag}` 标签重命名
- `GET /me/stats`
- `MemoSearchRequest.created_at`
- `GET /memo/{id}`、`POST /memo/batch`

这意味着下一轮功能扩展不能只改视图，还需要继续补 service/store 边界。

### 3.3 桌面端体验还没有进入打磨阶段

当前虽然已经能用，但离“桌面原生感”还有距离：

- 只在登录页和编辑器保存上使用了快捷键
- 还没有 `Commands` / Command Menu 级别的全局命令体系
- 编辑器取消没有“未保存改动”提示
- 删除只有确认和失败提示，没有更完整的成功反馈或撤销语义
- 当前工作台没有统计、日期、筛选摘要等更强的信息密度

### 3.4 工程验证基线仍不完整

最新本地验证结果是：

```bash
xcodebuild -project weimo-mac/weimo.xcodeproj \
  -scheme weimo \
  -destination 'platform=macOS,arch=arm64' \
  -derivedDataPath /tmp/weimo-mac-dd-refactor-unit-nosign-7 \
  ONLY_ACTIVE_ARCH=YES \
  CODE_SIGNING_ALLOWED=NO \
  CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY='' \
  test -only-testing:weimoTests
```

当前确认到的状态：

- `weimoTests` 通过
- 当前共有 `61` 个 `@Test`
- `weimoUITests` 当前共有 `7` 个 `func test...`

但完整工程验证仍不是稳定基线：

- 正常 `xcodebuild test` 仍受签名环境影响
- 无签名模式下，`weimoUITests` 还没有形成持续稳定的 runner 基线

## 4. 下一阶段主任务

如果只看接下来最值得做的事情，建议按下面 6 项理解：

1. **补完整工程测试基线**
   目标是让完整 `xcodebuild test` 和 `weimoUITests` 至少有一条稳定、可复现的执行路径。
2. **实现注册流程**
   后端已有 `/auth/register`，Mac 端当前完全缺失；这会是下一轮最直接的新功能。
3. **实现标签管理**
   后端已有标签重命名接口，React 端也已有参考；Mac 端应补 `TagService.rename`、交互入口和状态同步。
4. **实现统计面板与日期过滤**
   后端已有 `/me/stats` 和 `MemoSearchRequest.created_at`，React 端已有 stats/date filter 参考；Mac 端现在还完全空白。
5. **把设置页升级为真实偏好页**
   优先落地主题偏好、快捷键说明或开关、实验/调试项，而不是继续停留在说明文案。
6. **补桌面端交互打磨**
   包括全局命令、快捷键、统一反馈、未保存改动处理、筛选摘要等体验项。

## 5. 推荐阅读顺序

建议按下面顺序使用这些文档：

1. 先读当前文档，确认“当前代码已经做到哪一步”
2. 再读 [架构现状.md](./架构现状.md)，建立代码边界和运行链路上下文
3. 做桌面端 UI / 交互时读 [UI规范.md](./UI规范.md)
4. 排下一阶段任务时读 [重构路线图.md](./重构路线图.md)

## 6. 文档导航

| 文档 | 关注点 | 适合在什么时候读 |
| --- | --- | --- |
| [pre-refactor-summary.md](./pre-refactor-summary.md) | 高层判断、当前问题、下一阶段主任务 | 刚进入项目时 |
| [架构现状.md](./架构现状.md) | 模块边界、主流程、服务层现状、结构问题 | 开始读代码前 |
| [UI规范.md](./UI规范.md) | 当前工作台交互、桌面端规则、UI 缺口与待实现特性 | 做 UI / 交互改动前 |
| [重构路线图.md](./重构路线图.md) | 健康度、风险、阶段任务、优先级顺序 | 需要排期和决定下一轮投入时 |

## 7. 维护约定

- 当前文档只保留高层结论、当前问题和下一阶段主任务，不沉淀实现细节
- 结构边界、主流程、服务层和模块职责变化，更新到 [架构现状.md](./架构现状.md)
- 交互规范、界面规则、UI 缺口和桌面体验方向，更新到 [UI规范.md](./UI规范.md)
- 健康度、阶段目标、任务优先级和新功能排期，更新到 [重构路线图.md](./重构路线图.md)
- `docs/` 内的源码链接继续统一使用 `../weimo/...`、`../weimoTests/...`、`../weimoUITests/...`
