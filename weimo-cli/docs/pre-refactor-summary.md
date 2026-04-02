# weimo-cli 重构现状汇总

> 基于 2026-04-02 当前源码整理。  
> 本文档只承担阶段性总览职责；项目入口见 [`../README.md`](../README.md)，项目文档索引见 [`README.md`](./README.md)。

## 1. 当前代码现状

`weimo-cli` 仍然是一套运行在终端中的 Rust TUI 客户端，但和上一轮相比，外围结构已经明显收紧了一层。

当前最关键的事实有这些：

1. **`app/mod.rs` 已经收回成真正的入口文件。** 当前约 `338` 行，主要保留 `App` 装配、共享类型、`Effect -> Command` 映射；原来集中在这里的大测试块已经外移到 `src/app/tests.rs`。
2. **同步 reducer 已经按主题拆开。** `src/app/reducer.rs` 现在只保留 dispatch 入口，具体逻辑拆到 `src/app/reducer/command_dock.rs`、`focus.rs`、`overlays.rs`、`preview.rs`、`render_feedback.rs`。
3. **UI 根管线已经完成第二轮拆分。** `src/ui/mod.rs` 现在只保留根绘制接线；布局、Workspace 渲染和 `Command Dock` 文案分别拆到 `src/ui/layout.rs`、`src/ui/workspace.rs`、`src/ui/command_dock.rs`。
4. **overlay 管线也已经拆开。** `src/ui/components/overlay.rs` 现在只是导出层，Help / Confirm / TagPicker 与共享几何分别落到 `src/ui/components/overlay/help.rs`、`confirm.rs`、`tag_picker.rs`、`shared.rs`。
5. **当前验证基线是绿色的。** 本轮已实际执行 `cargo fmt --all` 与 `cargo test -p weimo-cli`，结果为 `231` 个单元测试和 `1` 个 health test 全部通过。

基于最新代码，可以把现在的整体状态概括成：

- 主干分层已经比上一轮更清晰，`app` 与 `ui` 的根入口都显著变薄
- 复杂度没有消失，而是从“几个超大入口文件”转移到了更明确的热点文件
- 当前最大的结构收益已经拿到，后续更适合进入“继续压热点 + 收口交互契约”的阶段

## 2. 当前主要问题

这一轮之后，主要问题已经从“根文件过大”变成了“热点文件与契约层仍然偏厚”。

当前最主要的问题有这些：

1. **`src/app/tests.rs` 成了新的最大热点。** 这说明 `app/mod.rs` 已经瘦下来，但 app 层回归测试仍然过于集中，后续需要按 preview / editor / command dock / workspace 行为继续分主题拆分。
2. **`src/ui/components/overlay/help.rs` 仍然过重。** Help 文案、上下文判断、排版、双栏布局和平衡逻辑都还在同一个文件里，已经成为 UI 层新的最大生产代码热点之一。
3. **Workspace 输入链路仍然跨层。** 虽然 `screens/main.rs`、`screens/editor.rs` 已经开始更多调用 app helper，但一条交互链路仍可能跨过 `ui/controller.rs`、`main_focus.rs`、`screens/*`、`app/reducer/*`。
4. **交互契约仍靠人工同步。** `config.rs`、`keymap.rs`、`ui/command_dock.rs`、帮助浮层、README 和 docs 之间还没有统一派生源，继续演进时仍有漂移风险。
5. **编辑器与 tag completion 仍然是高风险深水区。** 当前外围结构已经更适合继续推进，但真正进入这块前，最好先把帮助文案、提示规则和输入契约进一步收口。

## 3. 下一步主要任务

基于 2026-04-02 最新代码，下一步最值得做的不是再拆根入口，而是继续收拾新形成的热点和契约层。

建议优先做这几项：

1. **拆分 `src/app/tests.rs`。** 按 preview / editor / workspace / command dock / tag tree 等主题拆到 `src/app/tests/`，让测试结构和业务边界重新对齐。
2. **继续拆 `src/ui/components/overlay/help.rs`。** 至少把帮助文案组装、帮助上下文规则和渲染布局拆开，避免它重新变成新的“单文件系统”。
3. **继续收紧输入处理边界。** 让 `ui/controller.rs`、`main_focus.rs`、`screens/main.rs`、`screens/editor.rs` 的协作关系再压紧一层，减少跨层状态切换。
4. **收口交互契约层。** 让 `Command Dock` 提示、帮助文案、默认键位和文档尽量从同一套规则派生。
5. **最后再进入编辑器 / tag completion 深水区。** 到那时再处理 `ui/components/editor.rs`、`ui/vm.rs`、`domain/tag_completion.rs` 会更稳。

## 4. 文档导航

| 文档 | 内容 | 适用场景 |
| --- | --- | --- |
| [pre-refactor-summary.md](./pre-refactor-summary.md) | 当前阶段的现状 / 问题 / 下一步任务入口 | 先快速建立统一判断 |
| [架构现状.md](./架构现状.md) | 最新目录结构、状态模型、运行链路、模块边界 | 阅读代码前建立上下文 |
| [重构路线图.md](./重构路线图.md) | 最新健康基线、热点文件和后续任务排序 | 排任务与安排后续投入 |
| [ui-design.md](./ui-design.md) | 界面模型、主流程、交互与跳转规则 | 做 UI 或交互改动前先对齐 |
| [shortcut-priority.md](./shortcut-priority.md) | 快捷键展示顺序与命名规则 | 改帮助、提示文案、默认键位时参考 |
| [status-bar-spec.md](./status-bar-spec.md) | `Command Dock` 折叠态 / 展开态规范 | 改底部提示、命令栏布局或层级时参考 |

## 5. 推荐阅读顺序

建议按下面顺序使用这些文档：

1. 先读当前文档，确认我们对“当前阶段已经做完什么、现在还剩什么”的共识
2. 再读 [架构现状.md](./架构现状.md)，建立对最新目录和状态流的认识
3. 需要排优先级时，再看 [重构路线图.md](./重构路线图.md)
4. 做交互调整前，再补读 [ui-design.md](./ui-design.md)、[shortcut-priority.md](./shortcut-priority.md) 和 [status-bar-spec.md](./status-bar-spec.md)

## 6. 维护约定

- 当前文档只保留阶段性判断、导航和后续任务，不回填实现细节
- 目录结构、状态模型和运行链路变化，更新到 [架构现状.md](./架构现状.md)
- 热点、健康基线和任务排序，更新到 [重构路线图.md](./重构路线图.md)
- 只要 `src/app`、`src/ui` 的热点文件或职责边界发生变化，就同步刷新这三份文档，避免路线图重新落回旧阶段
