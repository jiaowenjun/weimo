# weimo-cli 重构前汇总

> 基于 2026-04-01 当前源码整理。  
> 本文档是 `weimo-cli/docs` 的入口，只回答三件事：当前代码是什么样、当前主要问题是什么、下一步先重构什么。

## 1. 当前代码现状

`weimo-cli` 当前是一套运行在终端中的 Rust TUI 客户端，通过 HTTP 调用 `weimo-server`，已经具备比较清晰的“同步状态机 + 异步命令 worker + 渲染测量反馈”结构。

当前最关键的事实有这些：

1. **顶层 screen 只有 3 个。** 当前只有 `Login`、`Register`、`Workspace`；编辑器和预览都已经收口成 `Workspace` 内部的 presentation state。
2. **核心交互主链路已经稳定。** 当前主链路是 `Action -> Effect -> Command -> CommandResult`，项目已经不再是“按键、HTTP、UI 状态全混在一起”的轻量原型。
3. **`app` 层第一阶段拆分已经落地。** 认证 / session、workspace 状态流和编辑器生命周期已经分别拆到 `app/session.rs`、`app/workspace.rs`、`app/editing.rs`，`app/results.rs` 现在主要承担结果路由。
4. **自动化基线可用。** 当前基线是 `cargo test -p weimo-cli` 全绿，对应 `231` 个单元测试和 `1` 个 health test。

基于当前代码，可以把整体结构概括成：

- 主干分层方向是对的，基本可以概括为 `main runtime -> app/application -> ui/api/domain/persist`
- `app` 层仍然是最重的 orchestration 层，但复杂度已经从单一 `mod.rs` 分散到多个子模块
- `ui` 层不是纯静态视图，已经带有布局测量、overlay stacking、dock 文案拼装和上下文帮助
- `editor + tag completion` 仍然是 CLI 最有产品特色、也最需要谨慎维护的高复杂度子系统

## 2. 当前主要问题

和“缺少分层”相比，现在更真实的问题是“分层方向已经对了，但边界还没完全收紧”。

当前最主要的问题有这些：

1. **`app/mod.rs` 仍然过重。** 它现在除了应用入口、共享类型和 `Effect -> Command` 映射外，仍然承载了大量测试，导致文件本身还很大。
2. **Workspace 交互契约仍然分散。** `reducer.rs`、`main_focus.rs`、`screens/main.rs`、`screens/editor.rs`、`ui/controller.rs` 共同参与交互处理，边界不够紧。
3. **UI 根管线仍然偏重。** `ui/mod.rs` 还同时负责布局测量、Workspace 根渲染、预览 / 编辑器 overlay orchestration 和 `Command Dock` 绘制。
4. **帮助、确认框、TagPicker 仍集中在 `ui/components/overlay.rs`。** 这块已经形成自己的交互系统，但实现仍然过于集中。
5. **配置、键位、帮助文案和文档同步成本高。** `config.rs`、`keymap.rs`、帮助浮层、README 和 `docs` 之间仍靠人工保持一致。

## 3. 下一步主要重构任务

基于最新代码，下一步最值得做的任务不是重写业务功能，而是继续把已经显现出来的边界收紧。

建议优先做这几项：

1. **继续收缩 `app` 核心。** 把 `app/mod.rs` 里的测试继续外移，并让它尽量只保留应用装配、共享类型和 `Effect -> Command` 映射。
2. **拆细同步 reducer。** 让 `app/reducer.rs` 逐步按主题拆成更清晰的子边界，例如 command dock / overlay / preview / editor / workspace focus。
3. **收口 Workspace 输入契约。** 把 `main_focus.rs`、`screens/main.rs`、`screens/editor.rs` 与 `workspace.rs` / `editing.rs` / `session.rs` 的协作关系再压紧一层。
4. **再拆 UI 根管线。** 优先处理 `ui/mod.rs` 和 `ui/components/overlay.rs`，把布局测量、根渲染和 overlay 绘制按职责拆开。
5. **最后再进入编辑器和 tag completion 深水区。** 这块行为完整、测试多、回归风险高，不适合在外围边界还没理顺时先动。

## 4. 文档导航

| 文档 | 内容 | 适用场景 |
| --- | --- | --- |
| [pre-refactor-summary.md](./pre-refactor-summary.md) | 现状 / 问题 / 下一步任务的入口总览 | 先快速建立统一判断 |
| [架构现状.md](./架构现状.md) | screen / presentation / overlay 模型、目录结构、运行链路、核心模块 | 阅读代码前建立完整上下文 |
| [重构路线图.md](./重构路线图.md) | 健康基线、复杂度热点、问题清单、下一步主要任务 | 排任务与安排后续投入 |
| [ui-design.md](./ui-design.md) | 界面模型、主流程、交互与跳转规则 | 做 UI 或交互改动前先对齐 |
| [shortcut-priority.md](./shortcut-priority.md) | 快捷键展示顺序与命名规则 | 改帮助、提示文案、默认键位时参考 |
| [status-bar-spec.md](./status-bar-spec.md) | `Command Dock` 折叠态 / 展开态规范 | 改底部提示、命令栏布局或层级时参考 |

## 5. 推荐阅读顺序

建议按下面顺序使用这些文档：

1. 先读当前文档，确认我们对“现状、问题、下一步”的共识
2. 再读 [架构现状.md](./架构现状.md)，建立对真实实现的认识
3. 需要排优先级时，再看 [重构路线图.md](./重构路线图.md)
4. 做交互调整前，再补读 [ui-design.md](./ui-design.md)、[shortcut-priority.md](./shortcut-priority.md) 和 [status-bar-spec.md](./status-bar-spec.md)

## 6. 维护约定

为避免文档继续漂移，后续统一按下面规则维护：

- 当前文档只保留高层判断、导航和维护约定，不回填实现细节
- screen / presentation / overlay 模型、目录结构、运行链路和状态流变化，更新到 [架构现状.md](./架构现状.md)
- 健康度、热点、问题清单和阶段任务，更新到 [重构路线图.md](./重构路线图.md)
- 界面模型与交互流程，更新到 [ui-design.md](./ui-design.md)
- 快捷键优先级和 `Command Dock` 规范，分别更新到 [shortcut-priority.md](./shortcut-priority.md) 与 [status-bar-spec.md](./status-bar-spec.md)
- 只要 `src/app`、`src/ui` 的热点文件或职责边界发生变化，就同步刷新架构统计和下一步任务，避免路线图继续停留在旧阶段
