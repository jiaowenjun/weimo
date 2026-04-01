# weimo-cli 重构前汇总

> 原单文件汇总已拆分到 `docs/` 下的专题文档。  
> 本文件保留为入口，方便从旧链接跳转到新的文档结构。

## 文档导航

| 文档 | 内容 | 适用场景 |
| --- | --- | --- |
| [`docs/pre-refactor-summary.md`](./docs/pre-refactor-summary.md) | 高层结论、文档导航、维护约定 | 先快速对齐项目判断 |
| [`docs/架构现状.md`](./docs/架构现状.md) | screen / presentation / overlay 模型、目录结构、运行链路、状态流 | 阅读代码前建立完整上下文 |
| [`docs/重构路线图.md`](./docs/重构路线图.md) | 健康基线、复杂度热点、风险清单、建议优先级 | 排任务与决定下一步投入 |
| [`docs/ui-design.md`](./docs/ui-design.md) | 界面模型、主流程、交互约束 | 做 UI 或交互改动前对齐语义 |
| [`docs/shortcut-priority.md`](./docs/shortcut-priority.md) | 快捷键展示顺序与命名规则 | 改帮助、提示文案、默认键位时参考 |
| [`docs/status-bar-spec.md`](./docs/status-bar-spec.md) | `Command Dock` 折叠态 / 展开态规范 | 改底部提示、命令栏布局或层级时参考 |

## 推荐阅读顺序

1. 先读 [`docs/pre-refactor-summary.md`](./docs/pre-refactor-summary.md)
2. 再读 [`docs/架构现状.md`](./docs/架构现状.md)
3. 需要排优先级时读 [`docs/重构路线图.md`](./docs/重构路线图.md)
4. 做交互调整时补读 [`docs/ui-design.md`](./docs/ui-design.md)、[`docs/shortcut-priority.md`](./docs/shortcut-priority.md)、[`docs/status-bar-spec.md`](./docs/status-bar-spec.md)

## 维护约定

- 高层结论只保留在 [`docs/pre-refactor-summary.md`](./docs/pre-refactor-summary.md)
- 结构、运行链路、状态流更新到 [`docs/架构现状.md`](./docs/架构现状.md)
- 健康度、热点、风险与阶段计划更新到 [`docs/重构路线图.md`](./docs/重构路线图.md)
- 交互模型、快捷键优先级和 `Command Dock` 规范分别维护在现有的 3 份交互文档里
