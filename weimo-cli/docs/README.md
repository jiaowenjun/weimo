# weimo-cli 文档索引

`weimo-cli/docs` 保存终端客户端的项目级专题文档。

## 推荐阅读顺序

1. 先读 [`../README.md`](../README.md)，确认运行方式、配置与默认交互。
2. 再读 [`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)，确认项目文档边界。
3. 然后读 [`预重构汇总文档.md`](./预重构汇总文档.md)，先统一当前阶段判断、问题排序和下一步计划。
4. 再读 [`架构现状.md`](./架构现状.md)，建立对目录、状态模型和运行链路的认识。
5. 做 UI 或交互改动前读 [`ui-design.md`](./ui-design.md)。
6. 涉及帮助文案、快捷键和底栏提示时，再补读：
   [`shortcut-priority.md`](./shortcut-priority.md)、
   [`status-bar-spec.md`](./status-bar-spec.md)。
7. 需要排任务或安排阶段投入时读 [`重构路线图.md`](./重构路线图.md)。
8. 需要 curl 联调示例时读 [`reference/curl-test.md`](./reference/curl-test.md)。

## 按规范，本项目包含 / 不包含

包含：

- CLI 入口文档 `README.md`
- 项目级文档索引 `docs/README.md`
- 内聚在 `src/tui/` 下、通过 `src/tui/mod.rs` 编译进主程序的 TUI 子模块
- 阶段判断与重构计划
- 架构现状
- 界面与交互专题
- 路线图与健康基线
- `reference/` 下的联调参考

不包含：

- Workspace 级部署说明
- 其他客户端的 UI 规范
- 服务端源码模块速查

## 核心专题

| 文档 | 内容 |
| --- | --- |
| [`预重构汇总文档.md`](./预重构汇总文档.md) | 当前阶段判断、问题排序和重构计划入口 |
| [`架构现状.md`](./架构现状.md) | 当前目录结构、状态模型、渲染与输入链路 |
| [`重构路线图.md`](./重构路线图.md) | 当前健康基线、复杂度热点和执行顺序 |
| [`ui-design.md`](./ui-design.md) | 界面模型、主流程与默认跳转方式 |
| [`shortcut-priority.md`](./shortcut-priority.md) | 快捷键展示顺序与命名规则 |
| [`status-bar-spec.md`](./status-bar-spec.md) | `Command Dock` 折叠态 / 展开态规范 |
| [`reference/curl-test.md`](./reference/curl-test.md) | HTTPS API curl 联调参考 |

## 关联文档

- 文档规范：[`../../docs/项目文档规范.md`](../../docs/项目文档规范.md)
- Workspace 总览：[`../../README.md`](../../README.md)
- Workspace 文档索引：[`../../docs/README.md`](../../docs/README.md)
- 内部 TUI 子模块：
  [`../src/tui/ratatui_command_palette/README.md`](../src/tui/ratatui_command_palette/README.md)、
  [`../src/tui/ratatui_expanded_clear/README.md`](../src/tui/ratatui_expanded_clear/README.md)、
  [`../src/tui/ratatui_md/README.md`](../src/tui/ratatui_md/README.md)、
  [`../src/tui/ratatui_tree/README.md`](../src/tui/ratatui_tree/README.md)、
  [`../src/tui/ratatui_vi/README.md`](../src/tui/ratatui_vi/README.md)
- 服务端入口：[`../../weimo-server/README.md`](../../weimo-server/README.md)
- 其他客户端：
  [`../../weimo-react/README.md`](../../weimo-react/README.md)、
  [`../../weimo-mac/README.md`](../../weimo-mac/README.md)
