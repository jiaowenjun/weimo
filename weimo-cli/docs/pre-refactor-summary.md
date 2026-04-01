# weimo-cli 重构前汇总

> 基于 2026-04-01 当前源码整理。  
> 本文档只保留高层结论、导航和维护约定；细节分别维护在 `docs/` 下的专题文档中。

## 1. 执行摘要

`weimo-cli` 当前是一套运行在终端中的 Rust TUI 客户端，通过 HTTP 调用 `weimo-server`，已经形成了比较完整的“同步状态机 + 异步命令 worker + 渲染测量反馈”架构。

和基于旧认知继续重构相比，当前有 4 个关键结论需要先同步：

1. **顶层 screen 实际只有 3 个。** 当前只有 `Login`、`Register`、`Workspace`；编辑器和预览都已经收口成 `Workspace` 内部的 presentation state。
2. **核心交互主链路已经明确分成 `Action -> Effect -> Command -> CommandResult`。** 项目不再是“按键处理、HTTP 和 UI 状态混在一起”的轻量原型。
3. **自动化基线已经比较强。** 当前基线是 `cargo test -p weimo-cli` 绿色，对应 `231` 个单元测试和 `1` 个 health test。
4. **第一阶段 app 拆分继续推进了。** 认证 / session、workspace 状态流和编辑器生命周期已经分别拆到 `app/session.rs`、`app/workspace.rs`、`app/editing.rs`，`app/results.rs` 现在只保留结果路由。

基于当前代码，项目整体判断是：

- 分层方向是对的，主干可概括为 `main runtime -> app/application -> ui/api/domain/persist`
- `app` 层仍然承担最重的 orchestration 职责，但复杂度已经从单一 `mod.rs` 分散到 `mod.rs + reducer.rs + workspace.rs + editing.rs + session.rs`
- `ui` 层不是纯静态视图，已经带有布局测量、overlay stacking 和 `Command Dock` 上下文拼装
- `editor + tag completion` 仍然是 CLI 独有的高复杂度能力，需要继续作为单独子系统看待
- 交互术语相关文档已经基本对齐，接下来更需要持续同步的是架构统计、热点判断和分层边界

## 2. 文档导航

| 文档 | 内容 | 适用场景 |
| --- | --- | --- |
| [pre-refactor-summary.md](./pre-refactor-summary.md) | 高层结论、导航入口、维护约定 | 先快速对齐项目判断 |
| [架构现状.md](./架构现状.md) | screen / presentation / overlay 模型、目录结构、运行链路、状态流、核心模块 | 阅读代码前建立完整上下文 |
| [重构路线图.md](./重构路线图.md) | 健康基线、复杂度热点、风险清单、建议优先级 | 排任务与决定下一步投入 |
| [ui-design.md](./ui-design.md) | 界面模型、主流程、交互与跳转规则 | 做 UI 或交互改动前先对齐 |
| [shortcut-priority.md](./shortcut-priority.md) | 快捷键展示顺序与命名规则 | 改帮助、提示文案、默认键位时参考 |
| [status-bar-spec.md](./status-bar-spec.md) | `Command Dock` 折叠态 / 展开态规范 | 改底部提示、命令栏布局或层级时参考 |

## 3. 推荐阅读顺序

建议按下面顺序使用这些文档：

1. 先读当前文档，确认整体判断与文档边界
2. 再读 [架构现状.md](./架构现状.md)，建立对真实实现的认识
3. 需要排优先级时，再看 [重构路线图.md](./重构路线图.md)
4. 做交互调整前，再补读 [ui-design.md](./ui-design.md)、[shortcut-priority.md](./shortcut-priority.md) 和 [status-bar-spec.md](./status-bar-spec.md)

## 4. 维护约定

为避免文档继续漂移，后续统一按下面规则维护：

- 当前文档只保留高层判断、导航和维护约定，不再回填实现细节
- screen / presentation / overlay 模型、目录结构、运行链路、状态流变化，更新到 [架构现状.md](./架构现状.md)
- 健康度、热点、风险和阶段计划，更新到 [重构路线图.md](./重构路线图.md)
- 界面模型与交互流程，更新到 [ui-design.md](./ui-design.md)
- 快捷键优先级和 `Command Dock` 规范，分别更新到 [shortcut-priority.md](./shortcut-priority.md) 与 [status-bar-spec.md](./status-bar-spec.md)
- 只要 `src/app`、`src/ui` 的热点文件或职责边界发生变化，就同步刷新架构统计，避免路线图继续停留在旧拆分阶段

## 5. 当前最重要的结论

如果只保留最关键的几条：

1. 继续把 `cargo test -p weimo-cli` 全绿当作最小基线，但不要把它误当成“每次都跑了真实联调”
2. 重构优先级应该先落在 `app/mod.rs`、`app/reducer.rs`、`app/workspace.rs`、`ui/mod.rs` 这类编排层和根渲染管线，而不是直接重写编辑器子系统
3. `Workspace`、`Preview`、`Editor`、`Overlay`、`Command Dock` 的术语边界已经基本对齐，下一步更重要的是守住这些术语和实现的一致性
4. `editor + tag completion` 仍是 CLI 的产品特色，也是最需要谨慎对待的高风险区域
