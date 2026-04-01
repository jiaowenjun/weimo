# weimo-cli 重构前汇总

> 基于 2026-04-01 当前源码整理，作为下一步重构前的现状对齐文档。  
> 本文档以仓库真实代码、当前文件结构和一次实际 `cargo test -p weimo-cli` 结果为准。

## 1. 执行摘要

`weimo-cli` 当前是一套运行在终端中的 Rust TUI 客户端，通过 HTTP 调用 `weimo-server`，已经形成了比较完整的“同步状态机 + 异步命令 worker + 渲染测量反馈”架构。

和基于旧认知继续重构相比，先同步 4 个关键事实会更重要：

1. **顶层 screen 实际只有 3 个**：`Login`、`Register`、`Workspace`。编辑器和预览都已经不是顶层 screen，而是 `Workspace` 内部的 presentation state。
2. **当前核心交互主链路已经明确分成 `Action -> Effect -> Command -> CommandResult`**，不是简单把按键处理、HTTP 和 UI 状态全揉在一起。
3. **自动化基线已经比较强**：实际执行 `cargo test -p weimo-cli` 当前全绿，通过 **231 个单元测试 + 1 个 health test**。
4. **文档已经开始出现漂移**：尤其是 `docs/ui-design.md` 中关于 screen 模型、侧栏断点和底部区域命名的描述，已经和当前代码不完全一致。

基于当前代码，对项目的整体判断是：

- 分层方向是对的，主干可概括为 `main runtime -> app/application -> ui/api/domain/persist`
- `app` 层已经承担了明显的 orchestration 职责，是下一轮重构的第一热点
- `ui` 层不是纯静态视图，已经带有布局测量、overlay stacking 和 command dock 上下文拼装
- `editor + tag completion` 仍然是 CLI 独有的高复杂度能力，需要作为单独子系统看待
- 测试覆盖面已经比 `weimo-react` 强很多，但默认测试基线仍以单元测试为主，真实后端联调仍然是 opt-in

## 2. 项目现状概览

| 项目 | 现状 |
| --- | --- |
| 语言 | Rust 2024 Edition |
| 运行时 | Tokio |
| 终端 UI | `ratatui` + `crossterm` |
| 编辑器 | `ratatui-vi`，Vim 风格编辑 |
| 命令面板 | `ratatui-command-palette` |
| Markdown 预览 | `ratatui-md` |
| 标签树 | `ratatui-tree` |
| HTTP | `reqwest`，内置 cookie store |
| CLI 参数 | `clap`，当前仅暴露 `-v/--version` |
| 配置 | `config.toml` + 自定义 `keymap` 解析 |
| 会话持久化 | `~/.config/weimo-cli/session.json` 或 `XDG_CONFIG_HOME` |
| 顶层 screen | `Login`、`Register`、`Workspace` |
| Workspace 核心区域 | `Sidebar`、`Memo List`、`Preview`、`Command Dock` |

补充统计：

- `src/` 下共有 **52** 个 `.rs` 文件
- 其中 `ui` 目录 **16** 个、`app` 目录 **13** 个、`application` 目录 **8** 个
- `src/` 总行数约 **13,782** 行
- 当前最大文件是 `src/app/mod.rs`，约 **2,671** 行
- 实际执行 `cargo test -p weimo-cli` 当前通过

这说明：`weimo-cli` 已经不是“一个主循环 + 几个画面函数”的轻量原型，而是一个带清晰层次、较重状态协调逻辑和较完整测试基线的终端应用。

## 3. 当前产品入口与 screen / overlay

### 3.1 当前顶层 screen

当前真实顶层 screen 只有 3 个：

- `Login`
- `Register`
- `Workspace`

需要特别强调的是：

- 编辑器不是独立 screen，而是 `EditorPresentation`
- 预览不是独立 screen，而是 `PreviewPresentation`
- 帮助、确认框、标签选择都不属于 screen，而是 `OverlayStack` 中的 overlay

### 3.2 Workspace 内部状态

`Workspace` 内部当前同时存在多层状态维度：

- pane focus：`Sidebar` / `MemoList` / `Preview`
- preview presentation：`Hidden` / `Docked` / `Overlay` / `Fullscreen`
- editor presentation：`Hidden` / `Overlay` / `Fullscreen`
- overlays：`Help` / `TagPicker` / `Confirm`
- command dock：`collapsed` / `expanded`

也就是说，当前产品实际上不是“页面切页面”，而是“一个顶层工作区 + 多层展示状态切换”。

### 3.3 当前宽度断点

真实代码里的关键断点是：

- `width >= 120`：允许 `Preview Docked`
- `90 <= width < 120`：保留侧栏，预览改为 `Overlay`
- `width < 90`：侧栏自动不可见，`t` 转为打开 `TagPicker`
- `width >= 90`：编辑器才允许 `Overlay`，否则直接 `Fullscreen`

这组断点由实现代码决定，其中：

- 侧栏断点常量是 `90`
- 编辑器浮层断点常量也是 `90`
- 预览停靠断点默认来自 `ui.workspace.preview_dock_min_width`，默认值是 `120`

## 4. 真实目录结构与职责边界

当前源码主结构如下：

```text
src/
├── api/                   # reqwest HTTP 适配层，负责 auth / me / tag / memo
├── app/                   # 交互编排层，screen 行为、焦点流转、编辑/预览协调
├── application/           # Action / Effect / Event / Command / State / Ports / Runtime
├── domain/                # memo 解析与 tag completion 领域逻辑
├── ui/                    # draw、组件、view model、render feedback、tag tree adapter
├── config.rs              # 配置模型、默认值、加载、迁移
├── keymap.rs              # 键位定义与解析
├── main.rs                # 终端启动、事件循环、command worker 接线
├── model.rs               # 共享 DTO / domain model
└── persist.rs             # session.json 持久化
```

各层职责可概括为：

- `main.rs`
  - 初始化终端 raw mode / alternate screen
  - 建立输入线程、命令 worker、渲染循环
- `src/app`
  - 当前最重的编排层
  - 接收 action、修改状态、管理 preview / editor / overlay 联动
- `src/application`
  - 放协议和过程建模
  - 明确同步动作与异步命令的边界
- `src/ui`
  - 真正的视图层，但已包含布局测量、上下文帮助、dock 文案拼装
- `src/api`
  - 后端 HTTP 接入
- `src/domain`
  - 纯业务规则，目前以 memo 文本解析和标签补全为主
- `config.rs` / `keymap.rs`
  - 实际上共同构成了 CLI 的“交互契约层”

## 5. 运行架构与事件链路

### 5.1 程序入口

`main.rs` 当前主要做这些事情：

- 初始化 `Cli::parse()`
- 开启 raw mode、切换 alternate screen、启用 mouse capture
- `App::new().await` 创建应用状态和服务
- 先做一次布局测量，立刻把 `Rendered` 反馈回应用
- 启动主循环：`draw -> apply Rendered -> dispatch pending commands -> wait key/tick/result`

主循环本身是双通道结构：

- 一个独立线程通过 `crossterm::event::read()` 读取输入并发送 `AppEvent::Key`
- 一个 Tokio task 执行 `Command` 并回送 `AppEvent::CommandFinished`

### 5.2 当前同步 / 异步分层

当前链路已经相当明确：

1. `ui::controller` 根据当前 overlay / command dock / preview / screen 决定按键应该转成什么 `Action`
2. `App::dispatch()` / `dispatch_one()` 处理同步状态切换
3. 需要异步能力时，`App` 只入队 `Effect`
4. `drain_commands()` 把 `Effect` 转成真正要执行的 `Command`
5. `application::runtime::CommandWorker` 执行 API 调用或 session 持久化
6. 结果以 `CommandResult` 回到 `App::apply_command_result()`

这是当前项目最值得保留的结构资产之一。

### 5.3 Command token 与过期结果保护

异步命令当前并不是裸奔的，代码里已经有一层结果保护：

- 每个 command 都带 `CommandToken { epoch, request_id }`
- `refresh_all()`、`enter_main()`、`logout()` 等关键流程会 `bump_command_epoch()`
- 过期 epoch 的 `CommandResult` 会被直接忽略

这意味着：像“退出登录后老请求回包污染当前状态”这种典型问题，当前架构已经有明确防线。

### 5.4 HTTP 与会话持久化

HTTP 层当前由 `ApiClient` 统一承担：

- `login()` 请求 `auth/login`，并从 `Set-Cookie` 中提取 `refresh_token`
- `refresh()` 请求 `auth/refresh`
- `send_authed()` 在遇到 `401` 时会尝试 refresh 后重放一次请求
- `get_me()`、`get_tag_meta()`、`search_memos()`、`get_memo()`、`create/update/delete_memo()` 都走这里

会话持久化由 `FsSessionStore` 负责：

- 存的是 `version / base_url / username / refresh_token`
- 文件位置在 `XDG_CONFIG_HOME` 或 `~/.config/weimo-cli`
- 启动时若 `session.version == 1` 且 `base_url` 匹配当前配置，会尝试自动登录

## 6. 核心业务模块梳理

### 6.1 登录、注册与自动登录

认证主链路目前比较清晰：

- 启动时优先尝试读取本地 session
- 自动登录成功后直接 `enter_main()`
- 登录成功后会清理登录页密码并进入 `Workspace`
- 注册成功后当前是**回到登录页**，不会自动登录
- 退出登录会：
  - bump command epoch
  - 清空 session
  - 重置 workspace / preview / editor / overlay / memo cache 等本地状态

这一块当前更像“CLI 本地 session + refresh token 恢复”模型，而不是浏览器端 session 模型。

### 6.2 Workspace

工作区依然是核心域，当前的主职责包括：

- 标签树浏览与标签切换
- memo 列表分页加载
- 当前 memo 详情缓存
- Markdown 预览
- 搜索态与普通列表态切换
- 窄屏下的 `TagPicker`

当前数据加载的特点：

- 进入 `Workspace` 会直接触发 `RefreshAll`
- `RefreshAll` 尝试并行意义上拉取：
  - `me`
  - `tag_meta`
  - 第一页 memo 列表
- 列表与详情分离：
  - 列表先加载摘要
  - 预览或选中时再按需 `LoadMemo`

### 6.3 编辑器

编辑器是当前 CLI 里最有“产品个性”的能力之一：

- 使用 `ratatui-vi::ViEditor`
- 有 `Normal / Insert / Cmdline / Visual` 等模式
- `:w`、`:wq`、`:q` 语义都已经接上
- 编辑器退出前会根据 dirty 状态决定是否弹丢弃确认框
- 保存成功后有 `SaveOnSuccess::Stay / Exit` 两种后续行为

当前编辑器与工作区有一层重要联动：

- 从预览进入编辑器时，预览会暂时隐藏
- 编辑器退出后，预览可能被恢复
- 新建时会继承当前选中的 tag
- 编辑已有 memo 时，会把 tags 追加成最后一行 `#tag/path` 风格文本

### 6.4 标签补全

和 `weimo-react` 不同，CLI 端的标签补全仍然存在，而且实现并不轻：

- 只在最后一行生效
- 只对 `#tag/path` 风格 token 生效
- 需要根据 cursor 位置识别当前 segment
- 会区分 parent tag、current prefix、replace range
- 对有子节点的建议会自动补 `/`

这部分当前分成两层：

- `domain/tag_completion.rs` 负责纯解析和替换
- `ui/vm.rs` + `ui/components/editor.rs` 负责把 session 转成浮层 UI

### 6.5 Command Dock、帮助与浮层

`Command Dock` 当前已经不仅仅是“状态栏”：

- 折叠态显示上下文提示与关键快捷键
- 展开态提供命令搜索、筛选和执行
- `Help` / `Confirm` / `TagPicker` 都走 overlay stack
- `HelpVm` 会根据当前上下文动态切换帮助内容

这一块其实已经形成了一套终端交互设计系统，只是实现仍然比较分散。

## 7. 状态管理与数据流

当前状态分工如下：

| 类型 | 存放位置 | 当前用途 |
| --- | --- | --- |
| 业务主状态 | `AppState` | screen、focus、memo、preview、editor、status、command dock |
| 纯 UI 状态 | `UiState` | `TreeState`、`ListState`、`TextareaCache` |
| 布局缓存 | `LayoutCache` + `RenderFeedback` | 侧栏/预览/编辑器断点、memo 列表可见行数 |
| 异步命令队列 | `Effect -> Command` | 登录、刷新、分页、读写 memo、清 session |
| 服务端状态缓存 | `memo_cache` | 已加载 memo 详情 |
| 本地持久化 | `session.json` | 自动登录恢复 |

当前值得注意的点：

- `AppState` 和 `UiState` 已经分开，这是一个不错的边界
- `RenderFeedback` 把“渲染测量结果”反向喂回应用，这在 TUI 里很实用，但也会让 UI 与业务耦合更深
- `memo_cache`、`selected_memo_row`、`memo_ids_all`、`preview.pending_*` 这类字段较多，说明 memo 列表与预览切换已经进入“状态机”复杂度
- `status` 仍然是单槽位文本，不是结构化状态

## 8. 工作区当前主链路

### 8.1 进入 Workspace

1. 启动后读取配置并创建 `ApiClient`
2. 尝试读取本地 session
3. 自动登录成功则 `enter_main()`
4. `enter_main()` 会切到 `Screen::Workspace`
5. 紧接着触发 `RefreshAll`
6. `RefreshAll` 刷新用户、标签树和第一页 memo 列表

### 8.2 标签切换与搜索

当前 memo 列表筛选条件只有两类：

- 当前 tag
- 当前全文搜索词

对应实现方式是：

- 切换 tag -> `LoadMemoList { reason: TagChanged }`
- 应用搜索 -> `LoadMemoList { reason: SearchApplied }`
- 清除搜索 -> `LoadMemoList { reason: SearchCleared }`

`MemoSearchQuery` 最终会被映射到 `POST /memo/search` 的 payload。

### 8.3 预览与分页

预览链路当前有几个关键特征：

- `Space` 打开预览
- 已加载过详情就直接读 `memo_cache`
- 未加载过详情则补发 `LoadMemo`
- `h / l` 不只是切上一篇 / 下一篇，也会在必要时触发 `LoadNextPage`
- `Preview Fullscreen` 在切换上一篇 / 下一篇时会保持全屏态

### 8.4 编辑与删除

编辑和删除的主流程是：

- `n` / `e` 进入编辑器
- `:w` 或 `:wq` 触发 `CreateMemo` / `UpdateMemo`
- 成功后按 `SaveOnSuccess` 决定留在编辑器还是退出回工作区
- `d` 会先打开确认框，再真正执行 `DeleteMemo`
- 删除成功后统一触发 `RefreshAll`

这套流程已经比较完整，但也让 `app/mod.rs` 累积了很多跨面板联动逻辑。

## 9. 配置、键位与交互规范现状

当前 CLI 的“设计系统”主要不在 CSS，而在配置、键位和帮助文案里。

核心文件和文档包括：

- [`config.toml`](./config.toml)
- [`docs/shortcut-priority.md`](./docs/shortcut-priority.md)
- [`docs/status-bar-spec.md`](./docs/status-bar-spec.md)
- [`docs/ui-design.md`](./docs/ui-design.md)

当前特点：

- `config.rs` 内置默认配置模板，并支持首次启动自动写入
- base URL 优先级明确：环境变量 > 配置文件 > 默认值
- `keymap.rs` 已支持较灵活的 chord / combo 解析
- 旧键位存在迁移逻辑，例如 `open_preview` 历史配置的兼容迁移
- `Command Dock`、帮助浮层、README 和默认键位之间，已经有“需要同步维护”的文档约束

这一层现在已经不只是“配置文件支持”，而是整个 CLI 可用性的一部分。

## 10. 重构前先确定的交互规范

当前交互规范已经以文档形式存在，后续所有交互重构、帮助文案调整、默认键位修改、命令栏重排，都应先以这些文档为准：

- [`docs/shortcut-priority.md`](./docs/shortcut-priority.md)
- [`docs/status-bar-spec.md`](./docs/status-bar-spec.md)
- [`docs/ui-design.md`](./docs/ui-design.md)

如果代码与文档不一致，应该优先先做“现状对齐”，再继续做结构重构，否则后续会反复在“实现重构”和“产品语义不一致”之间来回打架。

## 11. 当前已知不符合上述规范的地方

目前已经确认的偏差至少有这些：

1. **`docs/ui-design.md` 仍把 `Editor` 写成顶层 screen**
   - 真实代码里的顶层 `Screen` 只有 `Login / Register / Workspace`
   - `Editor` 和 `Preview` 当前都只是 `Workspace` 内部 presentation state
2. **`docs/ui-design.md` 仍写“宽度小于 80 隐藏侧栏”**
   - 真实代码中 `MIN_SCREEN_WIDTH_FOR_SIDEBAR = 90`
   - 这一点和 `README` 当前写法也不一致
3. **`docs/ui-design.md` 仍大量使用“状态栏”描述底部区域**
   - 当前实现核心已经是 `Command Dock`
   - 折叠态和展开态职责与传统状态栏并不相同
4. **`docs/ui-design.md` 仍提到侧栏中的“统计面板”**
   - 当前真实渲染主结构是标签树 + memo 列表 + preview / editor / overlays
   - `ui/components/main.rs` 中并没有统计面板的绘制逻辑

也就是说，当前最需要先修的不是“代码实现错了”，而是“部分文档仍停留在旧版界面模型”。

## 12. 当前健康度

### 12.1 `cargo test` 当前为绿色

实际执行：

```bash
cargo test -p weimo-cli
```

结果：通过。

当前通过情况为：

- **231** 个单元测试通过
- **1** 个 `tests/health.rs` 通过

这意味着：

- 当前已经有相当可用的行为回归保护
- 下一轮重构可以以“保持测试全绿”为最低基线
- 和 `weimo-react` 相比，CLI 的自动化保护明显更强

### 12.2 但默认健康基线仍主要是单元测试

需要注意一条细节：

- `tests/health.rs` 只有在 `WEIMO_RUN_INTEGRATION_TESTS=1` 时才会真正访问后端 `/health`
- 默认执行时它会直接返回 `Ok(())`

所以当前绿色结论更准确地说是：

- 单元测试和大量交互测试覆盖较好
- 默认基线并不等于“真实后端联调已经每次都跑”

### 12.3 当前未验证的项

这次整理中**未额外执行**：

- `cargo clippy`
- `cargo fmt --check`
- 带真实后端的集成测试
- 真实终端尺寸矩阵下的手工冒烟

因此下一轮重构如果范围较大，建议把这些也纳入基线。

## 13. 当前复杂度热点

按当前文件行数与职责耦合情况，最值得关注的热点如下：

| 文件 | 行数 | 当前复杂度来源 |
| --- | ---: | --- |
| `src/app/mod.rs` | 2671 | action dispatch、async result merge、preview/editor 联动、logout/reset、测试全集中 |
| `src/ui/components/overlay.rs` | 1288 | Help / TagPicker / Confirm 三类 overlay 绘制与上下文文案集中 |
| `src/config.rs` | 1193 | 默认配置、加载、迁移、UI 配置、键位配置都放在一起 |
| `src/ui/mod.rs` | 1067 | 根绘制管线、布局计算、dock 文案、overlay stacking、render feedback |
| `src/application/runtime.rs` | 624 | command worker、API 调度、会话持久化桥接 |
| `src/app/main_focus.rs` | 486 | Workspace 主交互键位和焦点流转 |
| `src/domain/tag_completion.rs` | 473 | 最后一行 tag token 解析、替换、补全接受逻辑 |
| `src/keymap.rs` | 461 | chord / combo 解析、平台兼容、匹配逻辑 |
| `src/ui/vm.rs` | 403 | Login/Register/Main/Editor/Help/Confirm 多种 VM 汇总 |
| `src/ui/components/editor.rs` | 391 | Vim 编辑器渲染、补全浮层、footer 信息 |
| `src/app/screens/editor.rs` | 379 | 编辑器按键、保存退出、tag completion 接入 |
| `src/app/screens/main.rs` | 345 | Workspace 顶层按键入口和 memo/tag 搜索态切换 |

需要注意：

- 上述行数里有一部分是测试代码
- 但这并不抵消复杂度，反而说明这些文件的行为边界已经很重，必须靠大量测试护住

## 14. 当前重构风险清单

### 14.1 `app/mod.rs` 已经明显过重

当前 `app/mod.rs` 同时承担了：

- action reducer
- effect 到 command 的映射
- command result reducer
- editor / preview / overlay 协调
- logout 全量 reset
- 大量行为测试

这说明它现在更像一个“应用核心内核”，而不是普通 `mod.rs`。

### 14.2 screen、presentation、overlay 三套概念并存

当前模型本身是合理的，但如果命名和边界不继续收紧，后续很容易在重构中发生：

- 本该是 screen 的逻辑写到 presentation
- 本该是 overlay 的行为写进 workspace reducer
- 同一交互跨 `app`、`ui`、`docs` 三处重复定义

### 14.3 配置、键位和文案同步成本高

当前一处交互改动，往往会同时影响：

- `config.rs`
- `keymap.rs`
- `README`
- `docs/shortcut-priority.md`
- `docs/status-bar-spec.md`
- `docs/ui-design.md`
- 对应测试

这本身是好事，但也意味着重构时如果不先明确契约，极易制造新的漂移。

### 14.4 编辑器与 tag completion 仍是高风险子系统

编辑器当前耦合了：

- Vim 模式机
- Markdown 文本输入
- tag line 约定
- tag completion popup
- save / quit / dirty confirm
- preview 恢复

如果把它当成普通表单来重构，很容易引入回归。

### 14.5 默认集成基线仍偏弱

虽然单元测试非常多，但默认没有强制跑：

- 真实后端联调
- 真实终端宽度矩阵
- 长会话下的交互冒烟

所以任何涉及 API 协议、终端布局断点、cookie / refresh token 行为的重构，都仍有隐藏风险。

### 14.6 文档漂移已经开始

现在最明显的风险不是“没有文档”，而是“有文档但部分内容过期”。  
如果不先对齐，很容易在后续讨论里反复出现：

- 说的是旧 screen 模型
- 改的是新 command dock 模型
- 验的是另一套宽度断点

## 15. 建议的重构切入顺序

### 阶段 0：先冻结绿色基线和当前产品语义

建议先明确：

- 以 `cargo test -p weimo-cli` 全绿作为最低门槛
- 先把 `docs/ui-design.md` 对齐到当前真实代码
- 明确 `Workspace / Preview / Editor / Overlay / Command Dock` 的术语边界

这是后续所有结构重构的前置条件。

### 阶段 1：先拆 `app/mod.rs`

最值得优先拆的是：

1. action dispatch / reducer
2. command result reducer
3. workspace memo 流程
4. editor / preview 协调流程
5. auth / session 流程

拆分目标不是立即改功能，而是先让核心状态机按职责分块。

### 阶段 2：收紧交互契约层

建议把这些内容进一步收口：

- 宽度断点常量
- command dock 提示生成
- help 上下文规则
- keymap 默认值与 README 文案

目标是让“实现、帮助、README、配置模板”尽量从同一套规则派生。

### 阶段 3：再拆 UI 根管线

优先关注：

1. `ui/mod.rs`
2. `ui/components/overlay.rs`
3. `ui/components/editor.rs`
4. `ui/vm.rs`

这里建议的原则仍然是：

- 先把布局测量和纯渲染拆开
- 再把 overlay 绘制按类型拆开
- 最后再收紧 VM 的边界

### 阶段 4：最后再处理编辑器和标签补全

这部分建议放后面，不是因为它不重要，而是因为：

- 当前行为已经比较完整
- 测试覆盖也比较多
- 它对用户心智和产品特色影响最大

更稳妥的方式是先把外围工作区状态机和 UI 根管线理顺，再回头抽 editor 子系统。
