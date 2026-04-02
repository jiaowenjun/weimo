# weimo-cli 文档索引

`weimo-cli/docs` 保存终端客户端的架构、界面约束与交互规范。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认运行方式、配置与默认交互。
2. 再读 [`架构现状.md`](./架构现状.md)，建立目录和状态模型上下文。
3. 做 UI 或交互改动前读 [`ui-design.md`](./ui-design.md)。
4. 涉及帮助文案、快捷键和底栏提示时，再补读：
   [`shortcut-priority.md`](./shortcut-priority.md)、
   [`status-bar-spec.md`](./status-bar-spec.md)。
5. 需要排任务时读 [`重构路线图.md`](./重构路线图.md)。

## 核心专题

| 文档 | 内容 |
| --- | --- |
| [`架构现状.md`](./架构现状.md) | 当前目录结构、状态模型、渲染与输入链路 |
| [`ui-design.md`](./ui-design.md) | 界面模型、主流程与默认跳转方式 |
| [`shortcut-priority.md`](./shortcut-priority.md) | 快捷键展示顺序与命名规则 |
| [`status-bar-spec.md`](./status-bar-spec.md) | `Command Dock` 折叠态 / 展开态规范 |
| [`重构路线图.md`](./重构路线图.md) | 当前复杂度热点、健康度与后续优先级 |
| [`pre-refactor-summary.md`](./pre-refactor-summary.md) | 阶段性总览与背景判断 |

## 关联文档

- Workspace 总览：[`../../README.md`](../../README.md)
- Workspace 文档索引：[`../../docs/README.md`](../../docs/README.md)
- 服务端入口：[`../../weimo-server/README.md`](../../weimo-server/README.md)
- 其他客户端：
  [`../../weimo-react/README.md`](../../weimo-react/README.md)、
  [`../../weimo-mac/README.md`](../../weimo-mac/README.md)
